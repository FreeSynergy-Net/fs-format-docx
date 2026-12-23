# fs-format-docx checklist

What is left to complete this repo (English; public, no internal notes).

- [x] first landing: the branch `unreviewed/first-landing` is reviewed and landed (main 51727707, 23.12.)
- [x] 23.12. Cargo.lock and the pin: `fs-lib-archive-guard` 0.0.1 is indexed; the lock comes from the registry, no patch.
- [ ] 23.12. Old binary `.doc` (read only): ferrodoc has no `.doc`; a separate package or a later decision.
- [ ] 23.12. External relationship targets are reported in the loss report (done); whether ferrodoc ever fetches one: check its source, and refuse a package that points at a local file target.
- [ ] 23.12. Headers, footers, footnotes and comments are left out and named in the loss report; a later slice may carry footnotes as text.
- [ ] 23.12. The declaration has no field for "runs unsealed here" (section 5a A2): the README says it; add the value when the declaration gets one.
- [ ] 23.12. Platforms (CLAUDE.md section 4): no OS call in the core crate; keep wasm32-unknown-unknown and wasm32-wasip2 in sight.
- [ ] 23.12. Cards K3 (Advisor3 + Advisor4): the External relationship check and the altChunk/activeX matches see only double-quoted attributes; parse the `.rels` and content XML instead of matching text, with a test for single quotes.
