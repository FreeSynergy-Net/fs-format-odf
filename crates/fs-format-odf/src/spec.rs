//! What this package says it can do: the declaration of the format (data the catalog carries unchanged).
//!
//! Pattern: Value Object – built once; the facts (media type, ending, openness, what is lost) are named here and nowhere else.

use fs_kernel_formats::{Ending, FormatSpec, KindKey, MediaType, Openness};
use fs_kernel_interfaces::object::CheckedName as _;

use crate::archive::TEXT_MIMETYPE;

/// The kind a reading fills and a writing starts from.
pub const SHAPE: &str = "document";
/// What an ODF text carries that the text model does not: said on every reading and on the declaration.
pub const LOSES: [&str; 3] = [
    "page and paragraph styles",
    "fields and tracked changes",
    "embedded objects and pictures",
];

/// Whether the package runs sealed (no store, no network, no files of its own). It does NOT: it runs unsealed in the process of whoever
/// calls it, kept in bounds by [`check`](crate::archive::check) and nothing else; the host that runs it says where it runs. Silence is not
/// enough (format cut A2), so it is said here and in the README; the declaration has no field for it yet (card).
pub const SEALED: bool = false;

/// The declaration of the package.
///
/// # Panics
/// Never: the media type, the ending and the kind are valid words.
#[must_use]
pub fn spec() -> FormatSpec {
    let mut spec = FormatSpec::new(MediaType::new(TEXT_MIMETYPE).expect("a media type"));
    spec.endings.push(Ending::new("odt").expect("an ending"));
    spec.reads = true;
    spec.writes = true;
    spec.shapes.push(KindKey::parse(SHAPE).expect("a kind"));
    spec.standard.push_str("ISO/IEC 26300, OpenDocument 1.3");
    spec.open = Openness::Specification;
    spec.open_reason
        .push_str("a free, complete specification of OASIS and ISO");
    spec.loses.extend(LOSES.map(str::to_owned));
    spec
}
