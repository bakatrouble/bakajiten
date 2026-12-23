use bakajiten_qtbridge::update_backend::unpack_tar_gz;

fn tarball(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut builder = tar::Builder::new(Vec::new());
    for (name, data) in entries {
        let mut header = tar::Header::new_gnu();
        header.set_size(data.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        builder.append_data(&mut header, name, *data).unwrap();
    }
    let tar_bytes = builder.into_inner().unwrap();
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    std::io::Write::write_all(&mut gz, &tar_bytes).unwrap();
    gz.finish().unwrap()
}

fn scratch(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("bakajiten-unpack-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn extracts_regular_files() {
    let dir = scratch("ok");
    unpack_tar_gz(&tarball(&[("bakajiten", b"binary")]), &dir).unwrap();
    assert_eq!(std::fs::read(dir.join("bakajiten")).unwrap(), b"binary");
}

#[test]
fn rejects_parent_dir_entries() {
    let dir = scratch("escape");
    // `tar::Builder` refuses `..` names itself, so craft the header raw.
    let mut raw = vec![0u8; 512];
    let name = b"../evil";
    raw[..name.len()].copy_from_slice(name);
    raw[100..107].copy_from_slice(b"0000644");
    raw[124..135].copy_from_slice(b"00000000001");
    raw[156] = b'0';
    raw[257..263].copy_from_slice(b"ustar ");
    raw[148..156].copy_from_slice(b"        ");
    let sum: u32 = raw.iter().map(|b| u32::from(*b)).sum();
    raw[148..155].copy_from_slice(format!("{sum:06o}\0").as_bytes());
    raw.extend_from_slice(&[b'x'; 1]);
    raw.extend_from_slice(&[0u8; 511 + 1024]);
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    std::io::Write::write_all(&mut gz, &raw).unwrap();
    let blob = gz.finish().unwrap();
    assert!(unpack_tar_gz(&blob, &dir).is_err());
    assert!(!dir.parent().unwrap().join("evil").exists());
}

#[test]
fn rejects_truncated_archive() {
    let dir = scratch("trunc");
    let mut blob = tarball(&[("bakajiten", &[7u8; 4096])]);
    blob.truncate(blob.len() / 2);
    assert!(unpack_tar_gz(&blob, &dir).is_err());
}
