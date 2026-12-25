//! Metamorphic property for requirement classification (`L-CLASSIFY`).
//!
//! The classifier must depend only on a requirement's shape: the operator, the
//! number of comparators, which version components are present, whether a
//! pre-release is present, and where wildcards sit. This property renders each
//! shape with generated numbers and compares the verdict with the same shape's
//! canonical `1.2.3` representative, so it does not restate the rules.

use proptest::{prelude::*, sample::select};

use super::requirement::{Classified, classify_tag};

/// One requirement shape as a template and its canonical representative.
#[derive(Clone, Copy, Debug)]
struct Shape {
    /// Template with `{a}`, `{b}`, `{c}`, and `{d}` number placeholders.
    template: &'static str,
    /// The same shape rendered with the canonical `1.2.3` numbers.
    canonical: &'static str,
}

/// Every shape in the finite partition from the verification plan.
const SHAPES: &[Shape] = &[
    Shape {
        template: "{a}.{b}.{c}",
        canonical: "1.2.3",
    },
    Shape {
        template: "^{a}.{b}.{c}",
        canonical: "^1.2.3",
    },
    Shape {
        template: "~{a}.{b}.{c}",
        canonical: "~1.2.3",
    },
    Shape {
        template: "={a}.{b}.{c}",
        canonical: "=1.2.3",
    },
    Shape {
        template: ">={a}.{b}.{c}",
        canonical: ">=1.2.3",
    },
    Shape {
        template: "<{a}",
        canonical: "<2",
    },
    Shape {
        template: "{a}",
        canonical: "1",
    },
    Shape {
        template: "{a}.{b}",
        canonical: "0.1",
    },
    Shape {
        template: "{a}.*",
        canonical: "1.*",
    },
    Shape {
        template: "^{a}.*",
        canonical: "^1.*",
    },
    Shape {
        template: "*",
        canonical: "*",
    },
    Shape {
        template: "{a}.{b}.{c}-alpha",
        canonical: "1.2.3-alpha",
    },
    Shape {
        template: ">={a}.{b}, <{d}.{c}",
        canonical: ">=1.2, <1.5",
    },
];

/// Numbers drawn for one generated requirement.
#[derive(Clone, Debug)]
struct Numbers {
    /// First number placeholder.
    a: u64,
    /// Second number placeholder.
    b: u64,
    /// Third number placeholder.
    c: u64,
    /// Fourth number placeholder.
    d: u64,
}

/// Generated requirement case: a shape, its numbers, and a crate name.
#[derive(Clone, Debug)]
struct GeneratedCase {
    /// Chosen shape.
    shape: Shape,
    /// Drawn numbers.
    numbers: Numbers,
    /// Drawn crate name.
    crate_name: String,
}

/// Renders one template with the generated numbers substituted.
fn render(template: &str, numbers: &Numbers) -> String {
    template
        .replace("{a}", &numbers.a.to_string())
        .replace("{b}", &numbers.b.to_string())
        .replace("{c}", &numbers.c.to_string())
        .replace("{d}", &numbers.d.to_string())
}

/// Classifies a requirement for a named crate; crate identity never changes it.
fn verdict_for(crate_name: &str, requirement: &str) -> Classified {
    let _ = crate_name;
    classify_tag(requirement)
}

/// Generates a crate name matching `[a-z][a-z0-9_-]{0,15}`.
fn crate_name() -> impl Strategy<Value = String> {
    prop::string::string_regex("[a-z][a-z0-9_-]{0,15}")
        .expect("the crate-name pattern is a valid regular expression")
}

/// Generates one version number, favouring small edge values.
fn number() -> impl Strategy<Value = u64> {
    prop_oneof![
        2 => Just(0u64),
        1 => Just(1u64),
        1 => 0u64..=20,
        2 => 0u64..=10_000,
    ]
}

/// Generates a shape index, four numbers, and a crate name.
fn generated_case() -> impl Strategy<Value = GeneratedCase> {
    (
        select(SHAPES.to_vec()),
        number(),
        number(),
        number(),
        number(),
        crate_name(),
    )
        .prop_map(|(shape, a, b, c, d, crate_name)| GeneratedCase {
            shape,
            numbers: Numbers { a, b, c, d },
            crate_name,
        })
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 256, ..ProptestConfig::default() })]

    /// Checks that a shape's verdict does not depend on its numbers or crate.
    #[test]
    fn classification_depends_only_on_shape(case in generated_case()) {
        let generated = render(case.shape.template, &case.numbers);
        let actual = verdict_for(&case.crate_name, &generated);
        let expected = verdict_for(&case.crate_name, case.shape.canonical);
        prop_assert_eq!(
            actual,
            expected,
            "requirement {} (template {}, crate {}) must classify like {}",
            generated,
            case.shape.template,
            case.crate_name,
            case.shape.canonical,
        );
    }
}

#[cfg(test)]
mod tests {
    //! Unit checks for the requirement-classification property.

    use super::{Classified, SHAPES};
    use crate::requirement::classify_tag;

    /// The shape list must mix accepted and rejected shapes, so rejecting or
    /// accepting everything cannot satisfy the property.
    #[test]
    fn shape_list_contains_accepted_and_rejected_shapes() {
        let accepted = SHAPES
            .iter()
            .filter(|shape| classify_tag(shape.canonical) == Classified::Accepted)
            .count();
        let rejected = SHAPES.len() - accepted;
        assert!(
            accepted > 0 && rejected > 0,
            "the shape list must contain both accepted ({accepted}) and rejected ({rejected}) \
             shapes"
        );
    }
}
