//! In-manifest dependency register parsing and comparison.
//!
//! Every direct declaration in `Cargo.toml` must carry a record under
//! `[package.metadata.dependency-baseline.<table>.<crate>]` with `purpose`,
//! `used-by`, and, exactly when the declaration customises features, a
//! `feature-rationale`. The comparison is one-to-one on `(table, crate)` and
//! emits a diagnostic for each missing, orphaned, or malformed record.

use std::collections::BTreeMap;

use camino::Utf8Path;
use cap_std::{ambient_authority, fs_utf8::Dir};

use super::{
    manifest::{DependencyDecl, DependencyTable},
    report::Diagnostic,
};

/// The fields of one baseline record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct BaselineRecord {
    /// Why the dependency is needed.
    pub(crate) purpose: String,
    /// Repository-relative paths that use the dependency.
    pub(crate) used_by: Vec<String>,
    /// Why the declaration customises features, when it does.
    pub(crate) feature_rationale: Option<String>,
}

/// A key identifying one record: a dependency table and a crate name.
type RecordKey = (DependencyTable, String);

/// Reads a list of strings from a record field, rejecting other types.
fn read_string_list(value: &toml::Value) -> Option<Vec<String>> {
    value
        .as_array()?
        .iter()
        .map(|item| item.as_str().map(str::to_owned))
        .collect()
}

/// One record's location, used to attribute every diagnostic it produces.
#[derive(Clone, Copy)]
struct RecordRef<'a> {
    /// The dependency table the record belongs to.
    table: DependencyTable,
    /// The crate name the record describes.
    crate_name: &'a str,
}

impl RecordRef<'_> {
    /// Builds a diagnostic for this record under the given rule.
    fn diagnostic(self, rule: &'static str, detail: impl Into<String>) -> Diagnostic {
        Diagnostic::for_crate(self.table.as_str(), self.crate_name, rule, detail)
    }
}

/// Accumulates diagnostics and validity while reading one record's fields.
struct RecordReader<'a> {
    /// The record being read.
    record: RecordRef<'a>,
    /// Whether every field seen so far is valid.
    valid: bool,
    /// Diagnostics produced while reading the fields.
    diagnostics: Vec<Diagnostic>,
}

impl<'a> RecordReader<'a> {
    /// Starts a valid read of one record.
    fn new(record: RecordRef<'a>) -> Self {
        Self {
            record,
            valid: true,
            diagnostics: Vec::new(),
        }
    }

    /// Reports one violated field rule and marks the record invalid.
    fn reject(&mut self, rule: &'static str, detail: impl Into<String>) {
        self.valid = false;
        self.diagnostics.push(self.record.diagnostic(rule, detail));
    }

    /// Reads the required `purpose` string.
    fn read_purpose(&mut self, mapping: &toml::Table) -> Option<String> {
        match mapping.get("purpose") {
            Some(toml::Value::String(text)) if !text.trim().is_empty() => Some(text.clone()),
            Some(toml::Value::String(_)) => {
                self.reject("record", "purpose must not be empty");
                None
            }
            Some(_) => {
                self.reject("form", "purpose must be a string");
                None
            }
            None => {
                self.reject("record", "record omits purpose");
                None
            }
        }
    }

    /// Reads the required `used-by` array of existing repository paths.
    fn read_used_by(&mut self, mapping: &toml::Table) -> Option<Vec<String>> {
        let Some(value) = mapping.get("used-by") else {
            self.reject("record", "record omits used-by");
            return None;
        };
        match read_string_list(value) {
            Some(paths) if !paths.is_empty() => Some(paths),
            Some(_) => {
                self.reject("used-by", "used-by must name at least one path");
                None
            }
            None => {
                self.reject("form", "used-by must be an array of strings");
                None
            }
        }
    }

