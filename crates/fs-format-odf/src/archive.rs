//! The check of an ODF archive BEFORE the converter sees it: only the central directory is read, then the few small parts that
//! must hold no document type. Nothing is unpacked beyond a bound.
//!
//! Pattern: Guard – the archive passes `check` or it is refused with a word ([`Refusal`]); the converter is handed bytes that
//! kept every bound.

use std::collections::HashSet;
use std::io::{Cursor, Read};

use zip::ZipArchive;

use crate::header::{declared_entries, local_name};
use crate::limits::ArchiveLimits;
use crate::refusal::Refusal;

/// The media type the first part `mimetype` must name.
pub const TEXT_MIMETYPE: &str = "application/vnd.oasis.opendocument.text";
/// Entries whose name ends so are XML: they must be UTF-8 and hold no document type declaration or entity.
const XML_ENDINGS: [&str; 2] = [".xml", ".rdf"];
/// Endings of entries that are archives themselves (never opened, never accepted inside an ODF file).
const ARCHIVE_ENDINGS: [&str; 12] = [
    ".zip", ".odt", ".ods", ".odp", ".odg", ".docx", ".xlsx", ".pptx", ".jar", ".7z", ".rar", ".gz",
];
/// What stands in an XML part that this package never reads: a document type or an entity (the way into entity expansion).
const FORBIDDEN_XML: [&[u8]; 2] = [b"<!doctype", b"<!entity"];

/// What the archive holds that the text model cannot carry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Inventory {
    /// Pictures stand in the archive.
    pub pictures: bool,
    /// Embedded objects (charts, formulas) stand in the archive.
    pub objects: bool,
}

fn name_outside(name: &str) -> bool {
    name.starts_with('/')
        || name.contains('\\')
        || name.contains('\0')
        || name.split('/').any(|part| part == "..")
}

fn is_archive(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    ARCHIVE_ENDINGS.iter().any(|end| lower.ends_with(end))
}

fn contains_ci(hay: &[u8], needle: &[u8]) -> bool {
    let lower: Vec<u8> = hay.iter().map(u8::to_ascii_lowercase).collect();
    lower.windows(needle.len()).any(|w| w == needle)
}

fn is_xml(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    XML_ENDINGS.iter().any(|end| lower.ends_with(end))
}

/// An XML part must be UTF-8 without a NUL byte (UTF-16 spells a declaration with zero bytes between the letters) and must hold no
/// document type or entity.
fn clean_xml(bytes: &[u8]) -> Result<(), Refusal> {
    if bytes.contains(&0) {
        return Err(Refusal::XmlNotUtf8);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| Refusal::XmlNotUtf8)?;
    if FORBIDDEN_XML
        .iter()
        .any(|f| contains_ci(text.as_bytes(), f))
    {
        return Err(Refusal::XmlDeclaration);
    }
    Ok(())
}

/// Reads the entry once, up to what its header declared plus one byte, and returns what it really holds. A lying header (the real
/// size is not the declared one) or a running total past `room` is refused: the converter only meets proven sizes.
fn proven(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    index: usize,
    keep: bool,
    room: u64,
) -> Result<(u64, Vec<u8>), Refusal> {
    let entry = zip.by_index(index).map_err(|_| Refusal::NotZip)?;
    let declared = entry.size();
    let cap = declared.min(room).saturating_add(1);
    let mut bytes = Vec::new();
    let real = if keep {
        let read = entry
            .take(cap)
            .read_to_end(&mut bytes)
            .map_err(|_| Refusal::SizeLies)?;
        u64::try_from(read).unwrap_or(u64::MAX)
    } else {
        std::io::copy(&mut entry.take(cap), &mut std::io::sink()).map_err(|_| Refusal::SizeLies)?
    };
    if real > room {
        return Err(Refusal::TooLargeUnpacked);
    }
    if real != declared {
        return Err(Refusal::SizeLies);
    }
    Ok((real, bytes))
}

/// The archive `data` against `limits`.
///
/// Two passes: the central directory (names, ratio, declared total), then every entry is read once and must hold exactly the
/// bytes its header declares (so the converter never meets a size that was only claimed); the XML parts are checked on the way.
///
/// # Errors
/// The [`Refusal`] that names the first bound or rule the archive breaks.
pub fn check(data: &[u8], limits: &ArchiveLimits) -> Result<Inventory, Refusal> {
    let mut zip = ZipArchive::new(Cursor::new(data)).map_err(|_| Refusal::NotZip)?;
    if zip.len() > limits.entries() {
        return Err(Refusal::TooManyEntries);
    }
    // the reader keeps one entry per name: fewer listed than declared means two entries shared a name
    if declared_entries(data).is_some_and(|declared| declared != zip.len()) {
        return Err(Refusal::DuplicateName);
    }
    let (mut declared_total, mut found) = (0_u64, Inventory::default());
    let mut names = HashSet::new();
    let mut xml = Vec::new();
    for index in 0..zip.len() {
        let entry = zip.by_index_raw(index).map_err(|_| Refusal::NotZip)?;
        let name = entry.name().to_owned();
        if name_outside(&name) {
            return Err(Refusal::PathOutside);
        }
        if is_archive(&name) {
            return Err(Refusal::NestedArchive);
        }
        if !names.insert(name.clone()) {
            return Err(Refusal::DuplicateName);
        }
        if local_name(data, entry.header_start()) != Some(name.as_bytes()) {
            return Err(Refusal::NameMismatch);
        }
        let (size, packed) = (entry.size(), entry.compressed_size());
        let ratio_broken = size
            .checked_div(packed)
            .map_or(size > 0, |ratio| ratio > limits.ratio());
        if ratio_broken {
            return Err(Refusal::BombRatio);
        }
        declared_total = declared_total.saturating_add(size);
        if declared_total > limits.unpacked() {
            return Err(Refusal::TooLargeUnpacked);
        }
        found.pictures |= name.starts_with("Pictures/");
        found.objects |= name.starts_with("Object ");
        if is_xml(&name) {
            xml.push(index);
        }
    }
    let mut real_total = 0_u64;
    for index in 0..zip.len() {
        let keep = xml.contains(&index);
        let room = limits.unpacked() - real_total;
        let (real, bytes) = proven(&mut zip, index, keep, room)?;
        real_total += real;
        if xml.contains(&index) {
            clean_xml(&bytes)?;
        }
    }
    let mimetype = zip
        .by_name("mimetype")
        .map_err(|_| Refusal::NotOdfText)
        .and_then(|e| {
            let mut bytes = Vec::new();
            e.take(129)
                .read_to_end(&mut bytes)
                .map_err(|_| Refusal::NotOdfText)?;
            Ok(bytes)
        })?;
    if mimetype != TEXT_MIMETYPE.as_bytes() {
        return Err(Refusal::NotOdfText);
    }
    Ok(found)
}
