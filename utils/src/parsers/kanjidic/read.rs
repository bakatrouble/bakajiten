//! Per-section readers for one `<character>` element, plus the
//! shared leaf/text helpers they use.

use crate::parsers::error::{Error, Result};
use super::model::{Character, Codepoint, DicRef, Meaning, QueryCode, Radical, Reading, Variant};
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use std::io::BufRead;

/// `<codepoint>` children: `cp_value*` with `cp_type`.
pub(super) fn read_codepoint<R: BufRead>(
    reader: &mut Reader<R>,
    out: &mut Character,
) -> Result<()> {
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => codepoint_leaf(reader, e, false, out)?,
            Ok(Event::Empty(ref e)) => codepoint_leaf(reader, e, true, out)?,
            Ok(Event::End(ref e)) if e.name().as_ref() == "codepoint" => break,
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::Xml(e)),
            _ => {}
        }
    }
    Ok(())
}

/// One leaf inside `<codepoint>` (empty tags carry no text — see
/// `reading_leaf` in `jmdict.rs` for why the split matters).
fn codepoint_leaf<R: BufRead>(
    reader: &mut Reader<R>,
    e: &BytesStart<'_>,
    empty: bool,
    out: &mut Character,
) -> Result<()> {
    if e.name().as_ref() == "cp_value" {
        out.codepoints.push(Codepoint {
            typ: attr(e, "cp_type").unwrap_or_default(),
            value: leaf_text(reader, empty)?,
        });
    }
    Ok(())
}

/// `<radical>` children: `rad_value*` with `rad_type`.
pub(super) fn read_radical<R: BufRead>(reader: &mut Reader<R>, out: &mut Character) -> Result<()> {
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => radical_leaf(reader, e, false, out)?,
            Ok(Event::Empty(ref e)) => radical_leaf(reader, e, true, out)?,
            Ok(Event::End(ref e)) if e.name().as_ref() == "radical" => break,
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::Xml(e)),
            _ => {}
        }
    }
    Ok(())
}

/// One leaf inside `<radical>`. An empty tag carries no number, so
/// there is nothing to push; anything else must parse.
fn radical_leaf<R: BufRead>(
    reader: &mut Reader<R>,
    e: &BytesStart<'_>,
    empty: bool,
    out: &mut Character,
) -> Result<()> {
    if e.name().as_ref() == "rad_value" && !empty {
        out.radicals.push(Radical {
            typ: attr(e, "rad_type").unwrap_or_default(),
            value: leaf_text(reader, empty)?
                .parse()
                .map_err(|_| Error::Bad("rad_value is not a number".into()))?,
        });
    }
    Ok(())
}

/// `<misc>` children: grade, strokes, variants, freq, names, jlpt.
pub(super) fn read_misc<R: BufRead>(reader: &mut Reader<R>, out: &mut Character) -> Result<()> {
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => misc_leaf(reader, e, false, out)?,
            Ok(Event::Empty(ref e)) => misc_leaf(reader, e, true, out)?,
            Ok(Event::End(ref e)) if e.name().as_ref() == "misc" => break,
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::Xml(e)),
            _ => {}
        }
    }
    Ok(())
}

/// One leaf inside `<misc>`. Numeric leaves on empty tags are
/// skipped (no number to parse); variants carry attributes either way.
fn misc_leaf<R: BufRead>(
    reader: &mut Reader<R>,
    e: &BytesStart<'_>,
    empty: bool,
    out: &mut Character,
) -> Result<()> {
    let name = e.name();
    if name.as_ref() == "grade" && !empty {
        out.grade = Some(
            leaf_text(reader, empty)?
                .parse()
                .map_err(|_| Error::Bad("grade is not a number".into()))?,
        );
    } else if name.as_ref() == "stroke_count" && !empty {
        out.strokes.push(
            leaf_text(reader, empty)?
                .parse()
                .map_err(|_| Error::Bad("stroke_count is not a number".into()))?,
        );
    } else if name.as_ref() == "variant" {
        out.variants.push(Variant {
            typ: attr(e, "var_type").unwrap_or_default(),
            text: leaf_text(reader, empty)?,
        });
    } else if name.as_ref() == "freq" && !empty {
        out.freq = Some(
            leaf_text(reader, empty)?
                .parse()
                .map_err(|_| Error::Bad("freq is not a number".into()))?,
        );
    } else if name.as_ref() == "rad_name" {
        out.rad_names.push(leaf_text(reader, empty)?);
    } else if name.as_ref() == "jlpt" && !empty {
        out.jlpt = Some(
            leaf_text(reader, empty)?
                .parse()
                .map_err(|_| Error::Bad("jlpt is not a number".into()))?,
        );
    }
    Ok(())
}

/// `<dic_number>` children: `dic_ref*` with `dr_type` (+ Morohashi
/// `m_vol`/`m_page` on the matching refs).
pub(super) fn read_dic_number<R: BufRead>(
    reader: &mut Reader<R>,
    out: &mut Character,
) -> Result<()> {
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => dic_leaf(reader, e, false, out)?,
            Ok(Event::Empty(ref e)) => dic_leaf(reader, e, true, out)?,
            Ok(Event::End(ref e)) if e.name().as_ref() == "dic_number" => break,
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::Xml(e)),
            _ => {}
        }
    }
    Ok(())
}

