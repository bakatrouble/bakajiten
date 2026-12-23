//! Archive extraction for update payloads (minimal ustar
//! reader + zip via the `zip` crate), with path-traversal
//! guards on every entry.

use std::io::Read;
use std::path::{Path, PathBuf};

fn safe_join(dest: &Path, entry: &str) -> Result<PathBuf, String> {
    let rel = Path::new(entry);
    if rel.is_absolute()
        || rel
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(format!("Unsafe path in archive: {entry}"));
    }
    Ok(dest.join(rel))
}

fn tar_cstr(field: &[u8]) -> String {
    let end = field.iter().position(|b| *b == 0).unwrap_or(field.len());
    String::from_utf8_lossy(&field[..end]).into_owned()
}

fn tar_size(field: &[u8]) -> u64 {
    if field.first().is_some_and(|b| b & 0x80 != 0) {
        // Base-256 (binary) size.
        let mut v: u64 = u64::from(field[0] & 0x7f);
        for b in &field[1..] {
            v = (v << 8) | u64::from(*b);
        }
        return v;
    }
    let text = tar_cstr(field);
    u64::from_str_radix(text.trim(), 8).unwrap_or(0)
}

/// Minimal ustar reader (regular files + dirs; links skipped).
pub(super) fn unpack_tar_gz(blob: &[u8], dest: &Path) -> Result<(), String> {
    let mut decoder = flate2::read::GzDecoder::new(blob);
    let mut data = Vec::new();
    decoder
        .read_to_end(&mut data)
        .map_err(|e| format!("Cannot read archive: {e}"))?;
    let mut off = 0usize;
    while off + 512 <= data.len() {
        let block = &data[off..off + 512];
        if block.iter().all(|b| *b == 0) {
            break;
        }
        let name = tar_cstr(&block[0..100]);
        let prefix = tar_cstr(&block[345..500]);
        let path = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        let size = tar_size(&block[124..136]) as usize;
        let typeflag = block[156];
        let start = off + 512;
        if start + size > data.len() {
            return Err(String::from("Truncated archive"));
        }
        let content = &data[start..start + size];
        match typeflag {
            b'5' => {
                std::fs::create_dir_all(safe_join(dest, &path)?)
                    .map_err(|e| format!("Cannot create directory: {e}"))?;
            }
            b'0' | 0 => {
                let out = safe_join(dest, &path)?;
                if let Some(parent) = out.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("Cannot create directory: {e}"))?;
                }
                std::fs::write(&out, content)
                    .map_err(|e| format!("Cannot write {}: {e}", out.display()))?;
            }
            _ => {}
        }
        off = start + size.div_ceil(512) * 512;
    }
    Ok(())
}

pub(super) fn unpack_zip(blob: &[u8], dest: &Path) -> Result<(), String> {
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
