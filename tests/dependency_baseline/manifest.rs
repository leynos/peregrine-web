//! Manifest extraction and declaration-form checks for the dependency baseline.
//!
//! Extraction turns accepted dependency declarations into the fields the
//! contract reasons about and records one diagnostic for every declaration form
//! or manifest table that has not been reviewed. It never classifies
//! requirements or compares records: those stay in `requirement.rs` and
//! `records.rs` so each diagnostic names one rule.

use std::collections::BTreeSet;

use super::report::Diagnostic;

/// Which manifest table declared a dependency.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum DependencyTable {
    /// Runtime dependencies.
    Dependencies,
    /// Development-only dependencies.
    DevDependencies,
    /// Build-script dependencies.
    BuildDependencies,
}

impl DependencyTable {
    /// Returns the manifest table name used in diagnostics and lookups.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Dependencies => "dependencies",
            Self::DevDependencies => "dev-dependencies",
            Self::BuildDependencies => "build-dependencies",
        }
    }

    /// Parses a record table name back into its member.
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        match name {
            "dependencies" => Some(Self::Dependencies),
            "dev-dependencies" => Some(Self::DevDependencies),
            "build-dependencies" => Some(Self::BuildDependencies),
            _ => None,
        }
    }

    /// Enumerates the dependency tables in declaration order.
    pub(crate) const ALL: [Self; 3] = [
        Self::Dependencies,
        Self::DevDependencies,
        Self::BuildDependencies,
    ];
}

/// A crate name as written in the manifest.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct CrateName(String);

impl CrateName {
    /// Wraps a manifest key as a crate name.
    pub(crate) fn new(name: impl Into<String>) -> Self { Self(name.into()) }

    /// Returns the crate name text.
    pub(crate) fn as_str(&self) -> &str { &self.0 }
}

/// One direct dependency as the baseline contract sees it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DependencyDecl {
    /// Table that declared it.
    pub(crate) table: DependencyTable,
    /// Declared crate name.
    pub(crate) name: CrateName,
    /// Raw requirement string, classified separately.
    pub(crate) requirement: String,
    /// Whether default features stay enabled.
    pub(crate) default_features: bool,
    /// Explicitly enabled features.
    pub(crate) features: BTreeSet<String>,
    /// Whether the declaration carries an explicit `features` key, even when
    /// the list is empty.
    pub(crate) sets_features: bool,
}

impl DependencyDecl {
    /// Whether this declaration customizes features in any way.
    pub(crate) fn customizes_features(&self) -> bool {
        self.sets_features || !self.default_features || !self.features.is_empty()
    }
}

/// The declarations extracted from a manifest and every form violation found.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct ManifestScan {
    /// Accepted declarations in manifest order.
    pub(crate) declarations: Vec<DependencyDecl>,
    /// Form and feature-surface diagnostics.
    pub(crate) diagnostics: Vec<Diagnostic>,
}

impl ManifestScan {
    /// Appends one diagnostic to the scan.
    fn push(&mut self, diagnostic: Diagnostic) { self.diagnostics.push(diagnostic); }

    /// Pushes one diagnostic about a manifest section without a crate.
    fn reject_section(&mut self, table: &str, rule: &'static str, detail: &str) {
        self.push(Diagnostic::for_section(table, rule, detail.to_owned()));
    }
}

/// Names the TOML type of a value for diagnostics.
fn type_name(value: &toml::Value) -> &'static str {
    match value {
        toml::Value::String(_) => "string",
        toml::Value::Integer(_) => "integer",
        toml::Value::Float(_) => "float",
        toml::Value::Boolean(_) => "boolean",
        toml::Value::Datetime(_) => "datetime",
        toml::Value::Array(_) => "array",
        toml::Value::Table(_) => "table",
    }
}

/// Parses the manifest text, reporting a parse failure as a diagnostic.
pub(crate) fn parse_manifest(file: &str, source: &str) -> Result<toml::Table, Diagnostic> {
    toml::from_str::<toml::Table>(source).map_err(|error| {
        Diagnostic::for_section(
            file,
            "unparseable",
            format!("manifest does not parse: {error}"),
        )
    })
}

/// Fields collected from one table-form declaration and its diagnostics.
struct TableForm<'a> {
    /// The declaration's table and crate name.
    table: DependencyTable,
    /// The declaration's crate name.
    name: &'a str,
    /// Whether every key seen so far is reviewed.
    is_valid: bool,
    /// Whether default features stay enabled.
    default_features: bool,
    /// Explicitly enabled features.
    features: BTreeSet<String>,
    /// Whether the `features` key is present, even with an empty list.
    sets_features: bool,
    /// Diagnostics for unreviewed or mistyped keys.
    diagnostics: Vec<Diagnostic>,
}

impl<'a> TableForm<'a> {
    /// Starts a valid form with default features enabled and no extra features.
    fn new(table: DependencyTable, name: &'a str) -> Self {
        Self {
            table,
            name,
            is_valid: true,
            default_features: true,
            features: BTreeSet::new(),
            sets_features: false,
            diagnostics: Vec::new(),
        }
    }

    /// Builds a crate diagnostic for this declaration under the given rule.
    fn diagnostic(&self, rule: &'static str, detail: impl Into<String>) -> Diagnostic {
        Diagnostic::for_crate(self.table.as_str(), self.name, rule, detail)
    }

    /// Reads one key, rejecting any key or value form that has not been reviewed.
    fn read_key(&mut self, key: &str, value: &toml::Value) {
        match key {
            "version" => self.read_version(value),
            "features" => self.read_features(value),
            "default-features" => self.read_default_features(value),
            "optional" => {
                self.is_valid = false;
                self.diagnostics.push(self.diagnostic(
                    "features",
                    "optional dependencies require the design §11 feature matrix",
                ));
            }
            other => {
                self.is_valid = false;
                self.diagnostics
                    .push(self.diagnostic("form", format!("unreviewed key `{other}`")));
            }
        }
    }

