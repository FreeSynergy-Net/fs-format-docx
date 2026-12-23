//! `fs-format-docx`: the format package for Word documents (DOCX, Office Open XML), READ only.
//!
//! Reads a DOCX into the things to make for a `document` (Markdown text) with a loss report. DOCX is untrusted input (a zip of XML):
//! the container is checked by the shared guard (`fs-lib-archive-guard`), every part must be listed in the content types of the
//! package, a macro part is refused, and every refusal is a word ([`Refusal`]).
//!
//! Pattern: Facade – this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod archive;
mod content_types;
mod docx;
mod refusal;
mod spec;

pub use archive::{Inventory, MAIN_CONTENT_TYPE, POLICY, check};
pub use docx::{DocxText, TEXT_MEDIA_TYPE};
pub use refusal::Refusal;
pub use spec::{DOCX_MIMETYPE, LOSES, SEALED, SHAPE, spec};
