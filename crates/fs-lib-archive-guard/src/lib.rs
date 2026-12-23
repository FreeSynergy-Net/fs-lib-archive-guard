//! The guard of a zip container (ODF, DOCX, later XLSX, PPTX, EPUB): the converter of a format package is handed only bytes that
//! kept every bound.
//!
//! Pattern: Guard (one function, one policy value) – [`check`] reads the central directory and every entry ONCE, counting the real
//! sizes while inflating, and answers with what the archive holds or with the [`Refusal`] that names the first bound it breaks.
//! What a format needs on top (the first entry says the right type, a part is there) stays in the format package.

mod guard;
mod header;
mod limits;
mod policy;
mod refusal;
mod rules;

pub use guard::{check, entry_names, read_entry};
pub use limits::{
    DEFAULT_ENTRIES, DEFAULT_RATIO, DEFAULT_UNPACKED, HARD_ENTRIES, HARD_RATIO, HARD_UNPACKED,
    Limits,
};
pub use policy::{Found, Policy};
pub use refusal::Refusal;
