# Changelog

Version = tag.

## 0.0.1

- Working version, only lightly tested, may change. Written with AI help (Claude Sonnet 5.5).
- First slice (AI-written, Claude Sonnet 5.5, C15; card WR-9; Added): `check(data, &Limits, &Policy)`, `read_entry(data, name, max)` and `entry_names(data)` (a format that must say every part is listed, as DOCX does with its content types, needs the names). Moved out of `fs-format-odf` (`archive.rs`, `limits.rs`, `header.rs`, `refusal.rs`) so that a second format does not copy it; the words stay the same, with the family in front (`Refusal::code("odf")` = `odf-bomb-ratio`). Added by the decision of Advisor1 and Advisor3 (cut `CUT-archive-guard-2026-12-23`): zip64 is refused (`Zip64`), encrypted entries and methods other than stored/deflate are refused, a nested archive is also found by the magic bytes `PK\x03\x04` at the start of an entry, the real sizes are counted while inflating and the read stops at the bound. The end record is read once and unambiguously: exactly ONE end-record signature may stand in the window where one can, and its comment length must reach exactly the end of the data (`EndRecord`; a fake record inside the archive comment can no longer make the zip64 and duplicate checks read other values than the zip reader uses); a name with a `:` is refused (drive or stream). The crate is `fs-lib-archive-guard` (the repo name; the folder too). Tests: `tests/guard.rs`, `tests/ends.rs`, `tests/parts.rs` (one row per refusal word).
