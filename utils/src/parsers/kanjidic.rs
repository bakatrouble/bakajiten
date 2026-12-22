//! Raw streaming parser for `kanjidic2.xml`.
//!
//! One `<character>` per kanji: literal, codepoints, radicals, misc
//! data (grade/strokes/frequency/JLPT), dictionary references, query
//! codes, readings, and meanings. Attribute metadata (`cp_type`,
//! `dr_type`, `m_vol`/`m_page`, `skip_misgrade`, `var_type`) is kept
//! alongside the text — nothing is interpreted beyond splitting text
//! from tags. Unknown elements are skipped.
//!
//! Entry points: [`parse_file`] (stream from disk with a callback),
//! [`parse_str`] (small inputs, collects — tests), [`creation_date`]
//! (the `<date_of_creation>` header, used as the source version).

use super::error::{Error, Result};
use quick_xml::Reader;
use quick_xml::events::Event;
use std::io::BufRead;
use std::path::Path;

use read::{
    read_codepoint, read_dic_number, read_misc, read_query_code, read_radical,
    read_reading_meaning, read_text,
};

mod model;
mod read;
mod record;

pub use model::{Character, Codepoint, DicRef, Meaning, QueryCode, Radical, Reading, Variant};
pub use record::to_record;

/// Stream-parse a file, calling `emit` once per character. Constant
/// memory regardless of file size.
pub fn parse_file(path: &Path, emit: impl FnMut(Character)) -> Result<()> {
    let file = std::fs::File::open(path)?;
    parse_reader(std::io::BufReader::new(file), emit)
}

/// Read the `<date_of_creation>` header (the source version stamp).
pub fn creation_date(path: &Path) -> Result<String> {
    let file = std::fs::File::open(path)?;
    let mut reader = Reader::from_reader(std::io::BufReader::new(file));
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) if e.name().into_inner() == "date_of_creation" => {
                return read_text(&mut reader);
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::Xml(e)),
            _ => {}
        }
    }
    Err(Error::Bad("kanjidic2: no <date_of_creation> found".into()))
}

/// Stream-parse any buffered reader, calling `emit` once per character.
pub fn parse_reader<R: BufRead>(reader: R, mut emit: impl FnMut(Character)) -> Result<()> {
    let mut reader = Reader::from_reader(reader);
    reader.config_mut().trim_text(true);
    parse_inner(&mut reader, &mut emit)
}

/// Parse a small XML string, collecting characters (unit tests).
pub fn parse_str(xml: &str) -> Result<Vec<Character>> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut out = Vec::new();
    parse_inner(&mut reader, &mut |c| out.push(c))?;
    Ok(out)
}

fn parse_inner<R: BufRead>(reader: &mut Reader<R>, emit: &mut dyn FnMut(Character)) -> Result<()> {
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) if e.name().as_ref() == "character" => {
                emit(read_character(reader)?);
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::Xml(e)),
            _ => {}
        }
    }
    Ok(())
}

/// One `<character>…</character>` (reader sits just past `<character>`).
fn read_character<R: BufRead>(reader: &mut Reader<R>) -> Result<Character> {
    let mut out = Character::default();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                let name = e.name();
                if name.as_ref() == "literal" {
                    out.literal = read_text(reader)?;
                } else if name.as_ref() == "codepoint" {
                    read_codepoint(reader, &mut out)?;
                } else if name.as_ref() == "radical" {
                    read_radical(reader, &mut out)?;
                } else if name.as_ref() == "misc" {
                    read_misc(reader, &mut out)?;
                } else if name.as_ref() == "dic_number" {
                    read_dic_number(reader, &mut out)?;
                } else if name.as_ref() == "query_code" {
                    read_query_code(reader, &mut out)?;
                } else if name.as_ref() == "reading_meaning" {
                    read_reading_meaning(reader, &mut out)?;
                }
            }
            Ok(Event::End(ref e)) if e.name().as_ref() == "character" => break,
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::Xml(e)),
            _ => {}
        }
    }
    Ok(out)
}
