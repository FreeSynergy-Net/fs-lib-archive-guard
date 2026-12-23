# fs-lib-archive-guard

The guard of a zip container for the format packages of FreeSynergy (ODF, DOCX, later XLSX, PPTX, EPUB). A format package calls `check` before it hands a byte to its converter; the guard answers with what the container holds or with a refusal word.

**State: first slice (local).** `read_entry` is safe only AFTER `check` has passed (it reads one named part of a container the guard has already proven); alone it counts only the part it reads. It reads the central directory and then every entry once: entry count, names that leave the container, nested archives (by ending and by magic bytes), duplicate names, local name against central name, encrypted entries, methods other than stored or deflate, zip64 (refused), ratio per entry, and the REAL size of each entry and of the total, counted while inflating and stopped at the bound. XML parts must be UTF-8 and carry no document type or entity.

The guard fails closed on an ambiguous end: a stored entry that holds the four bytes of an end-record signature (`PK\x05\x06`) in the last 64 KiB of the container is refused (`EndRecord`), even when the container is otherwise sound.

The rules each format adds (which part must be there and what it says) stay in the format package; the guard takes them as data (`Policy`). A format can only make a limit stricter than the defaults, never looser than the floors.

Written with the help of an AI assistant (Claude).

Dual licensed `MIT OR Apache-2.0`.
