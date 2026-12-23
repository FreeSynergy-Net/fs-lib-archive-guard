//! The guard refuses what a converter must never meet: one row per refusal word, one clean container that passes.
//!
//! Pattern: Contract test – a clean zip, then the same zip with one thing broken; the refusal is the word of that thing.

mod support;

use fs_lib_archive_guard::{Limits, Refusal, check};
use support::{POLICY, central, end_record, patched, zip_of};

fn limits() -> Limits {
    Limits::new(100, 100, 1 << 20)
}

fn refused(data: &[u8]) -> Refusal {
    check(data, &limits(), &POLICY).unwrap_err()
}

fn clean() -> Vec<u8> {
    zip_of(&[
        ("mimetype", b"application/x", false),
        ("word/document.xml", b"<doc>hello</doc>", true),
        ("media/a.png", b"png bytes", false),
    ])
}

#[test]
fn a_clean_container_passes_and_reports_the_markers_in_the_order_of_the_policy() {
    let found = check(&clean(), &limits(), &POLICY).unwrap();
    assert_eq!(found.markers, ["pictures"]);
    assert!(found.has("pictures") && !found.has("objects"));
}

#[test]
fn bytes_that_are_no_zip_are_refused() {
    assert_eq!(refused(b"not a zip at all"), Refusal::NotZip);
    assert_eq!(refused(b""), Refusal::NotZip);
}

#[test]
fn too_many_entries_are_refused() {
    let data = zip_of(&[("a", b"1", false), ("b", b"2", false), ("c", b"3", false)]);
    assert_eq!(
        check(&data, &Limits::new(2, 100, 1 << 20), &POLICY).unwrap_err(),
        Refusal::TooManyEntries
    );
}

#[test]
fn names_that_leave_the_container_are_refused() {
    for name in ["../evil", "a/../../evil", "/abs", "back\\slash"] {
        assert_eq!(
            refused(&zip_of(&[(name, b"x", false)])),
            Refusal::PathOutside,
            "{name}"
        );
    }
}

#[test]
fn a_nested_archive_is_refused_by_its_ending_and_by_its_magic_bytes() {
    assert_eq!(
        refused(&zip_of(&[("inner.zip", b"x", false)])),
        Refusal::NestedArchive
    );
    assert_eq!(
        refused(&zip_of(&[("inner.DOCX", b"x", false)])),
        Refusal::NestedArchive
    );
    let inner = zip_of(&[("a", b"1", false)]);
    // stored, the inner zip shows its own end record in the outer one (refused as an ambiguous end); a stored start of an archive
    // without one, and the inner zip deflated, are found by the magic bytes
    assert_eq!(
        refused(&zip_of(&[("looks-harmless.bin", &inner, false)])),
        Refusal::EndRecord
    );
    assert_eq!(
        refused(&zip_of(&[(
            "looks-harmless.bin",
            b"PK\x03\x04 and then anything",
            false
        )])),
        Refusal::NestedArchive
    );
    assert_eq!(
        refused(&zip_of(&[("looks-harmless.bin", &inner, true)])),
        Refusal::NestedArchive
    );
}

#[test]
fn two_entries_with_one_name_are_refused() {
    let data = zip_of(&[("aa", b"1", false), ("ab", b"2", false)]);
    let mut twin = data.clone();
    for at in 0..twin.len() - 1 {
        if &twin[at..at + 2] == b"ab" {
            twin[at + 1] = b'a';
        }
    }
    assert_eq!(refused(&twin), Refusal::DuplicateName);
}

#[test]
fn a_local_name_that_differs_from_the_central_name_is_refused() {
    let data = zip_of(&[("name1", b"payload", false)]);
    let at = data.windows(5).position(|w| w == b"name1").unwrap(); // the first one is the local header
    assert_eq!(refused(&patched(data, at, b"nameX")), Refusal::NameMismatch);
}

#[test]
fn a_header_that_lies_about_the_size_is_refused() {
    let data = zip_of(&[("a", b"hello world", false)]);
    let at = central(&data, 0);
    // central header: compressed size at +20, uncompressed size at +24; claim 3 bytes for 11
    let lying = patched(data, at + 24, &3_u32.to_le_bytes());
    assert_eq!(refused(&lying), Refusal::SizeLies);
}

#[test]
fn an_entry_that_unpacks_far_beyond_its_packed_size_is_refused() {
    let zeros = vec![0_u8; 2_000_000];
    let data = zip_of(&[("bomb", &zeros, true)]);
    assert_eq!(
        check(&data, &Limits::new(100, 100, 64 << 20), &POLICY).unwrap_err(),
        Refusal::BombRatio
    );
}

#[test]
fn many_small_entries_over_the_total_are_refused() {
    let names: Vec<String> = (0..20).map(|i| format!("part{i}")).collect();
    let body = [7_u8; 100];
    let entries: Vec<(&str, &[u8], bool)> = names
        .iter()
        .map(|n| (n.as_str(), &body[..], false))
        .collect();
    let data = zip_of(&entries);
    assert_eq!(
        check(&data, &Limits::new(100, 100, 500), &POLICY).unwrap_err(),
        Refusal::TooLargeUnpacked
    );
    assert!(check(&data, &Limits::new(100, 100, 5000), &POLICY).is_ok());
}

#[test]
fn an_encrypted_entry_and_another_method_than_stored_or_deflate_are_refused() {
    let data = zip_of(&[("a", b"hello", false)]);
    let at = central(&data, 0);
    // general purpose flags at +8 (bit 0 = encrypted), compression method at +10
    assert_eq!(
        refused(&patched(data.clone(), at + 8, &[1, 0])),
        Refusal::Encrypted
    );
    assert_eq!(refused(&patched(data, at + 10, &[12, 0])), Refusal::Method);
}

#[test]
fn zip64_is_refused_whether_the_end_record_or_a_locator_says_so() {
    let data = zip_of(&[("a", b"hello", false)]);
    let end = end_record(&data);
    assert_eq!(
        refused(&patched(data.clone(), end + 10, &[0xff, 0xff])),
        Refusal::Zip64
    );
    assert_eq!(
        refused(&patched(data.clone(), end + 12, &[0xff; 4])),
        Refusal::Zip64
    );
    assert_eq!(
        refused(&patched(data.clone(), end + 16, &[0xff; 4])),
        Refusal::Zip64
    );
    let mut located = data[..end].to_vec();
    located.extend_from_slice(&[0x50, 0x4b, 0x06, 0x07]);
    located.extend_from_slice(&[0; 16]);
    located.extend_from_slice(&data[end..]);
    assert_eq!(refused(&located), Refusal::Zip64);
}
