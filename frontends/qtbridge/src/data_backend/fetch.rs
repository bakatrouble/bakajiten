//! Bounded HTTP fetches and manifest parsing for the
//! dictionaries dialog backend.

pub fn fetch_text(url: &str) -> Result<String, String> {
    fetch_bytes(url)
        .and_then(|bytes| String::from_utf8(bytes).map_err(|e| format!("bad manifest text: {e}")))
}

fn agent() -> ureq::Agent {
    // Bounded waits: a blackholed network must surface as a
    // "Check failed" message, never an endless "Checking…".
    // Per-read (idle) timeout, not global: multi-megabyte
    // downloads legitimately take longer than 20s end-to-end.
    ureq::Agent::new_with_config(
        ureq::Agent::config_builder()
            .timeout_recv_body(Some(std::time::Duration::from_secs(20)))
            .build(),
    )
}

pub fn fetch_bytes(url: &str) -> Result<Vec<u8>, String> {
    fetch_bytes_headers(url, &[])
}

pub fn fetch_bytes_headers(url: &str, headers: &[(&str, &str)]) -> Result<Vec<u8>, String> {
    let mut req = agent().get(url);
    for (name, value) in headers {
        req = req.header(*name, *value);
    }
    let mut resp = req.call().map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    let mut reader = resp.body_mut().as_reader();
    std::io::Read::read_to_end(&mut reader, &mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Stream a download to `dest` (created/truncated), reporting
/// `(received, total)` per chunk (`total` = Content-Length or
/// `expected` when unknown) and honoring `cancel` between
/// chunks. Returns total bytes received.
pub fn fetch_to_file(
    url: &str,
    dest: &std::path::Path,
    headers: &[(&str, &str)],
    expected: u64,
    cancel: &std::sync::atomic::AtomicBool,
    mut progress: impl FnMut(u64, u64),
) -> Result<u64, String> {
    use std::io::{Read, Write};
    use std::sync::atomic::Ordering;

    let mut req = agent().get(url);
    for (name, value) in headers {
        req = req.header(*name, *value);
    }
    let mut resp = req.call().map_err(|e| e.to_string())?;
    let total = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|n| *n > 0)
        .unwrap_or(expected);
    let mut file = std::fs::File::create(dest)
        .map_err(|e| format!("Cannot write {}: {e}", dest.display()))?;
    let mut reader = resp.body_mut().as_reader();
    let mut buf = vec![0u8; 64 * 1024];
    let mut received: u64 = 0;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(String::from("cancelled"));
        }
        let n = reader
            .read(&mut buf)
            .map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])
            .map_err(|e| format!("Cannot write {}: {e}", dest.display()))?;
        received += n as u64;
        progress(received, total);
    }
    Ok(received)
}

/// One manifest entry: version stamp, compressed size, and the
/// optional SHA-256 of the unpacked `.bin` artifact.
pub struct RemoteFile {
    pub version: String,
    pub gz: u64,
    pub sha256: Option<String>,
}

/// Remote manifest -> per-file entries.
/// `None` on malformed JSON / missing `files` object.
pub fn parse_manifest(text: &str) -> Option<std::collections::HashMap<String, RemoteFile>> {
    let doc = serde_json::from_str::<serde_json::Value>(text).ok()?;
    let files = doc.get("files")?.as_object()?;
    Some(
        files
            .iter()
            .map(|(name, v)| {
                let text = |key: &str| v.get(key).and_then(|x| x.as_str());
                (
                    name.clone(),
                    RemoteFile {
                        version: text("version").unwrap_or_default().to_string(),
                        gz: v.get("gz").and_then(|x| x.as_u64()).unwrap_or(0),
                        sha256: text("sha256")
                            .filter(|h| h.len() == 64)
                            .map(str::to_ascii_lowercase),
                    },
                )
            })
            .collect(),
    )
}

impl RemoteFile {
    /// Remember what the manifest promises for `file` (size and
    /// checksum feed the download verification).
    pub fn record(
        &self,
        file: &str,
        sizes: &mut std::collections::HashMap<String, u64>,
        sums: &mut std::collections::HashMap<String, String>,
    ) {
        if self.gz > 0 {
            sizes.insert(file.to_string(), self.gz);
        }
        if let Some(sha) = &self.sha256 {
            sums.insert(file.to_string(), sha.clone());
        }
    }
}
