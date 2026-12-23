use bakajiten_qtbridge::model_fetch::*;
use sha1::{Digest, Sha1};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("bj-mfetch-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    dir
}

fn make_zip(dir: &Path, name: &str, member: &str, bytes: &[u8]) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    let path = dir.join(name);
    let file = std::fs::File::create(&path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    zip.start_file(member, zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(bytes).unwrap();
    zip.finish().unwrap();
    path
}

const fn test_spec(zip_size: u64, artifact_size: u64) -> PackSpec {
    PackSpec {
        pack: "test_pack",
        url: "https://example.invalid/x.zip",
        sha1_hex: "",
        zip_size,
        member_suffix: ".recospec.local",
        role_file: "recospec",
        artifact_size,
    }
}

#[test]
fn resolves_ja_and_rejects_everything_else() {
    assert_eq!(specs_for("ja").unwrap().len(), 2);
    assert_eq!(specs_for(" JA ").unwrap().len(), 2);
    assert!(specs_for("en").is_none());
    assert!(specs_for("ja-Latn").is_none());
    assert!(specs_for("").is_none());
}

#[test]
fn unknown_tag_is_never_cached() {
    let dir = std::env::temp_dir();
    assert!(!is_cached("en", &dir));
    assert!(!is_cached("ja", Path::new("/tmp/opencode-no-such-dir-xyz")));
    assert!(pack_paths("en", Path::new("/tmp")).is_err());
}

#[test]
fn cache_hit_needs_exact_bundle_size() {
    let dir = scratch("sizes");
    let tag = "ja";
    std::fs::create_dir_all(dir.join(tag)).unwrap();
    // A short file at the bundle path reads as missing.
    std::fs::write(bundle_path(&dir, tag), b"short").unwrap();
    assert!(!is_cached(tag, &dir));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn unpack_selects_by_suffix_and_checks_size() {
    let dir = scratch("unpack");
    let payload = vec![7u8; 64];
    let zipped = make_zip(&dir, "pack.zip", "model/my.recospec.local", &payload);
    let spec = test_spec(0, 64);
    let dest = dir.join("out").join("recospec");
    unpack_member(&spec, &zipped, &dest).unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), payload);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn unpack_rejects_missing_and_ambiguous_members() {
    let dir = scratch("ambiguous");
    let zipped = make_zip(&dir, "pack.zip", "other.txt", b"data");
    let spec = test_spec(0, 4);
    assert!(unpack_member(&spec, &zipped, &dir.join("a")).is_err());
    let duo = dir.join("duo.zip");
    {
        let file = std::fs::File::create(&duo).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        for name in ["one.recospec.local", "two.recospec.local"] {
            zip.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(b"data").unwrap();
        }
        zip.finish().unwrap();
    }
    assert!(unpack_member(&spec, &duo, &dir.join("b")).is_err());
    std::fs::remove_dir_all(&dir).ok();
}

/// Full path over loopback HTTP: download, sha1, unzip, cache hit.
#[test]
fn ensure_downloads_verifies_unpacks_and_caches() {
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    let payload = vec![9u8; 128];
    let dir = scratch("ensure");
    let zipped = make_zip(&dir, "src.zip", "x/y.recospec.local", &payload);
    let bytes = std::fs::read(&zipped).unwrap();
    let sha1_hex: String = {
        let mut h = Sha1::new();
        h.update(&bytes);
        h.finalize().iter().map(|b| format!("{b:02x}")).collect()
    };

    let hits = Arc::new(AtomicUsize::new(0));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let worker_hits = hits.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            worker_hits.fetch_add(1, Ordering::SeqCst);
            let mut head = [0u8; 1024];
            let _ = stream.read(&mut head);
            let body = bytes.clone();
            let _ = stream.write_all(
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                )
                .as_bytes(),
            );
            let _ = stream.write_all(&body);
        }
    });

    let url: &'static str = Box::leak(format!("http://127.0.0.1:{port}/pack.zip").into_boxed_str());
    let sha: &'static str = Box::leak(sha1_hex.into_boxed_str());
    let zip_size = std::fs::metadata(&zipped).unwrap().len();
    let spec = PackSpec {
        url,
        sha1_hex: sha,
        zip_size,
        artifact_size: 128,
        ..test_spec(zip_size, 128)
    };

    let root = dir.join("root");
    let mut reports = 0u32;
    let dest = ensure_artifact(&root, "ja", &spec, 1, 1, &mut |p| {
        reports += 1;
        assert_eq!((p.file_index, p.file_count, p.total), (1, 1, spec.zip_size));
    })
    .unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), payload);
    assert!(reports > 0);
    assert_eq!(hits.load(Ordering::SeqCst), 1);

    let dest2 = ensure_artifact(&root, "ja", &spec, 1, 1, &mut |_| {
        panic!("no progress on cache hit")
    })
    .unwrap();
    assert_eq!(dest2, dest);
    assert_eq!(hits.load(Ordering::SeqCst), 1);

    let bad = PackSpec {
        sha1_hex: "0",
        ..spec
    };
    assert!(matches!(
        ensure_artifact(&root.join("other"), "ja", &bad, 1, 1, &mut |_| {}),
        Err(SourceError::ShaMismatch { .. })
    ));
    std::fs::remove_dir_all(&dir).ok();
}
