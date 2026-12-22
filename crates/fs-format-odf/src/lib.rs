//! `fs-format-odf`: the format package for `OpenDocument` text (ODF 1.3, `.odt`).
//!
//! Reads an ODT into the things to make for a `document` (Markdown text) with a loss report, writes a `document` as an ODT.
//! ODF is untrusted input (a zip of XML): the archive is checked against its bounds before the converter sees a byte
//! ([`archive::check`]), and every refusal is a word ([`Refusal`]).
//!
//! Pattern: Facade – this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

pub mod archive;
mod header;
mod limits;
mod odf;
mod refusal;
mod spec;

pub use limits::{
    ArchiveLimits, DEFAULT_ENTRIES, DEFAULT_RATIO, DEFAULT_UNPACKED, HARD_ENTRIES, HARD_RATIO,
    HARD_UNPACKED,
};
pub use odf::{OdfText, TEXT_MEDIA_TYPE};
pub use refusal::Refusal;
pub use spec::{LOSES, SEALED, SHAPE, spec};
