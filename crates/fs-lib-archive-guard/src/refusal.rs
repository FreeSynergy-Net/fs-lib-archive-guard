//! Why a container was refused: every refusal is a WORD (the code a person and a report read).
//!
//! Pattern: Value Object – one object per refusal, the words in one place; the family (`odf`, `docx`) comes from the format.

/// Why the container was refused before it was converted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Refusal {
    /// It is no zip container at all.
    NotZip,
    /// It lists more entries than the bound.
    TooManyEntries,
    /// It unpacks to more than the bound.
    TooLargeUnpacked,
    /// One entry unpacks far beyond its packed size.
    BombRatio,
    /// An entry name leaves the container (a `..`, an absolute path, a backslash or a NUL).
    PathOutside,
    /// An entry is itself an archive (by its ending or by its magic bytes).
    NestedArchive,
    /// A part declares a document type or an entity.
    XmlDeclaration,
    /// An entry holds another number of bytes than its header declares (a lying header).
    SizeLies,
    /// Two entries carry the same name (two readers may pick different ones).
    DuplicateName,
    /// The name in the local header is not the name in the central directory.
    NameMismatch,
    /// An XML part is not UTF-8 (or holds a NUL byte, as UTF-16 does).
    XmlNotUtf8,
    /// The container uses zip64: its counts and sizes are not checked here, so it is refused.
    Zip64,
    /// An entry is encrypted.
    Encrypted,
    /// An entry uses a compression method other than stored or deflate.
    Method,
    /// The end of the container is ambiguous: a second end-record signature in the window where one can stand, or a comment length
    /// that does not reach the end of the data (a fake record inside the comment would be read instead of the real one).
    EndRecord,
    /// The part asked for is not in the container.
    NoSuchEntry,
}

impl Refusal {
    /// The word of the refusal, without a family.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::NotZip => "not-zip",
            Self::TooManyEntries => "too-many-entries",
            Self::TooLargeUnpacked => "too-large-unpacked",
            Self::BombRatio => "bomb-ratio",
            Self::PathOutside => "path-outside",
            Self::NestedArchive => "nested-archive",
            Self::XmlDeclaration => "xml-declaration",
            Self::SizeLies => "size-lies",
            Self::DuplicateName => "duplicate-name",
            Self::NameMismatch => "name-mismatch",
            Self::XmlNotUtf8 => "xml-not-utf8",
            Self::Zip64 => "zip64",
            Self::Encrypted => "encrypted",
            Self::Method => "method",
            Self::EndRecord => "end-record",
            Self::NoSuchEntry => "no-such-entry",
        }
    }

    /// The code a report carries: the family of the format and the word (`odf-bomb-ratio`).
    #[must_use]
    pub fn code(self, family: &str) -> String {
        format!("{family}-{}", self.word())
    }

    /// Whether the refusal is a bound that was reached (a caller may map it to "too large") and not a broken container.
    #[must_use]
    pub const fn is_bound(self) -> bool {
        matches!(
            self,
            Self::TooManyEntries | Self::TooLargeUnpacked | Self::BombRatio
        )
    }
}
