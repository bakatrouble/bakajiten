//! Raw streaming parsers for `JMdict.xml` and `JMnedict.xml`.
//!
//! Both files share the entry skeleton (`ent_seq`, `k_ele*`,
//! `r_ele*`) and differ only in the payload: JMdict entries carry
//! `sense*` (parts of speech, glosses), JMnedict entries carry
//! `trans*` (name types, transliterations). One parser reads either;
//! the unused side simply stays empty.
//!
//! Raw means raw: no normalization, no entity expansion (DTD entity
//! refs like `&adj-i;` / `&n;` are kept literally — expansion is the
//! converter's job), no validation beyond well-formedness. Unknown
//! elements are skipped so format additions don't break the build.
//! Streaming (SAX-style) throughout: parsing never holds more than
//! one entry, so the 150 MB inputs stay at constant memory.
//!
//! Entry points: [`parse_file`] (stream from disk with a callback),
//! [`parse_str`] (small inputs, collects — tests).

use super::error::{Error, Result};
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use std::io::BufRead;
use std::path::Path;

mod model;

pub use model::{
    Entry, Gloss, KanjiElement, LangSource, ReadingElement, Sense, TransDetail, Translation,
};

/// Stream-parse a file, calling `emit` once per entry. Constant
/// memory regardless of file size. Returns the `<!-- ... created:
/// YYYY-MM-DD -->` header version when the stream carries one.
pub fn parse_file(path: &Path, emit: impl FnMut(Entry)) -> Result<Option<String>> {
    let file = std::fs::File::open(path)?;
    parse_reader(std::io::BufReader::new(file), emit)
}

/// Stream-parse any buffered reader, calling `emit` once per entry.
/// Returns the header version when the stream carries one.
pub fn parse_reader<R: BufRead>(reader: R, mut emit: impl FnMut(Entry)) -> Result<Option<String>> {
    let mut reader = Reader::from_reader(reader);
    reader.config_mut().trim_text(true);
    let mut version = None;
    parse_inner(&mut reader, &mut emit, &mut version)?;
    Ok(version)
}

/// Parse a small XML string, collecting entries (unit tests). A
/// header version, if any, is discarded (use [`parse_reader`] for it).
pub fn parse_str(xml: &str) -> Result<Vec<Entry>> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut out = Vec::new();
    let mut version = None;
    parse_inner(&mut reader, &mut |e| out.push(e), &mut version)?;
    Ok(out)
}

fn parse_inner<R: BufRead>(
    reader: &mut Reader<R>,
    emit: &mut dyn FnMut(Entry),
    version: &mut Option<String>,
) -> Result<()> {
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) if e.name().as_ref() == "entry" => {
                emit(read_entry(reader)?);
            }
            Ok(Event::Comment(ref e)) if version.is_none() => {
                // Header version (`<!-- JMdict created: YYYY-MM-DD -->`):
                // first `created:` wins, later comments are data.
                let text: &str = e;
                if let Some(rest) = text.split("created:").nth(1)
                    && let Some(token) = rest.split_whitespace().next()
                        && !token.is_empty() {
                            *version = Some(token.to_owned());
                        }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::Xml(e)),
            _ => {}
        }
    }
    Ok(())
}

/// One `<entry>…</entry>` (reader sits just past `<entry>`).
fn read_entry<R: BufRead>(reader: &mut Reader<R>) -> Result<Entry> {
    let mut entry = Entry::default();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                let name = e.name();
                if name.as_ref() == "ent_seq" {
                    entry.ent_seq = read_text(reader)?
                        .parse()
                        .map_err(|_| Error::Bad("ent_seq is not a number".into()))?;
                } else if name.as_ref() == "k_ele" {
                    entry.kanji.push(read_kanji(reader)?);
                } else if name.as_ref() == "r_ele" {
                    entry.readings.push(read_reading(reader)?);
                } else if name.as_ref() == "sense" {
                    entry.senses.push(read_sense(reader)?);
                } else if name.as_ref() == "trans" {
                    entry.translations.push(read_translation(reader)?);
                }
                // Anything else (info blocks, future tags): skipped —
                // the loop only reacts to known children.
            }
            Ok(Event::End(ref e)) if e.name().as_ref() == "entry" => break,
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::Xml(e)),
            _ => {}
        }
    }
    Ok(entry)
}

/// One `<k_ele>…</k_ele>`.
fn read_kanji<R: BufRead>(reader: &mut Reader<R>) -> Result<KanjiElement> {
    let mut out = KanjiElement::default();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                let name = e.name();
                if name.as_ref() == "keb" {
                    out.keb = read_text(reader)?;
                } else if name.as_ref() == "ke_inf" {
                    out.info.push(read_text(reader)?);
                } else if name.as_ref() == "ke_pri" {
                    out.priorities.push(read_text(reader)?);
                }
            }
            Ok(Event::End(ref e)) if e.name().as_ref() == "k_ele" => break,
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::Xml(e)),
            _ => {}
        }
    }
    Ok(out)
}

