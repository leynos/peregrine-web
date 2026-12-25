//! Manifest-root path checks for the dependency baseline record register.
//!
//! The manifests' `used-by` paths are checked against one opened root. The
//! ambient open and its error diagnostic live in `record_diagnostics`; this
//! module holds the root wrapper and the narrow helper that applies an
//! injected existence check, so the path rule can be tested without ambient
//! filesystem access.

use std::io;

use camino::Utf8Path;
use cap_std::{ambient_authority, fs_utf8::Dir};

use super::RecordRef;
use crate::report::Diagnostic;

/// A narrow check for whether one `used-by` path exists under an opened root.
type PathExists<'a> = &'a dyn Fn(&str) -> bool;

/// Reports the `used-by` paths that the root check says do not exist.
///
/// The ambient open and its error diagnostic live in `record_diagnostics`, so
/// this helper only applies the injected check and never touches the ambient
/// filesystem.
pub(super) fn used_by_diagnostics(
    record: RecordRef<'_>,
    paths: &[String],
    exists: PathExists<'_>,
) -> Vec<Diagnostic> {
    paths
        .iter()
        .filter(|path| !exists(path))
        .map(|path| record.diagnostic("used-by", format!("path `{path}` does not exist")))
        .collect()
}

/// The manifest root opened once for a whole check.
///
/// Opening the root and keeping its path together lets a failure be reported
/// once per record with the underlying I/O error, rather than turning every
/// `used-by` path into a false "does not exist" diagnostic.
pub(crate) struct ManifestRoot<'a> {
    /// The path the root was opened from, named in a failure diagnostic.
    path: &'a Utf8Path,
    /// The opened directory, or the error from opening it.
    dir: Result<Dir, io::Error>,
}

impl<'a> ManifestRoot<'a> {
    /// Opens `path` with ambient authority as the manifest root.
    pub(crate) fn open(path: &'a Utf8Path) -> Self {
        Self {
            path,
            dir: Dir::open_ambient_dir(path, ambient_authority()),
        }
    }

    /// Reports the `used-by` paths of one record this root says are missing.
    pub(crate) fn used_by_diagnostics(
        &self,
        record: RecordRef<'_>,
        paths: &[String],
    ) -> Vec<Diagnostic> {
        match &self.dir {
            Ok(dir) => used_by_diagnostics(record, paths, &|path| dir.exists(path)),
            Err(error) => vec![record.diagnostic(
                "used-by",
                format!("cannot open manifest root `{}`: {error}", self.path),
            )],
        }
    }
}
