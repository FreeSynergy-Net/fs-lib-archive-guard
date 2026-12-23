//! The check of a zip container BEFORE a converter sees it.
//!
//! Pattern: Guard – the central directory is read first (names, methods, ratio, declared total), then every entry is read ONCE and
//! must hold exactly the bytes its header declares; the real size and the real total are counted WHILE inflating and the read
//! stops at the bound, never after a full inflate. The converter is handed bytes that kept every bound.

use std::collections::HashSet;
use std::io::{Cursor, Read};

use zip::{CompressionMethod, ZipArchive};

use crate::header::{declared_entries, end_record, local_name, uses_zip64};
use crate::limits::Limits;
use crate::policy::{Found, Policy};
use crate::refusal::Refusal;
use crate::rules::{clean_xml, ends_with_any, name_outside};

/// The first four bytes of a zip entry: an entry that starts so is an archive, whatever its name says.
const ZIP_MAGIC: [u8; 4] = [0x50, 0x4b, 0x03, 0x04];
/// Reads up to `buf.len()` bytes, as many as the entry has.
fn fill(from: &mut impl Read, buf: &mut [u8]) -> Result<usize, Refusal> {
    let mut at = 0;
    while at < buf.len() {
        match from.read(&mut buf[at..]) {
            Ok(0) => break,
            Ok(n) => at += n,
            Err(_) => return Err(Refusal::SizeLies),
        }
    }
    Ok(at)
}

/// Reads entry `index` once, at most what its header declared plus one byte (and at most `room`): returns what it really holds. A
/// lying header (the real size is not the declared one), a nested archive by magic bytes or a running total past `room` is refused.
fn proven(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    index: usize,
    keep: bool,
    room: u64,
) -> Result<(u64, Vec<u8>), Refusal> {
    let mut entry = zip.by_index(index).map_err(|_| Refusal::NotZip)?;
    let declared = entry.size();
    let cap = declared.min(room).saturating_add(1);
    let mut head = [0_u8; 4];
    let first = fill(&mut (&mut entry).take(cap), &mut head)?;
    if first == head.len() && head == ZIP_MAGIC {
        return Err(Refusal::NestedArchive);
    }
    let first_len = u64::try_from(first).unwrap_or(u64::MAX);
    let mut bytes = head[..first].to_vec();
    let rest = cap - first_len;
    let more = if keep {
        let mut tail = Vec::new();
        let n = (&mut entry)
            .take(rest)
            .read_to_end(&mut tail)
            .map_err(|_| Refusal::SizeLies)?;
        bytes.extend_from_slice(&tail);
        u64::try_from(n).unwrap_or(u64::MAX)
    } else {
        std::io::copy(&mut (&mut entry).take(rest), &mut std::io::sink())
            .map_err(|_| Refusal::SizeLies)?
    };
    let real = first_len + more;
    if real > room {
        return Err(Refusal::TooLargeUnpacked);
    }
    if real != declared {
        return Err(Refusal::SizeLies);
    }
    Ok((real, if keep { bytes } else { Vec::new() }))
}

/// The container `data` against `limits` and the rules of `policy`.
///
/// # Errors
/// The [`Refusal`] that names the first bound or rule the container breaks.
pub fn check(data: &[u8], limits: &Limits, policy: &Policy) -> Result<Found, Refusal> {
    let end = end_record(data)
        .map_err(|()| Refusal::EndRecord)?
        .ok_or(Refusal::NotZip)?;
    if uses_zip64(data, end) {
        return Err(Refusal::Zip64);
    }
    let mut zip = ZipArchive::new(Cursor::new(data)).map_err(|_| Refusal::NotZip)?;
    if zip.len() > limits.entries() {
        return Err(Refusal::TooManyEntries);
    }
    // the reader keeps one entry per name: fewer listed than declared means two entries shared a name
    if declared_entries(data, end).is_some_and(|declared| declared != zip.len()) {
        return Err(Refusal::DuplicateName);
    }
    let (mut declared_total, mut markers) = (0_u64, Vec::new());
    let mut names = HashSet::new();
    let mut xml = Vec::new();
    for index in 0..zip.len() {
        let entry = zip.by_index_raw(index).map_err(|_| Refusal::NotZip)?;
        let name = entry.name().to_owned();
        if name_outside(&name) {
            return Err(Refusal::PathOutside);
        }
        if ends_with_any(&name, policy.archive_endings) {
            return Err(Refusal::NestedArchive);
        }
        if !names.insert(name.clone()) {
            return Err(Refusal::DuplicateName);
        }
        if entry.encrypted() {
            return Err(Refusal::Encrypted);
        }
        if !matches!(
            entry.compression(),
            CompressionMethod::Stored | CompressionMethod::Deflated
        ) {
            return Err(Refusal::Method);
        }
        if local_name(data, entry.header_start()) != Some(name.as_bytes()) {
            return Err(Refusal::NameMismatch);
        }
        let (size, packed) = (entry.size(), entry.compressed_size());
        let ratio_broken = size
            .checked_div(packed)
            .map_or(size > 0, |ratio| ratio > limits.ratio());
        if ratio_broken {
            return Err(Refusal::BombRatio);
        }
        declared_total = declared_total.saturating_add(size);
        if declared_total > limits.unpacked() {
            return Err(Refusal::TooLargeUnpacked);
        }
        for (prefix, marker) in policy.markers {
            if name.starts_with(prefix) && !markers.contains(marker) {
                markers.push(*marker);
            }
        }
        if ends_with_any(&name, policy.xml_endings) {
            xml.push(index);
        }
    }
    let mut real_total = 0_u64;
    for index in 0..zip.len() {
        let keep = xml.contains(&index);
        let room = limits.unpacked() - real_total;
        let (real, bytes) = proven(&mut zip, index, keep, room)?;
        real_total += real;
        if keep {
            clean_xml(&bytes)?;
        }
    }
    markers.sort_by_key(|m| policy.markers.iter().position(|(_, name)| name == m));
    Ok(Found { markers })
}

/// One named part of a container that [`check`] has passed, read up to `max` bytes.
///
/// # Errors
/// [`Refusal::NoSuchEntry`] when the part is not there, [`Refusal::TooLargeUnpacked`] when it holds more than `max`.
pub fn read_entry(data: &[u8], name: &str, max: u64) -> Result<Vec<u8>, Refusal> {
    let mut zip = ZipArchive::new(Cursor::new(data)).map_err(|_| Refusal::NotZip)?;
    let entry = zip.by_name(name).map_err(|_| Refusal::NoSuchEntry)?;
    let mut bytes = Vec::new();
    entry
        .take(max.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|_| Refusal::SizeLies)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > max {
        return Err(Refusal::TooLargeUnpacked);
    }
    Ok(bytes)
}

/// The names of all entries of a container that [`check`] has passed, in the order of the central directory.
///
/// # Errors
/// [`Refusal::NotZip`] when the bytes are no zip container.
pub fn entry_names(data: &[u8]) -> Result<Vec<String>, Refusal> {
    let mut zip = ZipArchive::new(Cursor::new(data)).map_err(|_| Refusal::NotZip)?;
    (0..zip.len())
        .map(|index| {
            zip.by_index_raw(index)
                .map(|entry| entry.name().to_owned())
                .map_err(|_| Refusal::NotZip)
        })
        .collect()
}
