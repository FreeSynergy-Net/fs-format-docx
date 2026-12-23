# fs-format-docx checklist

What is left to complete this repo (English; public, no internal notes).

- [ ] first landing: the branch `unreviewed/first-landing` is reviewed and landed
- [ ] 23.12. Cargo.lock and the pin: the library `fs-lib-archive-guard` 0.0.1 is not in the registry index yet (the first head was built with a local `--config patch.freesynergy...`); when it is indexed, refresh the lock and the pin and rerun the gates before any push.
- [ ] 23.12. Old binary `.doc` (read only): ferrodoc has no `.doc`; a separate package or a later decision.
- [ ] 23.12. External relationship targets are reported in the loss report (done); whether ferrodoc ever fetches one: check its source, and refuse a package that points at a local file target.
- [ ] 23.12. Headers, footers, footnotes and comments are left out and named in the loss report; a later slice may carry footnotes as text.
- [ ] 23.12. The declaration has no field for "runs unsealed here" (section 5a A2): the README says it; add the value when the declaration gets one.
- [ ] 23.12. Platforms (CLAUDE.md section 4): no OS call in the core crate; keep wasm32-unknown-unknown and wasm32-wasip2 in sight.
