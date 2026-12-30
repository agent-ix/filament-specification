use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq, Eq)]
struct Rational {
    numerator: String,
    denominator: String,
}

fn parse_reported_result(path: &Path) -> Rational {
    let contents = fs::read_to_string(path).expect("read exact tool output");
    let line = contents
        .lines()
        .find(|line| line.starts_with("Result"))
        .expect("tool output has a result line");
    let value = line
        .split_once(':')
        .expect("result line has a colon")
        .1
        .split_whitespace()
        .next()
        .expect("result line has a value");
    let (numerator, denominator) = value.split_once('/').expect("exact result is rational");
    Rational {
        numerator: numerator.to_owned(),
        denominator: denominator.to_owned(),
    }
}

fn power(value: u32, exponent: usize) -> String {
    let mut limbs = vec![1_u64];
    for _ in 0..exponent {
        let mut carry = 0_u64;
        for limb in &mut limbs {
            let product = *limb * u64::from(value) + carry;
            *limb = product % 1_000_000_000;
            carry = product / 1_000_000_000;
        }
        while carry != 0 {
            limbs.push(carry % 1_000_000_000);
            carry /= 1_000_000_000;
        }
    }
    let mut output = limbs.pop().expect("positive power has a limb").to_string();
    for limb in limbs.iter().rev() {
        output.push_str(&format!("{limb:09}"));
    }
    output
}

fn result_path(root: &Path, name: &str) -> PathBuf {
    root.join("results").join(name)
}

fn manifest_row<'a>(manifest: &'a str, id: &str) -> &'a str {
    let marker = format!("\"id\": \"{id}\"");
    let start = manifest.find(&marker).expect("manifest row is present");
    let end = manifest[start..]
        .find("\n    }")
        .map(|offset| start + offset)
        .expect("manifest row is closed");
    &manifest[start..end]
}

fn field_values<'a>(row: &'a str, field: &str) -> Vec<&'a str> {
    let marker = format!("\"{field}\": \"");
    let mut rest = row;
    let mut values = Vec::new();
    while let Some(start) = rest.find(&marker) {
        let value_start = start + marker.len();
        let end = rest[value_start..]
            .find('"')
            .map(|offset| value_start + offset)
            .expect("manifest string is closed");
        values.push(&rest[value_start..end]);
        rest = &rest[end + 1..];
    }
    values
}

fn assert_manifest_row(
    manifest: &str,
    id: &str,
    model: &str,
    property_file: &str,
    source: &str,
    oracle: &str,
    outputs: [&str; 2],
) {
    let row = manifest_row(manifest, id);
    assert_eq!(field_values(row, "model"), [model]);
    assert_eq!(field_values(row, "property_file"), [property_file]);
    assert!(row.contains(oracle), "wrong rational oracle for {id}");
    assert!(row.contains(source), "wrong source reference for {id}");
    let mut actual_outputs = field_values(row, "output_file");
    let mut expected_outputs = outputs.to_vec();
    actual_outputs.sort_unstable();
    expected_outputs.sort_unstable();
    assert_eq!(actual_outputs, expected_outputs, "wrong run files for {id}");
}

