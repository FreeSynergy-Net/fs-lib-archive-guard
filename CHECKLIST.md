# fs-lib-archive-guard checklist

What is left to complete this repo (English; public, no internal notes).

- [ ] first landing: the branch `unreviewed/first-landing` is reviewed and landed
- [ ] 23.12. `fs-format-odf` takes this library in ONE head and deletes its own `archive.rs`, `limits.rs`, `header.rs` and the generic words of `refusal.rs` (the odf rows stay the same; its codes keep their names through `Refusal::code("odf")`).
- [ ] 23.12. `fs-format-docx` (read only) is built on this library from its first commit; its content-types rules (a part type that is not listed is refused) stay in the DOCX package.
- [ ] 23.12. The `Policy` marker list is by name prefix only; check whether XLSX/PPTX/EPUB need more (a required first entry such as the ODF `mimetype`: today the format asks `read_entry` after `check`).
- [ ] 23.12. Fuzz-like rows with generated containers (as `fs-format-markdown-tasks` has), and a check that a stored entry with a data descriptor passes.
- [ ] 23.12. Platforms (CLAUDE.md section 4): no OS call in the core crate; keep wasm32-unknown-unknown and wasm32-wasip2 in sight.
