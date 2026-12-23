//! The end of a container is read once and unambiguously: a comment may hold text, but not a second end record, and the comment
//! must reach exactly the end of the data (a fake record inside a comment must never be the one the checks read).
//!
//! Pattern: Contract test – the same clean zip with a comment, a fake end record, a second record, trailing bytes.

mod support;

use fs_lib_archive_guard::{Limits, Refusal, check};
use support::{POLICY, end_record, fake_end_record, patched, with_comment, zip_of};

fn limits() -> Limits {
    Limits::new(100, 100, 1 << 20)
}

fn refused(data: &[u8]) -> Refusal {
    check(data, &limits(), &POLICY).unwrap_err()
}

fn clean() -> Vec<u8> {
    zip_of(&[("a", b"hello", false)])
}

#[test]
fn a_plain_archive_comment_is_fine() {
    assert!(
        check(
            &with_comment(&clean(), b"a plain comment"),
            &limits(),
            &POLICY
        )
        .is_ok()
    );
}

#[test]
fn a_second_end_record_signature_in_the_comment_is_refused() {
    let data = clean();
    // a fake end record at the very end of the comment: its own comment length reaches the end, so it LOOKS valid
    assert_eq!(
        refused(&with_comment(&data, &fake_end_record())),
        Refusal::EndRecord
    );
    // the bare signature, and a fake followed by more comment bytes
    assert_eq!(
        refused(&with_comment(&data, b"PK\x05\x06")),
        Refusal::EndRecord
    );
    let mut padded = fake_end_record();
    padded.extend_from_slice(b"more");
    assert_eq!(refused(&with_comment(&data, &padded)), Refusal::EndRecord);
}

#[test]
fn two_end_records_trailing_bytes_and_a_wrong_comment_length_are_refused() {
    let data = clean();
    let end = end_record(&data);
    let mut twice = data.clone();
    twice.extend_from_slice(&data[end..]);
    assert_eq!(refused(&twice), Refusal::EndRecord);
    let mut trailing = data.clone();
    trailing.extend_from_slice(b"junk after the end record");
    assert_eq!(refused(&trailing), Refusal::EndRecord);
    assert_eq!(
        refused(&patched(data, end + 20, &[9, 0])),
        Refusal::EndRecord
    );
}
