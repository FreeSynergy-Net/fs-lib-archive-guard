//! What a format says about its container: which parts are XML, which endings are archives, which parts it wants to know about.
//!
//! Pattern: Value Object – DATA, one constant per format; the guard has no code of any format in it.

/// The rules one format gives the guard.
#[derive(Clone, Copy, Debug)]
pub struct Policy {
    /// Entries whose name ends so are XML: UTF-8, no NUL, no document type or entity.
    pub xml_endings: &'static [&'static str],
    /// Entries whose name ends so are archives themselves: refused (a nested archive is also found by its magic bytes).
    pub archive_endings: &'static [&'static str],
    /// Parts the format wants reported: (name prefix, name of the marker).
    pub markers: &'static [(&'static str, &'static str)],
}

/// What the container holds, as the policy asked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// The names of the markers whose prefix at least one entry carries, in the order of the policy.
    pub markers: Vec<&'static str>,
}

impl Found {
    /// Whether the marker `name` was found.
    #[must_use]
    pub fn has(&self, name: &str) -> bool {
        self.markers.contains(&name)
    }
}