    /// Reads the optional `feature-rationale` string.
    fn read_rationale(&mut self, mapping: &toml::Table) -> Option<String> {
        match mapping.get("feature-rationale") {
            None => None,
            Some(toml::Value::String(text)) if !text.trim().is_empty() => Some(text.clone()),
            Some(toml::Value::String(_)) => {
                self.reject("feature-rationale", "feature-rationale must not be empty");
                None
            }
            Some(_) => {
                self.reject("form", "feature-rationale must be a string");
                None
            }
        }
    }

    /// Rejects every record key outside the reviewed set.
    fn check_keys(&mut self, mapping: &toml::Table) {
        for key in mapping.keys() {
            if !matches!(key.as_str(), "purpose" | "used-by" | "feature-rationale") {
                self.reject("form", format!("unreviewed record key `{key}`"));
            }
        }
    }

    /// Finishes the read, returning the validity flag and diagnostics.
    fn finish(self) -> (bool, Vec<Diagnostic>) { (self.valid, self.diagnostics) }
}

/// Reads one record's fields, reporting every unknown or mistyped field.
fn read_record(
    record: RecordRef<'_>,
    value: &toml::Value,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<BaselineRecord> {
    let Some(mapping) = value.as_table() else {
        diagnostics.push(record.diagnostic("form", "record must be a table"));
        return None;
    };
    let mut reader = RecordReader::new(record);
    reader.check_keys(mapping);
    let purpose = reader.read_purpose(mapping);
    let used_by = reader.read_used_by(mapping);
    let feature_rationale = reader.read_rationale(mapping);
    let (valid, produced) = reader.finish();
    diagnostics.extend(produced);
    if !valid {
        return None;
    }
    Some(BaselineRecord {
        purpose: purpose?,
        used_by: used_by?,
        feature_rationale,
    })
}

/// A record the manifest declares, whether or not its contents validated.
///
/// Presence and validity are separate facts: an invalid record suppresses the
/// redundant `unrecorded` diagnostic, but content checks that need a valid
/// record must not run against a placeholder.
enum RecordEntry {
    /// The record parsed and passed every field rule.
    Valid(BaselineRecord),
    /// The record is present but failed validation; diagnostics were reported.
    Invalid,
}

impl RecordEntry {
    /// Returns the validated record, or `None` when validation failed.
    fn valid(&self) -> Option<&BaselineRecord> {
        match self {
            Self::Valid(record) => Some(record),
            Self::Invalid => None,
        }
    }
}

/// Reads every record under `[package.metadata.dependency-baseline]`.
fn read_records(
    manifest: &toml::Table,
    diagnostics: &mut Vec<Diagnostic>,
) -> BTreeMap<RecordKey, RecordEntry> {
    let mut records = BTreeMap::new();
    let Some(baseline) = manifest
        .get("package")
        .and_then(|package| package.get("metadata"))
        .and_then(|metadata| metadata.get("dependency-baseline"))
    else {
        return records;
    };
    let Some(tables) = baseline.as_table() else {
        diagnostics.push(Diagnostic::for_section(
            "dependency-baseline",
            "form",
            "must be a table of dependency-table records",
        ));
        return records;
    };
    for (table_name, table_entries) in tables {
        let Some(table) = DependencyTable::from_name(table_name) else {
            diagnostics.push(Diagnostic::for_section(
                table_name,
                "form",
                "unknown record table; use dependencies, dev-dependencies, or build-dependencies",
            ));
            continue;
        };
        let Some(entries) = table_entries.as_table() else {
            diagnostics.push(Diagnostic::for_section(
                table_name,
                "form",
                "record table must be a table of records",
            ));
            continue;
        };
        for (crate_name, value) in entries {
            let record_ref = RecordRef { table, crate_name };
            let entry = read_record(record_ref, value, diagnostics)
                .map_or(RecordEntry::Invalid, RecordEntry::Valid);
            records.entry((table, crate_name.clone())).or_insert(entry);
        }
    }
    records
}

/// Verifies that each `used-by` path exists relative to the manifest root.
///
/// A root that cannot be opened is reported once under `used-by` rather than
/// turning every path into a false "does not exist" diagnostic, and the
/// underlying I/O error is preserved in the detail.
fn used_by_diagnostics(
    record: RecordRef<'_>,
    paths: &[String],
    root: &Utf8Path,
) -> Vec<Diagnostic> {
    let dir = match Dir::open_ambient_dir(root, ambient_authority()) {
        Ok(dir) => dir,
        Err(error) => {
            return vec![record.diagnostic(
                "used-by",
                format!("cannot open manifest root `{root}`: {error}"),
            )];
        }
    };
    paths
        .iter()
        .filter(|path| !dir.exists(path))
        .map(|path| record.diagnostic("used-by", format!("path `{path}` does not exist")))
        .collect()
}

/// Builds a diagnostic for one declaration or record key under the given rule.
fn key_diagnostic(key: &RecordKey, rule: &'static str, detail: &'static str) -> Diagnostic {
    Diagnostic::for_crate(key.0.as_str(), &key.1, rule, detail.to_owned())
}

/// Reports declarations with no record and records naming no declaration.
fn unmatched_diagnostics(
    declared: &BTreeMap<RecordKey, &DependencyDecl>,
    records: &BTreeMap<RecordKey, RecordEntry>,
) -> Vec<Diagnostic> {
    let unrecorded = declared
        .keys()
        .filter(|key| !records.contains_key(*key))
        .map(|key| {
            key_diagnostic(
                key,
                "unrecorded",
                "declaration has no dependency-baseline record",
            )
        });
    let orphans = records
        .keys()
        .filter(|key| !declared.contains_key(*key))
        .map(|key| key_diagnostic(key, "orphan", "record names no declared dependency"));
    unrecorded.chain(orphans).collect()
}

/// Reports a missing or surplus `feature-rationale` for a matched pair.
fn feature_rationale_diagnostics(
    decl: &DependencyDecl,
    record: &BaselineRecord,
) -> Vec<Diagnostic> {
    let diagnostic = |detail: &'static str| {
        Diagnostic::for_crate(
            decl.table.as_str(),
            decl.name.as_str(),
            "feature-rationale",
            detail.to_owned(),
        )
    };
    match (
        decl.customizes_features(),
        record.feature_rationale.is_some(),
    ) {
        (true, false) => vec![diagnostic(
            "customized features require a feature-rationale",
        )],
        (false, true) => vec![diagnostic(
            "feature-rationale is present for a default declaration",
        )],
        _ => Vec::new(),
    }
}

