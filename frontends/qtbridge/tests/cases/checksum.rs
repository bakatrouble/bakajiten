use bakajiten_qtbridge::checksum::{digest_for, sha256_file, verify};

const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

fn temp_file(name: &str, bytes: &[u8]) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("bakajiten-checksum-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn hashes_and_verifies_a_file() {
    let path = temp_file("abc.bin", b"abc");
    assert_eq!(sha256_file(&path).unwrap(), ABC);
    assert!(verify(&path, ABC).is_ok());
    assert!(verify(&path, &ABC.to_uppercase()).is_ok());
    assert!(verify(&path, &"0".repeat(64)).unwrap_err().contains("mismatch"));
}

#[test]
fn finds_digest_in_sha256sum_output() {
    let sums = format!("{ABC}  one.zip\n{} *two.exe\n", "1".repeat(64));
    assert_eq!(digest_for(&sums, "one.zip").as_deref(), Some(ABC));
    assert_eq!(digest_for(&sums, "two.exe"), Some("1".repeat(64)));
    assert_eq!(digest_for(&sums, "three.zip"), None);
    assert_eq!(digest_for("short  one.zip\n", "one.zip"), None);
}
