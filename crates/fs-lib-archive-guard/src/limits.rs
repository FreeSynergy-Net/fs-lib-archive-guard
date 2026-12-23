//! The bounds a container must keep before anything is handed to a converter.
//!
//! Pattern: Value Object with floors – the DEFAULTS are data a settings profile may replace; the FLOORS (`HARD_*`) are the maxima no
//! profile can raise (stricter yes, weaker never; CLAUDE.md section 7a.10). A format can only TIGHTEN ([`Limits::tightened`]).

/// The most entries a container may list, by default.
pub const DEFAULT_ENTRIES: usize = 2_000;
/// The largest ratio of unpacked to packed bytes of one entry, by default (a zip bomb packs far beyond it).
pub const DEFAULT_RATIO: u64 = 100;
/// The largest total of unpacked bytes, by default.
pub const DEFAULT_UNPACKED: u64 = 256 * 1024 * 1024;
/// The floor: no profile lets a container list more entries.
pub const HARD_ENTRIES: usize = 20_000;
/// The floor: no profile lets one entry unpack to more than this many times its packed size.
pub const HARD_RATIO: u64 = 1_000;
/// The floor: no profile lets a container unpack to more than this.
pub const HARD_UNPACKED: u64 = 2 * 1024 * 1024 * 1024;

/// The bounds one reading keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    entries: usize,
    ratio: u64,
    unpacked: u64,
}

impl Limits {
    /// The limits asked for, each cut to its floor.
    #[must_use]
    pub fn new(entries: usize, ratio: u64, unpacked: u64) -> Self {
        Self {
            entries: entries.min(HARD_ENTRIES),
            ratio: ratio.min(HARD_RATIO),
            unpacked: unpacked.min(HARD_UNPACKED),
        }
    }

    /// The defaults, tightened by the bytes the caller was willing to read: nothing unpacks to more than the ratio allows of them.
    #[must_use]
    pub fn for_input(max_input_bytes: u64) -> Self {
        let by_input = max_input_bytes.saturating_mul(DEFAULT_RATIO);
        Self::new(
            DEFAULT_ENTRIES,
            DEFAULT_RATIO,
            DEFAULT_UNPACKED.min(by_input),
        )
    }

    /// These limits with every bound at most that of `other`: a format may only make a limit stricter, never looser.
    #[must_use]
    pub fn tightened(self, other: Self) -> Self {
        Self {
            entries: self.entries.min(other.entries),
            ratio: self.ratio.min(other.ratio),
            unpacked: self.unpacked.min(other.unpacked),
        }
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
