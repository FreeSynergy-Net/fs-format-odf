//! Why an archive was refused: every refusal is a WORD (the code a person and a report read).
//!
//! Pattern: Value Object – one object per refusal, the code in one place.

use fs_kernel_interfaces::object::FormatProblem;

/// Why the archive was refused before it was converted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// It is no zip archive at all.
    NotZip,
    /// It is a zip archive, but not an ODF text document.
    NotOdfText,
    /// It lists more entries than the bound.
    TooManyEntries,
    /// It unpacks to more than the bound.
    TooLargeUnpacked,
    /// One entry unpacks far beyond its packed size.
    BombRatio,
    /// An entry name leaves the archive (a `..`, an absolute path, a backslash or a NUL).
    PathOutside,
    /// An entry is itself an archive.
    NestedArchive,
    /// A part of the document declares a document type or an entity.
    XmlDeclaration,
    /// An entry holds another number of bytes than its header declares (a lying header).
    SizeLies,
    /// Two entries carry the same name (two readers may pick different ones).
    DuplicateName,
    /// The name in the local header is not the name in the central directory.
    NameMismatch,
    /// An XML part is not UTF-8 (or holds a NUL byte, as UTF-16 does).
    XmlNotUtf8,
    /// The converter could not read the document.
    Unreadable,
}

impl Refusal {
    /// The word of the refusal.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::NotZip => "odf-not-zip",
            Self::NotOdfText => "odf-not-text",
            Self::TooManyEntries => "odf-too-many-entries",
            Self::TooLargeUnpacked => "odf-too-large-unpacked",
            Self::BombRatio => "odf-bomb-ratio",
            Self::PathOutside => "odf-path-outside",
            Self::NestedArchive => "odf-nested-archive",
            Self::XmlDeclaration => "odf-xml-declaration",
            Self::SizeLies => "odf-size-lies",
            Self::DuplicateName => "odf-duplicate-name",
            Self::NameMismatch => "odf-name-mismatch",
            Self::XmlNotUtf8 => "odf-xml-not-utf8",
            Self::Unreadable => "odf-unreadable",
        }
    }

    /// The problem of the `Format` trait this refusal is.
    #[must_use]
    pub fn problem(self) -> FormatProblem {
        match self {
            Self::NotZip | Self::NotOdfText => FormatProblem::NotThisFormat,
            Self::TooManyEntries | Self::TooLargeUnpacked | Self::BombRatio => {
                FormatProblem::TooLarge
            }
            _ => FormatProblem::Broken(self.code().to_owned()),
        }
    }
}
