//! The check of a DOCX container BEFORE the converter sees it: the zip is checked by the shared guard, then what only DOCX says –
//! the content types name the main part a Word document, every part is listed, and no macro stands in the package.
//!
//! Pattern: Adapter over the shared guard (`fs-lib-archive-guard`): the DOCX facts are data ([`POLICY`]) and the type rules are
//! here; every bound and every container rule is the guard's.

use fs_lib_archive_guard::{Limits, Policy, check as guard, entry_names, read_entry};

use crate::content_types::ContentTypes;
use crate::refusal::Refusal;

/// The type the main part `/word/document.xml` must have: a Word document without macros (a macro-enabled one has another type).
pub const MAIN_CONTENT_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml";
const CONTENT_TYPES: &str = "[Content_Types].xml";
/// The most bytes the content types may hold.
const CONTENT_TYPES_MAX: u64 = 1024 * 1024;

/// What DOCX says about its container: XML parts, archives that must not stand inside, and the parts the text model cannot carry.
pub const POLICY: Policy = Policy {
    xml_endings: &[".xml", ".rels"],
    archive_endings: &[
        ".zip", ".odt", ".ods", ".odp", ".odg", ".docx", ".xlsx", ".pptx", ".jar", ".7z", ".rar",
        ".gz",
    ],
    markers: &[("word/media/", "pictures"), ("word/embeddings/", "objects")],
};

/// What the container holds that the text model cannot carry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Inventory {
    /// Pictures stand in the package.
    pub pictures: bool,
    /// Embedded objects stand in the package.
    pub objects: bool,
}

/// The container `data` against `limits`.
///
/// # Errors
/// The [`Refusal`] that names the first bound or rule the container breaks.
pub fn check(data: &[u8], limits: &Limits) -> Result<Inventory, Refusal> {
    let found = guard(data, limits, &POLICY)?;
    let text = read_entry(data, CONTENT_TYPES, CONTENT_TYPES_MAX).map_err(|_| Refusal::NotDocx)?;
    let types = std::str::from_utf8(&text)
        .ok()
        .and_then(ContentTypes::parse)
        .ok_or(Refusal::NotDocx)?;
    if types.type_of("word/document.xml") != Some(MAIN_CONTENT_TYPE) {
        return Err(Refusal::NotDocx);
    }
    for name in entry_names(data)? {
        if name.to_ascii_lowercase().contains("vbaproject") {
            return Err(Refusal::Macros);
        }
        if name == CONTENT_TYPES || name.ends_with('/') {
            continue;
        }
        if types.type_of(&name).is_none() {
            return Err(Refusal::UnlistedPart);
        }
    }
    Ok(Inventory {
        pictures: found.has("pictures"),
        objects: found.has("objects"),
    })
}
