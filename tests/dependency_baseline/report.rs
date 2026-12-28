//! Deterministic diagnostic report for the dependency baseline contract.
//!
//! One diagnostic names the manifest table, the crate (when one applies), the
//! rule, and a bounded detail string. The report sorts diagnostics by table,
//! crate, and rule, and renders them as one line each so the combined report
//! snapshot is stable and contains no absolute path or registry-resolved
//! version.

use std::fmt;

/// One rule violation found while checking the manifest.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Diagnostic {
    /// Manifest table name, or a related top-level section.
    pub(crate) table: String,
    /// Declared crate name, when the diagnostic belongs to one crate.
    pub(crate) crate_name: Option<String>,
    /// Stable rule tag.
    pub(crate) rule: &'static str,
    /// Bounded human-readable detail.
    pub(crate) detail: String,
}

impl Diagnostic {
    /// Creates a diagnostic, attaching a crate name when the violation belongs
    /// to one crate.
    fn new(
        table: impl Into<String>,
        crate_name: Option<String>,
        rule: &'static str,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            table: table.into(),
            crate_name,
            rule,
            detail: detail.into(),
        }
    }

    /// Creates a diagnostic belonging to one crate in one table.
    pub(crate) fn for_crate(
        table: impl Into<String>,
        crate_name: impl Into<String>,
        rule: &'static str,
        detail: impl Into<String>,
    ) -> Self {
        Self::new(table, Some(crate_name.into()), rule, detail)
    }

    /// Creates a diagnostic about a manifest section without a crate.
    pub(crate) fn for_section(
        table: impl Into<String>,
        rule: &'static str,
        detail: impl Into<String>,
    ) -> Self {
        Self::new(table, None, rule, detail)
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.crate_name {
            Some(crate_name) => {
                write!(
                    formatter,
                    "{}.{}: {}: {}",
                    self.table, crate_name, self.rule, self.detail
                )
            }
            None => write!(formatter, "{}: {}: {}", self.table, self.rule, self.detail),
        }
    }
}

impl std::error::Error for Diagnostic {}

/// The sorted set of diagnostics produced for one manifest.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Report {
    /// Sorted diagnostics; empty when the manifest satisfies the contract.
    diagnostics: Vec<Diagnostic>,
}

impl Report {
    /// Builds a report sorted by table, then crate, then rule.
    pub(crate) fn new(mut diagnostics: Vec<Diagnostic>) -> Self {
        diagnostics.sort_by(|left, right| {
            left.table
                .cmp(&right.table)
                .then_with(|| left.crate_name.cmp(&right.crate_name))
                .then_with(|| left.rule.cmp(right.rule))
                .then_with(|| left.detail.cmp(&right.detail))
        });
        Self { diagnostics }
    }

    /// Returns the sorted diagnostics.
    pub(crate) fn diagnostics(&self) -> &[Diagnostic] { &self.diagnostics }

    /// Reports whether the manifest satisfied every rule.
    pub(crate) fn is_empty(&self) -> bool { self.diagnostics.is_empty() }

    /// Renders the report as one diagnostic per line.
    pub(crate) fn render(&self) -> String {
        self.diagnostics
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl fmt::Display for Report {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.render())
    }
}

#[cfg(test)]
mod tests {
    //! Unit checks for the diagnostic report ordering and rendering.

    use super::{Diagnostic, Report};

    /// Diagnostics sort by table, then crate, then rule regardless of input.
    #[test]
    fn report_sorts_by_table_crate_and_rule() {
        let report = Report::new(vec![
            Diagnostic::for_crate("dev-dependencies", "zeta", "unrecorded", "zeta"),
            Diagnostic::for_section("features", "features", "feature matrix"),
            Diagnostic::for_crate("dependencies", "beta", "caret", "beta"),
            Diagnostic::for_crate("dependencies", "alpha", "caret", "alpha"),
        ]);
        let rendered = report.render();
        assert_eq!(
            rendered,
            "dependencies.alpha: caret: alpha\ndependencies.beta: caret: \
             beta\ndev-dependencies.zeta: unrecorded: zeta\nfeatures: features: feature matrix",
            "the combined report must sort deterministically"
        );
    }

    /// Diagnostics sharing table, crate, and rule sort by detail, so the
    /// report is deterministic even when only the detail differs.
    #[test]
    fn report_sorts_shared_table_crate_and_rule_by_detail() {
        let ordered = [
            "dependencies.bytes: used-by: path `a` does not exist",
            "dependencies.bytes: used-by: path `b` does not exist",
            "dependencies.bytes: used-by: path `c` does not exist",
        ];
        let diagnostics: Vec<Diagnostic> = ["a", "b", "c"]
            .iter()
            .map(|name| {
                Diagnostic::for_crate(
                    "dependencies",
                    "bytes",
                    "used-by",
                    format!("path `{name}` does not exist"),
                )
            })
            .collect();
        let mut reversed = diagnostics.clone();
        reversed.reverse();
        reversed.swap(0, 1);
        assert_eq!(
            Report::new(diagnostics.clone()).render(),
            ordered.join("\n"),
            "the reference order must be sorted by detail"
        );
        assert_eq!(
            Report::new(reversed).render(),
            ordered.join("\n"),
            "a permuted input must sort to the same detail order"
        );
    }

    /// A report with one diagnostic is never empty.
    #[test]
    fn non_empty_report_reports_not_empty() {
        let report = Report::new(vec![Diagnostic::for_section("patch", "override", "patch")]);
        assert!(
            !report.is_empty(),
            "a diagnostic makes the report non-empty"
        );
        assert_eq!(report.diagnostics().len(), 1, "one diagnostic is retained");
    }
}
