//! The small rules of the guard that look at one name or one XML part.
//!
//! Pattern: Guard helper – pure functions on bytes and names, no state.

use crate::refusal::Refusal;

/// What stands in an XML part that no format package reads: a document type or an entity (the way into entity expansion).
const FORBIDDEN_XML: [&[u8]; 2] = [b"<!doctype", b"<!entity"];

pub(crate) fn name_outside(name: &str) -> bool {
    // a `:` is a drive (`C:x`) or a stream (`a:b`) on Windows and has no place in the part names of a document container
    name.contains(':')
        || name.starts_with('/')
        || name.contains('\\')
        || name.contains('\0')
        || name.split('/').any(|part| part == "..")
}

pub(crate) fn ends_with_any(name: &str, endings: &[&str]) -> bool {
    let lower = name.to_ascii_lowercase();
    endings.iter().any(|end| lower.ends_with(end))
}

fn contains_ci(hay: &[u8], needle: &[u8]) -> bool {
    let lower: Vec<u8> = hay.iter().map(u8::to_ascii_lowercase).collect();
    lower.windows(needle.len()).any(|w| w == needle)
}

/// An XML part must be UTF-8 without a NUL byte (UTF-16 spells a declaration with zero bytes between the letters) and must hold no
/// document type or entity.
pub(crate) fn clean_xml(bytes: &[u8]) -> Result<(), Refusal> {
    if bytes.contains(&0) {
        return Err(Refusal::XmlNotUtf8);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| Refusal::XmlNotUtf8)?;
    if FORBIDDEN_XML
        .iter()
        .any(|f| contains_ci(text.as_bytes(), f))
    {
        return Err(Refusal::XmlDeclaration);
    }
    Ok(())
}
