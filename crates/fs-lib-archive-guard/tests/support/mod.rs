#![allow(dead_code)] // every test crate that includes this module uses a part of the builders
//! Builders for the containers the rows break: a clean zip, and the same zip with one field of its headers changed.
//!
//! Pattern: Test Data Builder – every broken container is made from a clean one by changing named bytes, so a row says what it breaks.

use std::io::Write as _;

use fs_lib_archive_guard::Policy;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

/// The policy of the rows: XML parts end in `.xml`, `.zip` is an archive, `media/` is a marker.
pub const POLICY: Policy = Policy {
    xml_endings: &[".xml"],
    archive_endings: &[".zip", ".docx"],
    markers: &[("media/", "pictures"), ("embed/", "objects")],
};

/// A zip with the entries `(name, bytes, deflate)`.
pub fn zip_of(entries: &[(&str, &[u8], bool)]) -> Vec<u8> {
    let mut zip = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, bytes, deflate) in entries {
        let method = if *deflate {
            CompressionMethod::Deflated
        } else {
            CompressionMethod::Stored
        };
        zip.start_file(
            *name,
            SimpleFileOptions::default().compression_method(method),
        )
        .unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// The offset of the first central directory header (`PK\x01\x02`) at or after `from`.
pub fn central(data: &[u8], from: usize) -> usize {
    from + data[from..]
        .windows(4)
        .position(|w| w == [0x50, 0x4b, 0x01, 0x02])
        .unwrap()
}

/// The offset of the end record.
pub fn end_record(data: &[u8]) -> usize {
    data.windows(4)
        .rposition(|w| w == [0x50, 0x4b, 0x05, 0x06])
        .unwrap()
}

/// `data` with `bytes` written at `at`.
pub fn patched(mut data: Vec<u8>, at: usize, bytes: &[u8]) -> Vec<u8> {
    data[at..at + bytes.len()].copy_from_slice(bytes);
    data
}

/// `data` with the archive comment `comment` (the length field of the end record says so).
pub fn with_comment(data: &[u8], comment: &[u8]) -> Vec<u8> {
    let end = end_record(data);
    let mut out = data[..end + 22].to_vec();
    out[end + 20..end + 22].copy_from_slice(&u16::try_from(comment.len()).unwrap().to_le_bytes());
    out.extend_from_slice(comment);
    out
}

/// A fake end record that says zip64 (`count` = 0xffff) and whose own comment length reaches the end of the data it stands in.
pub fn fake_end_record() -> Vec<u8> {
    let mut fake = vec![0x50, 0x4b, 0x05, 0x06];
    fake.extend_from_slice(&[0; 6]);
    fake.extend_from_slice(&[0xff, 0xff]); // count: "see zip64"
    fake.extend_from_slice(&[0; 10]);
    fake.extend_from_slice(&[0, 0]); // its comment length: 0, so it reaches exactly the end of the comment
    fake
}
