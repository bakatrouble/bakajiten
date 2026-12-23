//! KanjiVG parsing (build-time only).
//!
//! KanjiVG (https://kanjivg.tagaini.net) ships one SVG per character,
//! e.g. `00001.svg` containing `<g id="kvg:00001">` with one `<path>`
//! per stroke, plus an aggregate `kanjivg.xml` dump. Both layouts are
//! supported by [`load_path`].
//!
//! Only the `d` attribute of each `<path>` is interpreted. M/L/C/Q
//! segments are flattened by sampling; everything else is skipped.
//!
//! This module exists solely to build the kanji stroke records
//! from a KanjiVG checkout. Runtime recognition never touches XML.

use super::error::{Error, Result};
use dict::kanji::{Point, Stroke};
use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::BTreeMap;
use std::path::Path;

mod path;

pub use path::parse_path_d;

/// One KanjiVG character: Unicode codepoint + ordered strokes.
///
/// Build-time intermediate — only `character` + `strokes` survive into
/// the model file. `id` orders entries deterministically (and decodes
/// the codepoint when no `kvg:element` label exists). The per-stroke
/// `kvg:type` nomenclature is ignored: the matcher never sees it.
#[derive(Debug, Clone)]
pub struct KanjiVgEntry {
    /// Unicode character, if the id/element encodes one.
    pub character: Option<char>,
    /// KanjiVG id, e.g. `00041` or `04e00`.
    pub id: String,
    /// Ordered pen strokes in 0..255 pen space (scaled from the
    /// native 109x109 at parse time).
    pub strokes: Vec<Stroke>,
}

impl KanjiVgEntry {
    pub fn new(character: Option<char>, id: String, strokes: Vec<Stroke>) -> Self {
        Self {
            character,
            id,
            strokes,
        }
    }

    /// True for the canonical file of its character: a bare glyph id
    /// (`04e00`, not `04e00-Kaisho`) that decodes to the entry's own
    /// character. Rejects style/order variants (`-Kaisho`, `-VtLst`,
    /// `-HzFst`, …) and mislabeled files (`06a45.svg` carries 機).
    pub fn is_canonical(&self) -> bool {
        let Some(ch) = self.character else {
            return false;
        };
        is_bare_glyph_id(&self.id) && id_to_char(&self.id) == Some(ch)
    }
}

/// Load every entry found at `path`: either a directory of `*.svg` files
/// or a single `kanjivg.xml` / `*.svg` / `*.xml` file. Calls
/// `on_file` once per file parsed (progress hook; use [`load_path`]
/// to ignore it).
pub fn load_path(path: &Path) -> Result<Vec<KanjiVgEntry>> {
    load_path_with(path, &mut || {})
}

/// [`load_path`] with a per-file progress callback.
pub fn load_path_with(path: &Path, on_file: &mut dyn FnMut()) -> Result<Vec<KanjiVgEntry>> {
    if path.is_dir() {
        load_dir_with(path, on_file)
    } else {
        let text = std::fs::read_to_string(path)?;
        on_file();
        parse_kanjivg_xml(&text)
    }
}

/// Load a directory of per-character `*.svg` files.
pub fn load_dir(dir: &Path) -> Result<Vec<KanjiVgEntry>> {
    load_dir_with(dir, &mut || {})
}

/// [`load_dir`] with a per-file progress callback.
pub fn load_dir_with(dir: &Path, on_file: &mut dyn FnMut()) -> Result<Vec<KanjiVgEntry>> {
    let mut out = Vec::new();
    let rd = std::fs::read_dir(dir)?;
    let mut files: Vec<_> = rd.filter_map(|e| e.ok()).collect();
    files.sort_by_key(|e| e.file_name());
    for f in files {
        let p = f.path();
        if p.extension().and_then(|e| e.to_str()) != Some("svg") {
            continue;
        }
        let text = std::fs::read_to_string(&p)?;
        on_file();
        // Each file holds exactly one character; parse leniently and keep all.
        for e in parse_kanjivg_xml(&text)? {
            out.push(e);
        }
    }
    Ok(out)
}

