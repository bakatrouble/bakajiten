//! Bounded HTTP fetches for the dictionaries dialog backend.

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
