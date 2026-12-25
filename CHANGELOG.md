# Changelog

Version = tag.

## 0.0.1

- Changed (AI-written, Claude Sonnet 5.5; kernel wave): builds on `fs-kernel-interfaces` 0.10.0 and `fs-kernel-formats` 0.9.0; `MediaType` now comes from `fs-kernel-types` (new direct dependency). No change of behaviour.
- Working version, only lightly tested, may change. Written with AI help (Claude Sonnet 5.5).
- First slice (AI-written, Claude Sonnet 5.5, C15; card WR-8; Added): the DOCX format package, read only, behind the one `Format` trait (shape `document`, text as Markdown, loss report). The container is checked by the shared guard `fs-lib-archive-guard`; DOCX adds: `[Content_Types].xml` must exist and name `/word/document.xml` a Word document without macros, every part must be listed (override or default extension), a `vbaProject` part is refused (`Macros`). Refusal words `docx-<word>`. Tests: `tests/archive.rs`, `tests/format.rs` (the `run_format` kit).
