//! Why an archive was refused: every refusal is a WORD (the code a person and a report read).
//!
//! Pattern: Value Object – the words of the container are the guard's (`fs-lib-archive-guard`), with the family `odf` in front;
//! the two that only ODF can say are here.

use fs_kernel_interfaces::object::FormatProblem;
use fs_lib_archive_guard::Refusal as Guard;

/// Why the archive was refused before it was converted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The container broke a bound or a rule of the guard.
    Guard(Guard),
    /// It is a zip archive, but not an ODF text document.
    NotOdfText,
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
            Self::Guard(why) => why.code("odf"),
            Self::NotOdfText => "odf-not-text".to_owned(),
            Self::Unreadable => "odf-unreadable".to_owned(),
        }
    }

    /// The problem of the `Format` trait this refusal is.
    #[must_use]
    pub fn problem(self) -> FormatProblem {
        match self {
            Self::Guard(Guard::NotZip) | Self::NotOdfText => FormatProblem::NotThisFormat,
            Self::Guard(why) if why.is_bound() => FormatProblem::TooLarge,
            other => FormatProblem::Broken(other.code()),
        }
    }
}
