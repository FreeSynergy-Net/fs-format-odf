//! The name an entry carries in its LOCAL header, read from the raw bytes.
//!
//! Pattern: Guard helper – a zip file names every entry twice (central directory and local header); a reader may use either, so a
//! file whose two names differ is refused (a parser differential).

const LOCAL_SIGNATURE: [u8; 4] = [0x50, 0x4b, 0x03, 0x04];
const NAME_LENGTH_AT: usize = 26;
const NAME_AT: usize = 30;

/// The name bytes of the local header that starts at `offset`; `None` when the header is cut off or is none.
#[must_use]
pub fn local_name(data: &[u8], offset: u64) -> Option<&[u8]> {
    let start = usize::try_from(offset).ok()?;
    let head = data.get(start..start.checked_add(NAME_AT)?)?;
    if head[..4] != LOCAL_SIGNATURE {
        return None;
    }
    let length = usize::from(u16::from_le_bytes([
        head[NAME_LENGTH_AT],
        head[NAME_LENGTH_AT + 1],
    ]));
    let from = start + NAME_AT;
    data.get(from..from.checked_add(length)?)
}

const END_SIGNATURE: [u8; 4] = [0x50, 0x4b, 0x05, 0x06];
const TOTAL_ENTRIES_AT: usize = 10;

/// The number of entries the end-of-central-directory record declares; `None` when there is none or it says "see Zip64".
///
/// A reader that keeps one entry per name drops a duplicate silently: when this number is larger than what the reader lists, two
/// entries shared a name.
#[must_use]
pub fn declared_entries(data: &[u8]) -> Option<usize> {
    let at = data.windows(4).rposition(|w| w == END_SIGNATURE)?;
    let raw = data.get(at + TOTAL_ENTRIES_AT..at + TOTAL_ENTRIES_AT + 2)?;
    let total = u16::from_le_bytes([raw[0], raw[1]]);
    (total != u16::MAX).then_some(usize::from(total))
}
