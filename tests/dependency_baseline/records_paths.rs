//! Manifest-root path checks for the dependency baseline record register.
//!
//! The manifests' `used-by` paths are checked against one opened root. The
//! caller supplies the opened root or the error from opening it. This
//! module holds the root wrapper and the narrow helper that applies a fallible
//! injected existence check, so the path rule can be tested without ambient
//! filesystem access.

use std::io;

use camino::Utf8Path;
use cap_std::{ambient_authority, fs_utf8::Dir};

use super::RecordRef;
use crate::report::Diagnostic;

/// A narrow check for whether one `used-by` path exists under an opened root.
///
/// A metadata failure other than "not found" is returned as an error, so a
/// path that cannot be traversed is not misreported as missing.
type PathExists<'a> = &'a dyn Fn(&str) -> io::Result<bool>;

/// Reports the `used-by` paths the injected check says are missing or cannot
/// be inspected.
///
/// The caller handles errors opening the manifest root, so
/// this helper only applies the injected check and never touches the ambient
/// filesystem. A check error keeps its underlying I/O message under a distinct
/// detail rather than claiming the path does not exist.
pub(super) fn used_by_diagnostics(
    record: RecordRef<'_>,
    paths: &[String],
    exists: PathExists<'_>,
) -> Vec<Diagnostic> {
    paths
        .iter()
        .filter_map(|path| match exists(path) {
            Ok(true) => None,
            Ok(false) => {
                Some(record.diagnostic("used-by", format!("path `{path}` does not exist")))
            }
            Err(error) => {
                Some(record.diagnostic("used-by", format!("cannot inspect path `{path}`: {error}")))
            }
        })
        .collect()
}

/// Path lookup for one report. Inline manifests supply their entire
/// inventory, so checking them never depends on the checkout.
pub(crate) enum ManifestRoot {
    /// A directory opened at the real manifest boundary.
    Directory(Dir),
    /// The complete set of paths visible to a fixture.
    Fixture(&'static [&'static str]),
}

impl ManifestRoot {
    /// Opens the directory once and retains the path on failure.
    pub(crate) fn open(path: &Utf8Path) -> Result<Self, String> {
        Dir::open_ambient_dir(path, ambient_authority())
            .map(Self::Directory)
            .map_err(|error| format!("cannot open manifest root `{path}`: {error}"))
    }

    /// Checks one path against the selected inventory.
    pub(super) fn contains(&self, path: &str) -> io::Result<bool> {
        match self {
            Self::Directory(dir) => dir.try_exists(path),
            Self::Fixture(paths) => Ok(paths.contains(&path)),
        }
    }
}
