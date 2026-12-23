//! Why a container was refused: every refusal is a WORD (the code a person and a report read).
//!
//! Pattern: Value Object – the words of the container are the guard's (`fs-lib-archive-guard`), with the family `docx` in front;
//! the ones only DOCX can say are here.

use fs_kernel_interfaces::object::FormatProblem;
use fs_lib_archive_guard::Refusal as Guard;

/// Why the container was refused before it was converted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The container broke a bound or a rule of the guard.
    Guard(Guard),
    /// It is a zip container, but not a Word document (no content types, or the main part is not a Word document).
    NotDocx,
    /// A part of the container is not listed in the content types of the package.
    UnlistedPart,
    /// The container holds a macro (a VBA project): never read.
    Macros,
    /// The package imports another document (an `altChunk`): never read.
    EmbeddedContent,
    /// The converter could not read the document.
    Unreadable,
}

impl From<Guard> for Refusal {
    fn from(why: Guard) -> Self {
        Self::Guard(why)
    }
}

impl Refusal {
    /// The word of the refusal.
    #[must_use]
    pub fn code(self) -> String {
        match self {
            Self::Guard(why) => why.code("docx"),
            Self::NotDocx => "docx-not-docx".to_owned(),
            Self::UnlistedPart => "docx-unlisted-part".to_owned(),
            Self::Macros => "docx-macros".to_owned(),
            Self::EmbeddedContent => "docx-embedded-content".to_owned(),
            Self::Unreadable => "docx-unreadable".to_owned(),
        }
    }

    /// The problem of the `Format` trait this refusal is.
    #[must_use]
    pub fn problem(self) -> FormatProblem {
        match self {
            Self::Guard(Guard::NotZip) | Self::NotDocx => FormatProblem::NotThisFormat,
            Self::Guard(why) if why.is_bound() => FormatProblem::TooLarge,
            other => FormatProblem::Broken(other.code()),
        }
    }
}