/// One `<r_ele>…</r_ele>`.
fn read_reading<R: BufRead>(reader: &mut Reader<R>) -> Result<ReadingElement> {
    let mut out = ReadingElement::default();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => reading_leaf(reader, e, false, &mut out)?,
            Ok(Event::Empty(ref e)) => reading_leaf(reader, e, true, &mut out)?,
            Ok(Event::End(ref e)) if e.name().as_ref() == "r_ele" => break,
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::Xml(e)),
            _ => {}
        }
    }
    Ok(out)
}

/// One leaf inside `<r_ele>`. `empty` mirrors Start vs Empty: an
/// empty tag carries no text, so reading past it would swallow the
/// next sibling's text.
fn reading_leaf<R: BufRead>(
    reader: &mut Reader<R>,
    e: &BytesStart<'_>,
    empty: bool,
    out: &mut ReadingElement,
) -> Result<()> {
    let name = e.name();
    // Lazily read: unknown leaves must not consume anything, and
    // empty leaves have nothing to consume.
    let mut text = || {
        if empty {
            Ok(String::new())
        } else {
            read_text(reader)
        }
    };
    if name.as_ref() == "reb" {
        out.reb = text()?;
    } else if name.as_ref() == "re_nokanji" {
        out.nokanji = true;
    } else if name.as_ref() == "re_restr" {
        out.restricted_to.push(text()?);
    } else if name.as_ref() == "re_inf" {
        out.info.push(text()?);
    } else if name.as_ref() == "re_pri" {
        out.priorities.push(text()?);
    }
    Ok(())
}

/// One `<sense>…</sense>` (JMdict).
fn read_sense<R: BufRead>(reader: &mut Reader<R>) -> Result<Sense> {
    let mut out = Sense::default();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => sense_leaf(reader, e, false, &mut out)?,
            Ok(Event::Empty(ref e)) => sense_leaf(reader, e, true, &mut out)?,
            Ok(Event::End(ref e)) if e.name().as_ref() == "sense" => break,
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::Xml(e)),
            _ => {}
        }
    }
    Ok(out)
}

/// One leaf inside `<sense>` (see [`reading_leaf`] for `empty`).
fn sense_leaf<R: BufRead>(
    reader: &mut Reader<R>,
    e: &BytesStart<'_>,
    empty: bool,
    out: &mut Sense,
) -> Result<()> {
    let name = e.name();
    let mut text = || {
        if empty {
            Ok(String::new())
        } else {
            read_text(reader)
        }
    };
    if name.as_ref() == "gloss" {
        out.glosses.push(Gloss {
            lang: attr(e, "xml:lang"),
            gender: attr(e, "g_gend"),
            typ: attr(e, "g_type"),
            text: text()?,
        });
    } else if name.as_ref() == "lsource" {
        out.sources.push(LangSource {
            lang: attr(e, "xml:lang"),
            text: text()?,
        });
    } else if name.as_ref() == "stagk" {
        out.stagk.push(text()?);
    } else if name.as_ref() == "stagr" {
        out.stagr.push(text()?);
    } else if name.as_ref() == "pos" {
        out.pos.push(text()?);
    } else if name.as_ref() == "xref" {
        out.xref.push(text()?);
    } else if name.as_ref() == "ant" {
        out.ant.push(text()?);
    } else if name.as_ref() == "field" {
        out.field.push(text()?);
    } else if name.as_ref() == "misc" {
        out.misc.push(text()?);
    } else if name.as_ref() == "s_inf" {
        out.info.push(text()?);
    }
    Ok(())
}

/// One `<trans>…</trans>` (JMnedict).
fn read_translation<R: BufRead>(reader: &mut Reader<R>) -> Result<Translation> {
    let mut out = Translation::default();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => trans_leaf(reader, e, false, &mut out)?,
            Ok(Event::Empty(ref e)) => trans_leaf(reader, e, true, &mut out)?,
            Ok(Event::End(ref e)) if e.name().as_ref() == "trans" => break,
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::Xml(e)),
            _ => {}
        }
    }
    Ok(out)
}

/// One leaf inside `<trans>` (see [`reading_leaf`] for `empty`).
fn trans_leaf<R: BufRead>(
    reader: &mut Reader<R>,
    e: &BytesStart<'_>,
    empty: bool,
    out: &mut Translation,
) -> Result<()> {
    let name = e.name();
    let mut text = || {
        if empty {
            Ok(String::new())
        } else {
            read_text(reader)
        }
    };
    if name.as_ref() == "name_type" {
        out.name_types.push(text()?);
    } else if name.as_ref() == "trans_det" {
        out.details.push(TransDetail {
            lang: attr(e, "xml:lang"),
            text: text()?,
        });
    }
    Ok(())
}

/// Text content of the element just opened (consumes through its end
/// tag). Adjacent text runs concatenate. Entity refs (`&n;`,
/// `&amp;`, …) arrive as their own events and rebuild literally —
/// raw means raw, no expansion.
fn read_text<R: BufRead>(reader: &mut Reader<R>) -> Result<String> {
    let mut buf = Vec::new();
    let mut out = String::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Text(ref e)) => {
                out.push_str(e);
            }
            // Entity refs (`&n;`, `&amp;`, …) arrive as their own
            // event, splitting the surrounding text. Rebuild the
            // literal spelling — raw means raw, no expansion.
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
