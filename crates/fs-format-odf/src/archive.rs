//! The check of an ODF archive BEFORE the converter sees it: the zip container is checked by the shared guard, then the one thing
//! only ODF says – the part `mimetype` names an ODF text document.
//!
//! Pattern: Adapter over the shared guard (`fs-lib-archive-guard`): this file holds the ODF facts as data ([`POLICY`]) and the type
//! rule; every bound and every container rule is the guard's.

use fs_lib_archive_guard::{Limits, Policy, check as guard, read_entry};

use crate::refusal::Refusal;

/// The media type the part `mimetype` must name.
pub const TEXT_MIMETYPE: &str = "application/vnd.oasis.opendocument.text";

/// What ODF says about its container: XML parts, archives that must not stand inside, and the parts the text model cannot carry.
pub const POLICY: Policy = Policy {
    xml_endings: &[".xml", ".rdf"],
    archive_endings: &[
        ".zip", ".odt", ".ods", ".odp", ".odg", ".docx", ".xlsx", ".pptx", ".jar", ".7z", ".rar",
        ".gz",
    ],
    markers: &[("Pictures/", "pictures"), ("Object ", "objects")],
};

/// What the archive holds that the text model cannot carry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Inventory {
    /// Pictures stand in the archive.
    pub pictures: bool,
    /// Embedded objects (charts, formulas) stand in the archive.
    pub objects: bool,
}

/// The archive `data` against `limits`.
///
/// # Errors
/// The [`Refusal`] that names the first bound or rule the archive breaks, or `NotOdfText` when the part `mimetype` is missing or
/// names another type.
pub fn check(data: &[u8], limits: &Limits) -> Result<Inventory, Refusal> {
    let found = guard(data, limits, &POLICY)?;
    let mimetype = read_entry(data, "mimetype", 129).map_err(|_| Refusal::NotOdfText)?;
    if mimetype != TEXT_MIMETYPE.as_bytes() {
        return Err(Refusal::NotOdfText);
    }
    Ok(Inventory {
        pictures: found.has("pictures"),
        objects: found.has("objects"),
    })
}
