//! Local update server for testing the update flows.
//!
//! Serves the dictionary files of the default data directory (see
//! `appcore::store::data_dir`) with a manifest whose versions are bumped, so
//! every file reads as updatable, and a GitHub-style release list announcing
//! a newer application version whose asset is the sibling main app binary
//! (the `bakajiten-*` executable next to the `examples` directory, named
//! like the build for this platform):
//!
//! ```sh
//! cargo run -p appcore --example update_server -- --data data --app-version 99.0.0
//! env BAKAJITEN_DATA_URL=http://127.0.0.1:8099/data \
//!     BAKAJITEN_RELEASES_URL=http://127.0.0.1:8099/releases \
//!     cargo run -p bakajiten-iced
//! ```
//!
//! Options: `--addr HOST:PORT` (default 127.0.0.1:8099), `--data DIR`
//! (default: the data directory), `--app PATH` (default: the sibling
//! binary), `--app-version X.Y.Z` (default 99.0.0), `--notes TEXT`.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};

struct Config {
    addr: String,
    data: PathBuf,
    app: Option<PathBuf>,
    version: String,
    notes: String,
}

fn main() -> std::io::Result<()> {
    let mut addr = String::from("127.0.0.1:8099");
    let mut config = Config {
        addr: addr.clone(),
        data: appcore::store::data_dir(),
        app: sibling_app(),
        version: String::from("99.0.0"),
        notes: String::from("Test release served by the update_server example."),
    };
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args.next().unwrap_or_else(|| usage(&flag));
        match flag.as_str() {
            "--addr" => addr = value,
            "--app" => config.app = Some(PathBuf::from(value)),
            "--data" => config.data = PathBuf::from(value),
            "--app-version" => config.version = value,
            "--notes" => config.notes = value,
            _ => usage(&flag),
        }
    }
    config.addr = addr.clone();
    config.data = find_data(config.data);
    if !config.data.join("manifest.json").is_file() {
        eprintln!("warning: no manifest.json in {}; /data/manifest.json will 404", config.data.display());
    }
    let listener = TcpListener::bind(&addr)?;
    println!("data {}, app {:?}, release {}", config.data.display(), config.app, config.version);
    println!("env BAKAJITEN_DATA_URL=http://{addr}/data BAKAJITEN_RELEASES_URL=http://{addr}/releases <app>");
    for stream in listener.incoming().flatten() {
        if let Err(e) = handle(stream, &config) {
            eprintln!("request failed: {e}");
        }
    }
    Ok(())
}

/// The release asset for the app binary, with its size and digest so the
/// client's verification is exercised too.
fn asset(config: &Config) -> Option<serde_json::Value> {
    let app = config.app.as_ref()?;
    let name = appcore::self_update::current_asset_name();
    let digest = appcore::checksum::sha256_file(app).ok()?;
    Some(serde_json::json!({
        "name": name,
        "size": std::fs::metadata(app).ok()?.len(),
        "digest": format!("sha256:{digest}"),
        "browser_download_url": format!("http://{}/app/{name}", config.addr),
    }))
}

/// A relative data directory is looked up in the parents of the working
/// directory too, so the server works from any directory of the repository
/// (the default `data` is relative in debug builds).
fn find_data(dir: PathBuf) -> PathBuf {
    if dir.join("manifest.json").is_file() || dir.is_absolute() {
        return dir;
    }
    let found = std::env::current_dir()
        .ok()
        .and_then(|cwd| cwd.ancestors().map(|a| a.join(&dir)).find(|d| d.join("manifest.json").is_file()));
    found.unwrap_or(dir)
}

fn usage(flag: &str) -> ! {
    eprintln!("bad argument {flag}; options: --addr --data --app --app-version --notes");
    std::process::exit(2);
}

fn handle(mut stream: TcpStream, config: &Config) -> std::io::Result<()> {
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line)?;
    let mut parts = line.split_whitespace();
    let (method, target) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let path = target.split('?').next().unwrap_or("");
    println!("{method} {target}");
    if method != "GET" {
        return respond(&mut stream, "405 Method Not Allowed", "text/plain", b"GET only");
    }
    if path == "/releases" {
        // One page: the real client stops at a page shorter than per_page.
        let releases = serde_json::json!([{
            "tag_name": format!("desktop-v{}", config.version),
            "draft": false,
            "prerelease": false,
            "body": config.notes,
            "assets": asset(config).into_iter().collect::<Vec<_>>(),
        }]);
        return respond(&mut stream, "200 OK", "application/json", releases.to_string().as_bytes());
    }
    if path.strip_prefix("/app/") == Some(appcore::self_update::current_asset_name().as_str()) {
        let bytes = config.app.as_ref().and_then(|app| std::fs::read(app).ok());
        return match bytes {
            Some(bytes) => respond(&mut stream, "200 OK", "application/octet-stream", &bytes),
            None => respond(&mut stream, "404 Not Found", "text/plain", b"no app binary"),
        };
    }
    if path == "/data/manifest.json" {
        return match bumped_manifest(&config.data) {
            Some(body) => respond(&mut stream, "200 OK", "application/json", body.as_bytes()),
            None => respond(&mut stream, "404 Not Found", "text/plain", b"no manifest"),
        };
    }
    match path.strip_prefix("/data/").and_then(|name| file(&config.data, name)) {
        Some(bytes) => respond(&mut stream, "200 OK", "application/octet-stream", &bytes),
        None => respond(&mut stream, "404 Not Found", "text/plain", b"not found"),
    }
}

/// The main app binary next to the `examples` directory of this one.
fn sibling_app() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?.parent()?;
    ["bakajiten-iced", "bakajiten-qtbridge"].iter().map(|n| dir.join(n)).find(|p| p.is_file())
}

/// The manifest of `dir` with every file version bumped, the one change a
/// client needs to see an update (the checksums stay those of the files).
fn bumped_manifest(dir: &Path) -> Option<String> {
    let mut doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("manifest.json")).ok()?).ok()?;
    for entry in doc.get_mut("files")?.as_object_mut()?.values_mut() {
        if let Some(v) = entry.get("version").and_then(|v| v.as_str()) {
            entry["version"] = format!("{v}+bump").into();
        }
    }
    Some(doc.to_string())
}

/// A plain file of `dir`; names with separators or dots-only are refused.
fn file(dir: &Path, name: &str) -> Option<Vec<u8>> {
    let plain = !name.is_empty()
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        && !name.starts_with('.');
    plain.then(|| std::fs::read(dir.join(name)).ok()).flatten()
}

fn respond(stream: &mut TcpStream, status: &str, kind: &str, body: &[u8]) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)
}
