//! The bounds an ODF archive must keep before anything is unpacked or handed to the converter.
//!
//! Pattern: Value Object with floors – the DEFAULTS are data a settings profile may replace; the FLOORS (`HARD_*`) are the maxima no
//! profile can raise (stricter yes, weaker never; CLAUDE.md section 7a.10).

use fs_kernel_interfaces::object::ReadLimits;

/// The most entries an archive may list, by default.
pub const DEFAULT_ENTRIES: usize = 2_000;
/// The largest ratio of unpacked to packed bytes of one entry, by default (a zip bomb packs far beyond it).
pub const DEFAULT_RATIO: u64 = 100;
/// The largest total of unpacked bytes, by default.
pub const DEFAULT_UNPACKED: u64 = 256 * 1024 * 1024;
/// The floor: no profile lets an archive list more entries.
pub const HARD_ENTRIES: usize = 20_000;
/// The floor: no profile lets one entry unpack to more than this many times its packed size.
pub const HARD_RATIO: u64 = 1_000;
/// The floor: no profile lets an archive unpack to more than this.
pub const HARD_UNPACKED: u64 = 2 * 1024 * 1024 * 1024;

/// The bounds one reading keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArchiveLimits {
    entries: usize,
    ratio: u64,
    unpacked: u64,
}

impl ArchiveLimits {
    /// The limits asked for, each cut to its floor.
    #[must_use]
    pub fn new(entries: usize, ratio: u64, unpacked: u64) -> Self {
        Self {
            entries: entries.min(HARD_ENTRIES),
            ratio: ratio.min(HARD_RATIO),
            unpacked: unpacked.min(HARD_UNPACKED),
        }
    }

    /// The defaults, tightened by what the caller said about the bytes: nothing unpacks to more than the ratio allows of the
    /// input the caller was willing to read.
    #[must_use]
    pub fn for_reading(limits: ReadLimits) -> Self {
        let by_input = limits.bytes.saturating_mul(DEFAULT_RATIO);
        Self::new(
            DEFAULT_ENTRIES,
            DEFAULT_RATIO,
            DEFAULT_UNPACKED.min(by_input),
        )
    }

    /// The most entries.
    #[must_use]
    pub fn entries(&self) -> usize {
        self.entries
    }

    /// The largest ratio of one entry.
    #[must_use]
    pub fn ratio(&self) -> u64 {
        self.ratio
    }

    /// The largest total of unpacked bytes.
    #[must_use]
    pub fn unpacked(&self) -> u64 {
        self.unpacked
    }
}