/// One leaf inside `<dic_number>`.
fn dic_leaf<R: BufRead>(
    reader: &mut Reader<R>,
    e: &BytesStart<'_>,
    empty: bool,
    out: &mut Character,
) -> Result<()> {
    if e.name().as_ref() == "dic_ref" {
        out.dic_refs.push(DicRef {
            typ: attr(e, "dr_type").unwrap_or_default(),
            text: leaf_text(reader, empty)?,
            volume: attr_num(e, "m_vol"),
            page: attr_num(e, "m_page"),
        });
    }
    Ok(())
}

/// `<query_code>` children: `q_code*` with `qc_type` (+ SKIP
/// `skip_misgrade`).
pub(super) fn read_query_code<R: BufRead>(
    reader: &mut Reader<R>,
    out: &mut Character,
) -> Result<()> {
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => qcode_leaf(reader, e, false, out)?,
            Ok(Event::Empty(ref e)) => qcode_leaf(reader, e, true, out)?,
            Ok(Event::End(ref e)) if e.name().as_ref() == "query_code" => break,
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::Xml(e)),
            _ => {}
        }
    }
    Ok(())
}

/// One leaf inside `<query_code>`.
fn qcode_leaf<R: BufRead>(
    reader: &mut Reader<R>,
    e: &BytesStart<'_>,
    empty: bool,
    out: &mut Character,
) -> Result<()> {
    if e.name().as_ref() == "q_code" {
        out.query_codes.push(QueryCode {
            typ: attr(e, "qc_type").unwrap_or_default(),
            text: leaf_text(reader, empty)?,
            misgrade: attr(e, "skip_misgrade").as_deref() == Some("true"),
        });
    }
    Ok(())
}

/// `<reading_meaning>` children: `rmgroup*` (readings + meanings) and
/// `nanori*`.
pub(super) fn read_reading_meaning<R: BufRead>(
    reader: &mut Reader<R>,
    out: &mut Character,
) -> Result<()> {
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                let name = e.name();
                if name.as_ref() == "rmgroup" {
                    read_rmgroup(reader, out)?;
                } else if name.as_ref() == "nanori" {
                    out.nanori.push(read_text(reader)?);
                }
            }
            Ok(Event::End(ref e)) if e.name().as_ref() == "reading_meaning" => break,
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::Xml(e)),
            _ => {}
        }
    }
    Ok(())
}

/// One `rmgroup`: `reading*` (with `r_type`) and `meaning*` (with
/// optional `m_lang`).
fn read_rmgroup<R: BufRead>(reader: &mut Reader<R>, out: &mut Character) -> Result<()> {
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => rmgroup_leaf(reader, e, false, out)?,
            Ok(Event::Empty(ref e)) => rmgroup_leaf(reader, e, true, out)?,
            Ok(Event::End(ref e)) if e.name().as_ref() == "rmgroup" => break,
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::Xml(e)),
            _ => {}
        }
    }
    Ok(())
}

/// One leaf inside `rmgroup`.
fn rmgroup_leaf<R: BufRead>(
    reader: &mut Reader<R>,
    e: &BytesStart<'_>,
    empty: bool,
    out: &mut Character,
) -> Result<()> {
    let name = e.name();
    if name.as_ref() == "reading" {
        out.readings.push(Reading {
            typ: attr(e, "r_type"),
            text: leaf_text(reader, empty)?,
        });
    } else if name.as_ref() == "meaning" {
        out.meanings.push(Meaning {
            lang: attr(e, "m_lang"),
            text: leaf_text(reader, empty)?,
        });
    }
    Ok(())
}

/// Text content of a leaf element: empty tags yield `""` without
/// consuming anything; start tags read through the end tag. Entity
/// refs rebuild literally (see `read_text`).
fn leaf_text<R: BufRead>(reader: &mut Reader<R>, empty: bool) -> Result<String> {
    if empty {
        Ok(String::new())
    } else {
        read_text(reader)
    }
}

/// Text content of the element just opened (consumes through its end
/// tag). Adjacent text runs concatenate. Entity refs (`&n;`,
/// `&amp;`, …) arrive as their own events and rebuild literally —
/// raw means raw, no expansion.
pub(super) fn read_text<R: BufRead>(reader: &mut Reader<R>) -> Result<String> {
    let mut buf = Vec::new();
    let mut out = String::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Text(ref e)) => {
                out.push_str(e);
            }
            Ok(Event::GeneralRef(ref e)) => {
                let name: &str = e;
                if name.starts_with('&') {
                    out.push_str(name);
                } else {
                    out.push('&');
                    out.push_str(name);
                    out.push(';');
                }
            }
            Ok(Event::End(_)) => break,
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::Xml(e)),
            _ => {}
        }
    }
    Ok(out)
}

/// String attribute of a start/empty tag (`None` when absent).
fn attr(e: &BytesStart<'_>, key: &str) -> Option<String> {
    e.attributes().flatten().find_map(|a| {
        if a.key.as_ref() == key {
            a.normalized_value(quick_xml::XmlVersion::Explicit1_0)
                .ok()
                .map(|s| s.into_owned())
        } else {
            None
        }
    })
}

/// Numeric attribute (`None` when absent or not a number).
fn attr_num(e: &BytesStart<'_>, key: &str) -> Option<u32> {
    attr(e, key)?.parse().ok()
}
