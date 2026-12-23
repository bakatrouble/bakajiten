//! Archive extraction for update payloads (`tar` + `flate2` for
//! tarballs, `zip` for zips), with path-traversal guards on
//! every entry.

use std::path::Path;

/// Extract a `.tar.gz` payload with the `tar` crate: it refuses
/// entries that escape `dest` (absolute or `..` paths, links that
/// lead outside) and bounds-checks every header field.
pub fn unpack_tar_gz(blob: &[u8], dest: &Path) -> Result<(), String> {
    let decoder = flate2::read::GzDecoder::new(blob);
    let mut archive = tar::Archive::new(decoder);
    archive.set_preserve_permissions(true);
    archive.set_overwrite(true);
    for entry in archive.entries().map_err(|e| format!("Cannot read archive: {e}"))? {
        let mut entry = entry.map_err(|e| format!("Cannot read archive: {e}"))?;
        let kind = entry.header().entry_type();
        if !(kind.is_file() || kind.is_dir()) {
            continue;
        }
        let name = entry.path().map_err(|e| e.to_string())?.display().to_string();
        if !entry
            .unpack_in(dest)
            .map_err(|e| format!("Cannot extract {name}: {e}"))?
        {
            return Err(format!("Unsafe path in archive: {name}"));
        }
    }
    Ok(())
}

pub fn unpack_zip(blob: &[u8], dest: &Path) -> Result<(), String> {
    let mut archive =
        zip::ZipArchive::new(std::io::Cursor::new(blob)).map_err(|e| e.to_string())?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        let out = dest.join(rel);
        if entry.is_dir() {
            std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
        } else {
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut file = std::fs::File::create(&out).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut file).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
