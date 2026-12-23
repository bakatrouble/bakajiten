//! Bounded HTTP fetches and manifest parsing for the
//! dictionaries dialog backend.

use super::row::format_mb;

pub fn fetch_text(url: &str) -> Result<String, String> {
    fetch_bytes(url)
        .and_then(|bytes| String::from_utf8(bytes).map_err(|e| format!("bad manifest text: {e}")))
}

pub fn fetch_bytes(url: &str) -> Result<Vec<u8>, String> {
    // Bounded waits: a blackholed network must surface as a
    // "Check failed" message, never an endless "Checking…".
    let agent = ureq::Agent::new_with_config(
        ureq::Agent::config_builder()
            .timeout_global(Some(std::time::Duration::from_secs(20)))
            .build(),
    );
    let mut resp = agent.get(url).call().map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    let mut reader = resp.body_mut().as_reader();
    std::io::Read::read_to_end(&mut reader, &mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Remote manifest -> per-file (version, formatted gz download
/// size). `None` on malformed JSON / missing `files` object.
pub fn parse_manifest(
    text: &str,
) -> Option<std::collections::HashMap<String, (String, String)>> {
    let files = serde_json::from_str::<serde_json::Value>(text)
        .ok()?
        .get("files")?
        .as_object()?
        .clone();
    Some(
        files
            .iter()
            .map(|(k, v)| {
                (
                    k.clone(),
                    (
                        v.get("version")
                            .and_then(|x| x.as_str())
                            .unwrap_or_default()
                            .to_string(),
                        v.get("gz")
                            .and_then(|x| x.as_u64())
                            .map(format_mb)
                            .unwrap_or_default(),
                    ),
                )
            })
            .collect(),
    )
}
