//! Strict YAML parsing shared by the workflow contract tests.
//!
//! Workflow scalars follow YAML 1.2 core-schema boolean spellings. The parser
//! defaults to YAML 1.1 forms as well, which would let an unquoted `off` or
//! `yes` masquerade as an approved `false` or `true` action input.

use serde_json::Value;

/// Options used for every workflow document parse.
///
/// `strict_booleans` keeps YAML 1.1 spellings such as `off`, `no`, and `yes`
/// as text instead of inferring booleans.
///
/// # Examples
///
/// ```
/// # fn main() -> Result<(), serde_saphyr::Error> {
/// let value: serde_json::Value =
///     serde_saphyr::from_str_with_options("flag: off", workflow_yaml::options())?;
/// assert_eq!(
///     value.get("flag"),
///     Some(&serde_json::Value::String("off".to_owned())),
///     "strict parsing must retain `off` as text"
/// );
/// # Ok(())
/// # }
/// ```
pub(crate) fn options() -> serde_saphyr::Options {
    serde_saphyr::options! { strict_booleans: true }
}

/// Parses a workflow document into JSON values using strict YAML 1.2 booleans.
///
/// Duplicate mapping keys are rejected by the parser's default duplicate-key
/// policy.
///
/// # Examples
///
/// ```
/// # fn main() -> Result<(), serde_saphyr::Error> {
/// let value = workflow_yaml::parse_value("enabled: off")?;
/// assert_eq!(
///     value.get("enabled"),
///     Some(&serde_json::Value::String("off".to_owned())),
///     "strict parsing must retain `off` as text"
/// );
/// # Ok(())
/// # }
/// ```
pub(crate) fn parse_value(source: &str) -> Result<Value, serde_saphyr::Error> {
    serde_saphyr::from_str_with_options(source, options())
}
