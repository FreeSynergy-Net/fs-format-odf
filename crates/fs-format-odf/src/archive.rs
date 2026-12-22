//! The check of an ODF archive BEFORE the converter sees it: only the central directory is read, then the few small parts that
//! must hold no document type. Nothing is unpacked beyond a bound.
//!
//! Pattern: Guard – the archive passes `check` or it is refused with a word ([`Refusal`]); the converter is handed bytes that
//! kept every bound.

use std::io::{Cursor, Read};

use zip::ZipArchive;

use crate::limits::ArchiveLimits;
use crate::refusal::Refusal;

/// The media type the first part `mimetype` must name.
pub const TEXT_MIMETYPE: &str = "application/vnd.oasis.opendocument.text";
/// The parts that are XML and must hold no document type declaration or entity.
const XML_PARTS: [&str; 4] = ["content.xml", "styles.xml", "meta.xml", "settings.xml"];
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

/// Reads at most `bound` bytes of the entry `name`; `None` when there is no such entry.
fn part(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    name: &str,
    bound: u64,
) -> Result<Option<Vec<u8>>, Refusal> {
    let Ok(entry) = zip.by_name(name) else {
        return Ok(None);
    };
    let mut bytes = Vec::new();
    entry
        .take(bound.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|_| Refusal::NotZip)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > bound {
        return Err(Refusal::TooLargeUnpacked);
    }
    Ok(Some(bytes))
}

/// The archive `data` against `limits`.
///
/// # Errors
/// The [`Refusal`] that names the first bound or rule the archive breaks.
pub fn check(data: &[u8], limits: &ArchiveLimits) -> Result<Inventory, Refusal> {
    let mut zip = ZipArchive::new(Cursor::new(data)).map_err(|_| Refusal::NotZip)?;
    if zip.len() > limits.entries() {
        return Err(Refusal::TooManyEntries);
    }
    let (mut total, mut found) = (0_u64, Inventory::default());
    for index in 0..zip.len() {
        let entry = zip.by_index_raw(index).map_err(|_| Refusal::NotZip)?;
        let name = entry.name().to_owned();
        if name_outside(&name) {
            return Err(Refusal::PathOutside);
        }
        if is_archive(&name) {
            return Err(Refusal::NestedArchive);
        }
        let (size, packed) = (entry.size(), entry.compressed_size());
        let ratio_broken = size
            .checked_div(packed)
            .map_or(size > 0, |ratio| ratio > limits.ratio());
        if ratio_broken {
            return Err(Refusal::BombRatio);
        }
        total = total.saturating_add(size);
        if total > limits.unpacked() {
            return Err(Refusal::TooLargeUnpacked);
        }
        found.pictures |= name.starts_with("Pictures/");
        found.objects |= name.starts_with("Object ");
    }
    let mimetype = part(&mut zip, "mimetype", 128)?.ok_or(Refusal::NotOdfText)?;
    if mimetype != TEXT_MIMETYPE.as_bytes() {
        return Err(Refusal::NotOdfText);
    }
    for name in XML_PARTS {
        if let Some(bytes) = part(&mut zip, name, limits.unpacked())?
            && FORBIDDEN_XML.iter().any(|f| contains_ci(&bytes, f))
        {
            return Err(Refusal::XmlDeclaration);
        }
    }
    Ok(found)
}