/// Parse KanjiVG XML text (single glyph or full dump) into entries.
#[allow(
    clippy::cognitive_complexity,
    reason = "single-pass XML walker; branches are the KanjiVG element cases"
)]
pub fn parse_kanjivg_xml(xml: &str) -> Result<Vec<KanjiVgEntry>> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    // char id -> list of (stroke_order, d_attr). Stroke order
    // is document order unless the path id ends with `-sN`.
    let mut glyphs: BTreeMap<String, Vec<(usize, String)>> = BTreeMap::new();
    // char id -> kvg:element character seen on its <g> (authoritative label;
    // covers old decimal-serial files like 00021.svg whose id is not a codepoint).
    let mut elements: BTreeMap<String, char> = BTreeMap::new();
    let mut order_counter: BTreeMap<String, usize> = BTreeMap::new();
    // stack of enclosing <g>/<kanji> ids (bare id without "kvg:" prefix)
    let mut gstack: Vec<Option<String>> = Vec::new();
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let name = e.name();
                let name = name.as_ref();
                if name == "g" || name == "kanji" {
                    let mut gid: Option<String> = None;
                    let mut element: Option<String> = None;
                    for attr in e.attributes().flatten() {
                        match attr.key.as_ref() {
                            "id" => {
                                let v = attr
                                    .normalized_value(quick_xml::XmlVersion::Explicit1_0)
                                    .map(|s| s.into_owned())
                                    .unwrap_or_default();
                                // ids look like "kvg:04e00" or "kvg:04e00-g1"
                                if let Some(stripped) = v.strip_prefix("kvg:") {
                                    gid = Some(stripped.to_string());
                                }
                            }
                            "kvg:element" => {
                                element = attr
                                    .normalized_value(quick_xml::XmlVersion::Explicit1_0)
                                    .map(|s| s.into_owned())
                                    .ok();
                            }
                            _ => {}
                        }
                    }
                    if let (Some(g), Some(el)) = (gid.clone(), element) {
                        // Record single-character element labels on bare glyph
                        // groups only (skip StrokePaths_/StrokeNumbers_ wrappers
                        // and -gN sub-component groups).
                        if is_bare_glyph_id(&g) {
                            let mut chars = el.chars();
                            if let (Some(ch), None) = (chars.next(), chars.next()) {
                                elements.entry(g).or_insert(ch);
                            }
                        }
                    }
                    if e.is_empty() {
                        // empty <g/> : nothing to push
                    } else {
                        gstack.push(gid);
                    }
                } else if name == "path" {
                    let mut d: Option<String> = None;
                    let mut pid: Option<String> = None;
                    for attr in e.attributes().flatten() {
                        match attr.key.as_ref() {
                            "d" => {
                                d = attr
                                    .normalized_value(quick_xml::XmlVersion::Explicit1_0)
                                    .map(|s| s.into_owned())
                                    .ok();
                            }
                            "id" => {
                                pid = attr
                                    .normalized_value(quick_xml::XmlVersion::Explicit1_0)
                                    .map(|s| s.into_owned())
                                    .ok();
                            }
                            _ => {}
                        }
                    }
                    if let Some(d) = d {
                        // Owning glyph = nearest enclosing bare glyph id
                        // (skips StrokePaths_/StrokeNumbers_ wrappers and
                        // -gN sub-component groups), else path id prefix.
                        let mut owner: Option<String> = None;
                        for g in gstack.iter().rev().flatten() {
                            if is_bare_glyph_id(g) {
                                owner = Some(g.clone());
                                break;
                            }
                        }
                        if owner.is_none()
                            && let Some(pid) = &pid
                                && let Some(stripped) = pid.strip_prefix("kvg:") {
                                    let base = stripped.split("-s").next().unwrap_or(stripped);
                                    owner = Some(base.to_string());
                                }
                        if let Some(owner) = owner {
                            let order =
                                stroke_order_from_path_id(pid.as_deref()).unwrap_or_else(|| {
                                    let c = order_counter.entry(owner.clone()).or_insert(0);
                                    *c += 1;
                                    *c
                                });
                            glyphs.entry(owner).or_default().push((order, d));
                        }
                    }
                }
                // Empty events need no stack handling; Start already pushed.
                if e.is_empty() {
                    // nothing
                }
            }
            Ok(Event::End(e)) => {
                if e.name().as_ref() == "g" || e.name().as_ref() == "kanji" {
                    gstack.pop();
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::Xml(e)),
            _ => {}
        }
        buf.clear();
    }

    let mut entries = Vec::new();
    for (id, mut strokes) in glyphs {
        strokes.sort_by_key(|(o, _)| *o);
        let mut parsed = Vec::new();
        for (_, d) in strokes {
            if let Some(s) = parse_path_d(&d)
                && !s.is_empty() {
                    // KanjiVG's native 109-box → pen space (0..255).
                    parsed.push(Stroke::new(
                        s.0.iter()
                            .map(|p| Point::new(p.x * 255.0 / 109.0, p.y * 255.0 / 109.0))
                            .collect(),
                    ));
                }
        }
        if parsed.is_empty() {
            continue;
        }
        // Prefer the kvg:element label recorded on the glyph group (works
        // for old decimal-serial ids too); fall back to hex id decoding.
        let character = elements.get(&id).copied().or_else(|| id_to_char(&id));
        entries.push(KanjiVgEntry::new(character, id, parsed));
    }
    // Deterministic order by id for reproducible label maps.
    entries.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(entries)
}

/// True for bare glyph group ids: `04e00`, `00021` (no StrokePaths_/
/// StrokeNumbers_ wrappers, no -gN sub-component suffix, no -sN stroke suffix).
fn is_bare_glyph_id(id: &str) -> bool {
    if id.contains('_') || id.contains("-g") || id.contains("-s") {
        return false;
    }
    let base = id.split('-').next().unwrap_or(id);
    // Hex codepoints (04e00) or decimal serials (00021): 4-6 alnum chars.
    (4..=6).contains(&base.len()) && base.chars().all(|c| c.is_ascii_hexdigit())
}

/// Extract trailing `-sN` stroke number from a path id like `kvg:04e00-s3`.
fn stroke_order_from_path_id(pid: Option<&str>) -> Option<usize> {
    let pid = pid?;
    let after = pid.rsplit("-s").next()?;
    // make sure there really was a "-s" separator
    if !pid.contains("-s") {
        return None;
    }
    after.parse::<usize>().ok()
}

/// Map a KanjiVG id to a char when it encodes a Unicode codepoint.
/// Accepts 4-6 hex digits (`04e00` -> U+4E00). Decimal ids like `00001`
/// (old JIS-style serials) return None.
pub fn id_to_char(id: &str) -> Option<char> {
    let base = id.split('-').next().unwrap_or(id);
    if base.len() < 4 || base.len() > 6 || !base.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    // Heuristic: KanjiVG codepoint ids are lowercase hex in practice;
    // all-decimal 5-digit serials (00001..) are not codepoints.
    if base.len() == 5 && base.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    u32::from_str_radix(base, 16).ok().and_then(char::from_u32)
}