/// Checks record contents when a record matches a declaration.
fn matched_record_diagnostics(
    key: &RecordKey,
    decl: &DependencyDecl,
    record: &BaselineRecord,
    root: &Utf8Path,
) -> Vec<Diagnostic> {
    let record_ref = RecordRef {
        table: key.0,
        crate_name: &key.1,
    };
    let mut diagnostics = used_by_diagnostics(record_ref, &record.used_by, root);
    diagnostics.extend(feature_rationale_diagnostics(decl, record));
    diagnostics
}

/// Compares declarations with records and checks record contents.
pub(crate) fn record_diagnostics(
    manifest: &toml::Table,
    declarations: &[DependencyDecl],
    root: &Utf8Path,
) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let records = read_records(manifest, &mut diagnostics);
    let declared: BTreeMap<RecordKey, &DependencyDecl> = declarations
        .iter()
        .map(|decl| ((decl.table, decl.name.as_str().to_owned()), decl))
        .collect();
    diagnostics.extend(unmatched_diagnostics(&declared, &records));
    for (key, entry) in &records {
        let (Some(decl), Some(record)) = (declared.get(key), entry.valid()) else {
            continue;
        };
        diagnostics.extend(matched_record_diagnostics(key, decl, record, root));
    }
    diagnostics
}

#[cfg(test)]
#[path = "records_cases.rs"]
mod cases;