#[test]
fn every_manifest_model_and_property_input_is_retained() {
    let root = Path::new("proposals/exact-probability-corpus-v1");
    let manifest = fs::read_to_string(root.join("manifest.json")).expect("read corpus manifest");
    assert_manifest_row(
        &manifest,
        "deliver-min",
        "models/deliver.prism",
        "models/deliver-min.props",
        "\"source\": {\"repository\": \"agent-ix/fsl\", \"path\": \"fsl-command/tests/it/cli_contract/analyze.rs\", \"test\": \"exact_probability_deliver_scheduler_extrema_match_the_field\", \"fixture\": \"deliver_scheduler_bounds_case; minimum scheduler choice\"}",
        "\"numerator\": \"24\", \"denominator\": \"25\"",
        [
            "results/deliver-min-storm-2.0.0.log",
            "results/deliver-min-prism-4.12.log",
        ],
    );
    assert_manifest_row(
        &manifest,
        "deliver-max",
        "models/deliver.prism",
        "models/deliver-max.props",
        "\"source\": {\"repository\": \"agent-ix/fsl\", \"path\": \"fsl-command/tests/it/cli_contract/analyze.rs\", \"test\": \"exact_probability_deliver_scheduler_extrema_match_the_field\", \"fixture\": \"deliver_scheduler_bounds_case; maximum scheduler choice\"}",
        "\"numerator\": \"99\", \"denominator\": \"100\"",
        [
            "results/deliver-max-storm-2.0.0.log",
            "results/deliver-max-prism-4.12.log",
        ],
    );
    assert_manifest_row(
        &manifest,
        "deliver-even",
        "models/deliver-even.prism",
        "models/deliver-even.props",
        "\"source\": {\"repository\": \"agent-ix/fsl\", \"path\": \"fsl-command/tests/it/cli_contract/analyze.rs\", \"test\": \"exact_probability_observer_reports_subphases_without_changing_the_outcome\", \"fixture\": \"finite_probability_case\"}",
        "\"numerator\": \"391\", \"denominator\": \"400\"",
        [
            "results/deliver-even-storm-2.0.0.log",
            "results/deliver-even-prism-4.12.log",
        ],
    );
    assert_manifest_row(
        &manifest,
        "nofault-1000",
        "models/nofault-1000.prism",
        "models/nofault-1000.props",
        "\"source\": {\"repository\": \"agent-ix/fsl\", \"path\": \"fsl-command/tests/it/cli_contract/analyze.rs\", \"test\": \"exact_probability_observer_profiles_nofault_size_ladder\", \"fixture\": \"no_fault_probability_case(1000)\"}",
        "\"expression\": \"(9999999/10000000)^1000\"",
        [
            "results/nofault-1000-storm-2.0.0.log",
            "results/nofault-1000-prism-4.12.log",
        ],
    );
    assert_manifest_row(
        &manifest,
        "seeded-sparse-1000",
        "models/seeded-sparse-1000.prism",
        "models/seeded-sparse-1000.props",
        "\"source\": {\"repository\": \"agent-ix/filament-specification\", \"path\": \"proposals/exact-probability-corpus-v1/generate_sparse.rs\", \"test\": \"seeded_permutation_and_model_are_stable\", \"fixture\": \"generated_model with the manifest seed\"}",
        "\"expression\": \"(9/10)^1000\"",
        [
            "results/seeded-sparse-1000-storm-2.0.0.log",
            "results/seeded-sparse-1000-prism-4.12.log",
        ],
    );
    for name in [
        "models/deliver.prism",
        "models/deliver-even.prism",
        "models/nofault-1000.prism",
        "models/seeded-sparse-1000.prism",
        "models/deliver-min.props",
        "models/deliver-max.props",
        "models/deliver-even.props",
        "models/nofault-1000.props",
        "models/seeded-sparse-1000.props",
    ] {
        assert!(root.join(name).is_file(), "missing corpus input {name}");
    }
}

fn check_pair(root: &Path, stem: &str, numerator: &str, denominator: &str) {
    let expected = Rational {
        numerator: numerator.to_owned(),
        denominator: denominator.to_owned(),
    };
    for suffix in ["storm-2.0.0.log", "prism-4.12.log"] {
        let path = result_path(root, &format!("{stem}-{suffix}"));
        assert_eq!(parse_reported_result(&path), expected, "{}", path.display());
    }
}

#[test]
fn exact_tool_results_match_every_rational_oracle() {
    let root = Path::new("proposals/exact-probability-corpus-v1");
    check_pair(root, "deliver-min", "24", "25");
    check_pair(root, "deliver-max", "99", "100");
    check_pair(root, "deliver-even", "391", "400");
    check_pair(
        root,
        "nofault-1000",
        &power(9_999_999, 1_000),
        &power(10_000_000, 1_000),
    );
    check_pair(root, "seeded-sparse-1000", &power(9, 1_000), &power(10, 1_000));
}