    /// Checks that `version` is a string; the value is read by the caller.
    fn read_version(&mut self, value: &toml::Value) {
        if !value.is_str() {
            self.is_valid = false;
            self.diagnostics.push(self.diagnostic(
                "form",
                format!("key `version` must be a string, found {}", type_name(value)),
            ));
        }
    }

    /// Reads the `features` array, rejecting any non-string item.
    fn read_features(&mut self, value: &toml::Value) {
        if let Some(parsed) = read_features(value) {
            self.features = parsed;
            self.sets_features = true;
        } else {
            self.is_valid = false;
            self.diagnostics
                .push(self.diagnostic("form", "key `features` must be an array of strings"));
        }
    }

    /// Reads the `default-features` boolean.
    fn read_default_features(&mut self, value: &toml::Value) {
        if let Some(enabled) = value.as_bool() {
            self.default_features = enabled;
        } else {
            self.is_valid = false;
            self.diagnostics
                .push(self.diagnostic("form", "key `default-features` must be a boolean"));
        }
    }

    /// Converts the form into a declaration when it is valid and names a version.
    fn finish(mut self, mapping: &toml::Table) -> (Option<DependencyDecl>, Vec<Diagnostic>) {
        let Some(requirement) = mapping.get("version").and_then(toml::Value::as_str) else {
            if self.is_valid {
                self.is_valid = false;
                self.diagnostics.push(
                    self.diagnostic("form", "table declaration omits the `version` requirement"),
                );
            }
            return (None, self.diagnostics);
        };
        let declaration = self.is_valid.then(|| DependencyDecl {
            table: self.table,
            name: CrateName::new(self.name),
            requirement: requirement.to_owned(),
            default_features: self.default_features,
            features: self.features,
            sets_features: self.sets_features,
        });
        (declaration, self.diagnostics)
    }
}

/// Reads the reviewed keys of one table-form declaration.
fn read_table_form(
    table: DependencyTable,
    name: &str,
    mapping: &toml::Table,
    scan: &mut ManifestScan,
) -> Option<DependencyDecl> {
    let mut form = TableForm::new(table, name);
    for (key, value) in mapping {
        form.read_key(key, value);
    }
    let (declaration, diagnostics) = form.finish(mapping);
    scan.diagnostics.extend(diagnostics);
    declaration
}

/// Reads a `features` array, rejecting any non-string item.
fn read_features(value: &toml::Value) -> Option<BTreeSet<String>> {
    let items = value.as_array()?;
    items
        .iter()
        .map(|item| item.as_str().map(str::to_owned))
        .collect()
}

/// Extracts one declaration from a string or table value.
fn extract_declaration(
    table: DependencyTable,
    name: &str,
    value: &toml::Value,
    scan: &mut ManifestScan,
) -> Option<DependencyDecl> {
    match value {
        toml::Value::String(requirement) => Some(DependencyDecl {
            table,
            name: CrateName::new(name),
            requirement: requirement.clone(),
            default_features: true,
            features: BTreeSet::new(),
            sets_features: false,
        }),
        toml::Value::Table(mapping) => read_table_form(table, name, mapping, scan),
        other => {
            scan.push(Diagnostic::for_crate(
                table.as_str(),
                name,
                "form",
                format!(
                    "declaration must be a version string or table, found {}",
                    type_name(other)
                ),
            ));
            None
        }
    }
}

/// Records diagnostics for unreviewed top-level manifest sections.
fn check_sections(manifest: &toml::Table, scan: &mut ManifestScan) {
    if manifest.contains_key("features") {
        scan.reject_section(
            "features",
            "features",
            "the crate must not declare Cargo features without the design §11 matrix",
        );
    }
    for name in ["patch", "replace"] {
        if manifest.contains_key(name) {
            scan.reject_section(name, "form", "manifest overrides are not reviewed");
        }
    }
    check_target_sections(manifest, scan);
}

/// Rejects platform-specific dependency tables under `[target.<condition>]`.
fn check_target_sections(manifest: &toml::Table, scan: &mut ManifestScan) {
    let Some(toml::Value::Table(target)) = manifest.get("target") else {
        return;
    };
    for (condition, value) in target {
        let Some(nested) = value.as_table() else {
            continue;
        };
        for key in nested.keys() {
            if DependencyTable::from_name(key).is_none() {
                continue;
            }
            scan.reject_section(
                &format!("target.{condition}"),
                "form",
                &format!("platform-specific dependency table `{key}` is not reviewed"),
            );
        }
    }
}

/// Extracts every declaration from one dependency table and reports a table
/// whose value is not a table.
fn read_dependency_table(table: DependencyTable, manifest: &toml::Table, scan: &mut ManifestScan) {
    let Some(value) = manifest.get(table.as_str()) else {
        return;
    };
    let Some(entries) = value.as_table() else {
        scan.diagnostics.push(Diagnostic::for_section(
            table.as_str(),
            "form",
            format!("must be a table, found {}", type_name(value)),
        ));
        return;
    };
    for (name, entry) in entries {
        if let Some(declaration) = extract_declaration(table, name, entry, scan) {
            scan.declarations.push(declaration);
        }
    }
}

/// Extracts every direct declaration and every form violation from the manifest.
pub(crate) fn scan_manifest(manifest: &toml::Table) -> ManifestScan {
    let mut scan = ManifestScan::default();
    check_sections(manifest, &mut scan);
    for table in DependencyTable::ALL {
        read_dependency_table(table, manifest, &mut scan);
    }
    scan
}

#[cfg(test)]
#[path = "manifest_cases.rs"]
mod cases;
