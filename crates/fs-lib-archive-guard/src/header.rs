//! Facts read from the raw bytes of a zip file, where the zip reader would hide them.
//!
//! Pattern: Guard helper – a zip file names every entry twice (central directory and local header) and may say its counts in a
//! second, "zip64" form; a reader may use either, so a file whose two names differ, or that needs zip64, is refused.

const LOCAL_SIGNATURE: [u8; 4] = [0x50, 0x4b, 0x03, 0x04];
const NAME_LENGTH_AT: usize = 26;
const NAME_AT: usize = 30;

/// The name bytes of the local header that starts at `offset`; `None` when the header is cut off or is none.
#[must_use]
pub fn local_name(data: &[u8], offset: u64) -> Option<&[u8]> {
    let start = usize::try_from(offset).ok()?;
    let head = data.get(start..start.checked_add(NAME_AT)?)?;
    if head[..4] != LOCAL_SIGNATURE {
        return None;
    }
    let length = usize::from(u16::from_le_bytes([
        head[NAME_LENGTH_AT],
        head[NAME_LENGTH_AT + 1],
    ]));
    let from = start + NAME_AT;
    data.get(from..from.checked_add(length)?)
}

const END_SIGNATURE: [u8; 4] = [0x50, 0x4b, 0x05, 0x06];
const ZIP64_LOCATOR: [u8; 4] = [0x50, 0x4b, 0x06, 0x07];
const END_LENGTH: usize = 22;
const COMMENT_LENGTH_AT: usize = 20;
const TOTAL_ENTRIES_AT: usize = 10;
const DIRECTORY_SIZE_AT: usize = 12;
const DIRECTORY_OFFSET_AT: usize = 16;
/// The length of the zip64 end-of-central-directory locator, which stands right before the end record.
const LOCATOR_LENGTH: usize = 20;
/// The end record is followed by a comment of at most this many bytes.
const MAX_COMMENT: usize = 65_535;

/// Where the end record stands.
///
/// The record may be followed by a comment, and a comment can hold the four bytes of a record signature: a reader that uses the real
/// record while these checks read a fake one inside the comment would be told other counts than it uses. So exactly ONE signature
/// may stand in the window where an end record can be, and its comment length must reach exactly the end of the data. `Ok(None)`:
/// there is no end record (the zip reader refuses the file itself); `Err(())`: the end is ambiguous or its comment does not fit.
///
/// # Errors
/// `()` for a second signature in the window or a comment length that does not end at the end of the data.
pub fn end_record(data: &[u8]) -> Result<Option<usize>, ()> {
    let from = data.len().saturating_sub(END_LENGTH + MAX_COMMENT);
    let mut found = data[from..]
        .windows(4)
        .enumerate()
        .filter(|(_, w)| *w == END_SIGNATURE)
        .map(|(at, _)| from + at);
    let Some(at) = found.next() else {
        return Ok(None);
    };
    if found.next().is_some() {
        return Err(());
    }
    let comment = data
        .get(at + COMMENT_LENGTH_AT..at + COMMENT_LENGTH_AT + 2)
        .map(|b| usize::from(u16::from_le_bytes([b[0], b[1]])));
    match comment {
        Some(len) if at + END_LENGTH + len == data.len() => Ok(Some(at)),
        _ => Err(()),
    }
}

/// The number of entries the end record at `end` declares.
///
/// A reader that keeps one entry per name drops a duplicate silently: when this number is larger than what the reader lists, two
/// entries shared a name. A file that needs zip64 is refused before this is asked ([`uses_zip64`]).
#[must_use]
pub fn declared_entries(data: &[u8], end: usize) -> Option<usize> {
    let raw = data.get(end + TOTAL_ENTRIES_AT..end + TOTAL_ENTRIES_AT + 2)?;
    Some(usize::from(u16::from_le_bytes([raw[0], raw[1]])))
}

/// Whether the file needs zip64: a zip64 locator before the end record at `end`, or an end record whose count, directory size or
/// directory offset holds the "see zip64" value. Such a file says its counts and sizes where the checks do not look, so it is refused.
#[must_use]
pub fn uses_zip64(data: &[u8], end: usize) -> bool {
    let locator = end
        .checked_sub(LOCATOR_LENGTH)
        .and_then(|from| data.get(from..from + 4));
    if locator == Some(&ZIP64_LOCATOR[..]) {
        return true;
    }
    let word = |from: usize, len: usize| data.get(end + from..end + from + len);
    let count = word(TOTAL_ENTRIES_AT, 2).is_some_and(|b| b == [0xff, 0xff]);
    let size = word(DIRECTORY_SIZE_AT, 4).is_some_and(|b| b == [0xff; 4]);
    let offset = word(DIRECTORY_OFFSET_AT, 4).is_some_and(|b| b == [0xff; 4]);
    count || size || offset
}
