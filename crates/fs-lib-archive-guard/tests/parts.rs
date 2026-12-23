//! The rest of the guard's promises: the XML parts, the part read by name, the limits and the words of the refusals.
//!
//! Pattern: Contract test – small tables on one thing each.

mod support;

use fs_lib_archive_guard::{Limits, Refusal, check, entry_names, read_entry};
use support::{POLICY, zip_of};

fn limits() -> Limits {
    Limits::new(100, 100, 1 << 20)
}

fn refused(data: &[u8]) -> Refusal {
    check(data, &limits(), &POLICY).unwrap_err()
}

fn clean() -> Vec<u8> {
    zip_of(&[("mimetype", b"application/x", false)])
}

#[test]
fn an_xml_part_with_a_document_type_an_entity_a_nul_or_other_bytes_than_utf8_is_refused() {
    for (body, want) in [
        (
            &b"<!DOCTYPE x [<!ENTITY a \"b\">]><x/>"[..],
            Refusal::XmlDeclaration,
        ),
        (&b"<x><!entity a></x>"[..], Refusal::XmlDeclaration),
        (&b"<\0x\0/\0>\0"[..], Refusal::XmlNotUtf8),
        (&[0xff, 0xfe, b'<'][..], Refusal::XmlNotUtf8),
    ] {
        assert_eq!(
            refused(&zip_of(&[("w/doc.xml", body, true)])),
            want,
            "{body:?}"
        );
    }
    assert!(check(&zip_of(&[("w/doc.XML", b"<x/>", true)]), &limits(), &POLICY).is_ok());
}

#[test]
fn names_with_a_colon_are_refused() {
    for name in ["C:x", "c:/windows/x", "a:b", "dir/file:stream"] {
        assert_eq!(
            refused(&zip_of(&[(name, b"x", false)])),
            Refusal::PathOutside,
            "{name}"
        );
    }
}

#[test]
fn a_named_part_is_read_up_to_its_bound() {
    let data = clean();
    assert_eq!(
        read_entry(&data, "mimetype", 100).unwrap(),
        b"application/x"
    );
    assert_eq!(
        read_entry(&data, "nothing", 100).unwrap_err(),
        Refusal::NoSuchEntry
    );
    assert_eq!(
        read_entry(&data, "mimetype", 5).unwrap_err(),
        Refusal::TooLargeUnpacked
    );
}

#[test]
fn limits_are_cut_to_their_floors_and_a_format_can_only_tighten_them() {
    let huge = Limits::new(usize::MAX, u64::MAX, u64::MAX);
    assert_eq!(huge.entries(), fs_lib_archive_guard::HARD_ENTRIES);
    assert_eq!(huge.ratio(), fs_lib_archive_guard::HARD_RATIO);
    assert_eq!(huge.unpacked(), fs_lib_archive_guard::HARD_UNPACKED);
    let strict = Limits::new(10, 5, 100);
    assert_eq!(huge.tightened(strict), strict);
    assert_eq!(
        strict.tightened(huge),
        strict,
        "a looser limit changes nothing"
    );
    assert_eq!(
        Limits::for_input(1000).unpacked(),
        1000 * fs_lib_archive_guard::DEFAULT_RATIO
    );
}

#[test]
fn every_word_has_a_code_with_the_family_in_front() {
    assert_eq!(Refusal::BombRatio.code("odf"), "odf-bomb-ratio");
    assert_eq!(Refusal::Zip64.code("docx"), "docx-zip64");
    assert!(Refusal::TooManyEntries.is_bound() && !Refusal::NotZip.is_bound());
}

#[test]
fn the_names_of_all_entries_come_in_the_order_of_the_central_directory() {
    let data = zip_of(&[("b", b"1", false), ("a/c", b"2", true)]);
    assert_eq!(entry_names(&data).unwrap(), ["b", "a/c"]);
    assert_eq!(entry_names(b"no zip").unwrap_err(), Refusal::NotZip);
}
