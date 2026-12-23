//! Downloadable UI fonts (Google Fonts, pinned to one commit of
//! the `google/fonts` repository). The binary bundles no CJK face:
//! the selected font is fetched on request, sha256-verified, and
//! kept under `<data>/fonts/`.

use std::path::PathBuf;

/// One downloadable font file.
#[derive(Debug, Clone, Copy)]
pub struct FontSpec {
    /// Stable id (persisted in settings, also the local file stem).
    pub id: &'static str,
    /// Family name as the font database reports it.
    pub family: &'static str,
    /// Picker label.
    pub label: &'static str,
    /// Short note shown under the label.
    pub note: &'static str,
    pub license: &'static str,
    /// Raw file URL at a pinned `google/fonts` commit.
    pub url: &'static str,
    /// sha256 of the file, lowercase hex.
    pub sha256: &'static str,
    pub size: u64,
}

pub static FONTS: &[FontSpec] = &[
    FontSpec {
        id: "noto-sans-jp",
        family: "Noto Sans JP",
        label: "Noto Sans JP",
        note: "Neutral sans, Japanese",
        license: "OFL",
        url: "https://raw.githubusercontent.com/google/fonts/ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9/ofl/notosansjp/NotoSansJP%5Bwght%5D.ttf",
        sha256: "c2f3b4d463500a2ddcd3849cded1fceeb9fd6d1c32e6cbecd568453ba50fc68f",
        size: 9_589_900,
    },
    FontSpec {
        id: "noto-sans-kr",
        family: "Noto Sans KR",
        label: "Noto Sans KR",
        note: "Hangul coverage",
        license: "OFL",
        url: "https://raw.githubusercontent.com/google/fonts/ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9/ofl/notosanskr/NotoSansKR%5Bwght%5D.ttf",
        sha256: "194018e6b2b293a7964f037b25c0249ce1418bc9ab3c971060a03aa57861e252",
        size: 10_414_588,
    },
    FontSpec {
        id: "zen-maru-gothic",
        family: "Zen Maru Gothic",
        label: "Zen Maru Gothic",
        note: "Rounded gothic",
        license: "OFL",
        url: "https://raw.githubusercontent.com/google/fonts/ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9/ofl/zenmarugothic/ZenMaruGothic-Regular.ttf",
        sha256: "a0c0b53543e0993ae2225e629c833f3d51495ad31720694ff112ce4ce11111ef",
        size: 3_832_756,
    },
    FontSpec {
        id: "hachi-maru-pop",
        family: "Hachi Maru Pop",
        label: "Hachi Maru Pop",
        note: "Handwritten pop",
        license: "OFL",
        url: "https://raw.githubusercontent.com/google/fonts/ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9/ofl/hachimarupop/HachiMaruPop-Regular.ttf",
        sha256: "78408910c8f1a2f174a279cbc1484b48b71780039eba3fe1be2bfcc5d4df3f98",
        size: 4_385_624,
    },
    FontSpec {
        id: "kosugi-maru",
        family: "Kosugi Maru",
        label: "Kosugi Maru",
        note: "Rounded sans",
        license: "Apache-2.0",
        url: "https://raw.githubusercontent.com/google/fonts/ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9/apache/kosugimaru/KosugiMaru-Regular.ttf",
        sha256: "4b8d0022c8dadd090ef67cd1f71f130714767af7806cba2eb4ebe4b0271c1d68",
        size: 3_565_716,
    },
    FontSpec {
        id: "kiwi-maru",
        family: "Kiwi Maru",
        label: "Kiwi Maru",
        note: "Rounded serif",
        license: "OFL",
        url: "https://raw.githubusercontent.com/google/fonts/ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9/ofl/kiwimaru/KiwiMaru-Regular.ttf",
        sha256: "b0c3103b2639f690c1fcb44e060058383174bfd2eb72e6635bc9869b374dee87",
        size: 5_065_572,
    },
];

/// Catalog lookup by id.
pub fn find(id: &str) -> Option<&'static FontSpec> {
    FONTS.iter().find(|f| f.id == id)
}

/// Where installed fonts live.
pub fn font_dir() -> PathBuf {
    crate::store::data_dir().join("fonts")
}

/// Installed path for a spec.
pub fn path_of(spec: &FontSpec) -> PathBuf {
    font_dir().join(format!("{}.ttf", spec.id))
}

/// True when the file is present at its catalog size.
pub fn is_installed(spec: &FontSpec) -> bool {
    std::fs::metadata(path_of(spec)).map(|m| m.len()).ok() == Some(spec.size)
}

