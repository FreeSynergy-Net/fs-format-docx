//! What this package says it can do: the declaration of the format (data the catalog carries unchanged).
//!
//! Pattern: Value Object – built once; the facts (media type, ending, openness, what is lost) are named here and nowhere else.

use fs_kernel_formats::{Ending, FormatSpec, KindKey, Openness};
use fs_kernel_interfaces::object::CheckedName as _;
use fs_kernel_types::MediaType;

/// The media type of a Word document.
pub const DOCX_MIMETYPE: &str =
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
/// The kind a reading fills.
pub const SHAPE: &str = "document";
/// What a DOCX carries that the text model does not: said on every reading and on the declaration.
pub const LOSES: [&str; 4] = [
    "page and paragraph styles",
    "fields, comments and tracked changes",
    "headers, footers and footnotes",
    "embedded objects and pictures",
];

/// Whether the package runs sealed (no store, no network, no files of its own). It does NOT: it runs unsealed in the process of whoever
/// calls it, kept in bounds by the guard and nothing else; the host that runs it says where it runs. The declaration has no field for
/// it yet (card), so it is said here and in the README.
pub const SEALED: bool = false;

/// The declaration of the package: it READS a `document`, it never writes one.
///
/// # Panics
/// Never: the media type, the ending and the kind are valid words.
#[must_use]
pub fn spec() -> FormatSpec {
    let mut spec = FormatSpec::new(MediaType::new(DOCX_MIMETYPE).expect("a media type"));
    spec.endings.push(Ending::new("docx").expect("an ending"));
    spec.reads = true;
    spec.writes = false;
    spec.shapes.push(KindKey::parse(SHAPE).expect("a kind"));
    spec.standard
        .push_str("ISO/IEC 29500, Office Open XML (ECMA-376)");
    spec.open = Openness::Specification;
    spec.open_reason
        .push_str("a free, complete specification of Ecma and ISO");
    spec.loses.extend(LOSES.map(str::to_owned));
    spec
}