/// `file://` URL for QML `FontLoader`: absolute (debug builds use
/// a relative data dir) and percent-encoded.
pub fn file_url(spec: &FontSpec) -> String {
    let path = std::path::absolute(path_of(spec)).unwrap_or_else(|_| path_of(spec));
    let mut out = String::from("file://");
    for b in path.to_string_lossy().bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Download, verify and install one font (blocking). `progress`
/// gets `(received, total)`; the file only appears at its final
/// path once the size and sha256 match.
pub fn download(spec: &FontSpec, progress: impl FnMut(u64, u64)) -> Result<(), String> {
    let dest = path_of(spec);
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let part = dest.with_extension("part");
    let never = std::sync::atomic::AtomicBool::new(false);
    let result = crate::data_backend::fetch::fetch_to_file(
        spec.url, &part, &[], spec.size, &never, progress,
    )
    .and_then(|got| {
        if got == spec.size {
            crate::checksum::verify(&part, spec.sha256)
        } else {
            Err(format!("incomplete (got {got} of {} bytes)", spec.size))
        }
    });
    if let Err(e) = result {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    std::fs::rename(&part, &dest).map_err(|e| format!("could not save font: {e}"))
}

unsafe extern "C" {
    fn bj_set_script_fallbacks(japanese: *const std::ffi::c_char, hangul: *const std::ffi::c_char);
    fn bj_japanese_families(buf: *mut std::ffi::c_char, cap: usize) -> usize;
    fn bj_all_families(buf: *mut std::ffi::c_char, cap: usize) -> usize;
}

/// Every installed family, per-weight names collapsed.
pub fn all_families() -> Vec<String> {
    collapse_faces(read_list(bj_all_families))
}

/// Installed font families covering Japanese (Qt's writing-system
/// query), sorted as Qt returns them. GUI thread, after the
/// application exists.
pub fn japanese_families() -> Vec<String> {
    collapse_faces(raw_japanese_families())
}

/// Words that name a weight/width/slant, not a different family.
const STYLE_WORDS: &[&str] = &[
    "thin", "hairline", "extralight", "ultralight", "light", "demilight", "semilight",
    "regular", "book", "normal", "medium", "semibold", "demibold", "bold", "extrabold",
    "ultrabold", "heavy", "black", "italic", "oblique", "condensed", "narrow", "semi", "demi",
    "extra", "ultra",
];

/// Drop family names that are another listed family plus only style
/// words ("Noto Sans CJK JP Black" under "Noto Sans CJK JP"): Qt
/// lists each weight as a family of its own. Order is preserved.
pub fn collapse_faces(names: Vec<String>) -> Vec<String> {
    let bases: std::collections::HashSet<&str> = names.iter().map(String::as_str).collect();
    let is_face = |name: &str| {
        // Strip trailing style words one at a time; a face when the
        // remaining prefix is itself a listed family.
        let mut end = name.len();
        let mut stripped = false;
        while let Some(space) = name[..end].rfind(' ') {
            let word = name[space + 1..end].to_lowercase();
            if !STYLE_WORDS.contains(&word.as_str()) {
                break;
            }
            end = space;
            stripped = true;
            if bases.contains(&name[..end]) {
                return true;
            }
        }
        stripped && bases.contains(&name[..end])
    };
    names.iter().filter(|n| !is_face(n)).cloned().collect()
}

fn raw_japanese_families() -> Vec<String> {
    read_list(bj_japanese_families)
}

/// Run a shim list query (null buffer = length, then fill).
fn read_list(query: unsafe extern "C" fn(*mut std::ffi::c_char, usize) -> usize) -> Vec<String> {
    // SAFETY: a null buffer asks for the length only.
    let need = unsafe { query(std::ptr::null_mut(), 0) };
    let mut buf = vec![0u8; need];
    // SAFETY: `buf` is writable for `need` bytes; the shim writes at
    // most `cap` bytes.
    let got = unsafe { query(buf.as_mut_ptr().cast(), need) };
    buf.truncate(got.min(need));
    String::from_utf8_lossy(&buf)
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

/// Settings value prefix for a family picked from the installed
/// system fonts (`system:<family>`); anything else is a catalog id.
pub const SYSTEM_PREFIX: &str = "system:";

/// Family lists the shim installs: Japanese scripts fall back to
/// the selected family; Hangul to Noto Sans KR when installed,
/// else the selection. Empty selection = no override (system
/// fallbacks). Pure, for tests.
pub fn fallback_lists(selected: &str) -> (String, String) {
    if let Some(family) = selected.strip_prefix(SYSTEM_PREFIX).map(str::trim) {
        if family.is_empty() {
            return (String::new(), String::new());
        }
        let mut hangul = Vec::new();
        if let Some(kr) = find("noto-sans-kr").filter(|f| is_installed(f)) {
            hangul.push(kr.family);
        }
        hangul.push(family);
        return (family.to_string(), hangul.join("\n"));
    }
    let Some(spec) = find(selected).filter(|f| is_installed(f)) else {
        return (String::new(), String::new());
    };
    let mut hangul = Vec::new();
    if let Some(kr) = find("noto-sans-kr").filter(|f| is_installed(f)) {
        hangul.push(kr.family);
    }
    if spec.id != "noto-sans-kr" {
        hangul.push(spec.family);
    }
    (spec.family.to_string(), hangul.join("\n"))
}

/// Install the script fallbacks for `selected` (GUI thread, after
/// the application exists).
pub fn apply_fallbacks(selected: &str) {
    let (ja, hangul) = fallback_lists(selected);
    let (Ok(ja), Ok(hangul)) = (std::ffi::CString::new(ja), std::ffi::CString::new(hangul)) else {
        return;
    };
    // SAFETY: both pointers are valid NUL-terminated strings for
    // the call; the shim copies them and touches only Qt statics.
    unsafe { bj_set_script_fallbacks(ja.as_ptr(), hangul.as_ptr()) };
}
