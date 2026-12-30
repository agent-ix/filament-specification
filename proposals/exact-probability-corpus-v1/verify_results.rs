use ix_trace_rs::trace;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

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

fn manifest_row<'a>(manifest: &'a Value, id: &str) -> &'a Value {
    manifest["rows"]
        .as_array()
        .expect("manifest rows are an array")
        .iter()
        .find(|row| row["id"] == id)
        .expect("manifest row is present")
}

fn assert_tool_run(
    row: &Value,
    tool: &str,
    version: &str,
    tolerance: &str,
    command: &str,
    reported_result: &str,
    output_file: &str,
) {
    let run = row["runs"]
        .as_array()
        .expect("run records are an array")
        .iter()
        .find(|run| run["tool"] == tool)
        .expect("tool run is present");
    assert_eq!(run["status"], "recorded");
    assert_eq!(run["version"], version);
    assert_eq!(run["configured_tolerance"], tolerance);
    assert_eq!(run["command"], command);
    assert_eq!(run["reported_result"], reported_result);
    assert_eq!(run["output_file"], output_file);
}

fn assert_manifest_row(
    manifest: &Value,
    id: &str,
    model: &str,
    property_file: &str,
    source: [&str; 5],
    oracle: Value,
    storm_command: &str,
    prism_command: &str,
) {
    let row = manifest_row(manifest, id);
    assert_eq!(row["model"], model);
    assert_eq!(row["property_file"], property_file);
    assert_eq!(
        row["source"],
        serde_json::json!({
            "repository": source[0],
            "revision": source[1],
            "path": source[2],
            "test": source[3],
            "fixture": source[4],
        })
    );
    assert_eq!(row["oracle"], oracle);
    let storm_output = format!("results/{id}-storm-2.0.0.log");
    let prism_output = format!("results/{id}-prism-4.12.log");
    assert_tool_run(
        row,
        "storm",
        "2.0.0",
        "exact rationals; --precision 1e-6; --tolerance 1e-9",
        storm_command,
        match id {
            "deliver-min" => "24/25 (exact)",
            "deliver-max" => "99/100 (exact)",
            "deliver-even" => "391/400 (exact)",
            "nofault-1000" => "(9999999/10000000)^1000 (exact)",
            "seeded-sparse-1000" => "(9/10)^1000 (exact)",
            _ => panic!("unexpected corpus row {id}"),
        },
        &storm_output,
    );
    assert_tool_run(
        row,
        "prism",
        "4.12",
        "exact mode; -epsilon 1e-6",
        prism_command,
        match id {
            "deliver-min" => "24/25 (exact)",
            "deliver-max" => "99/100 (exact)",
            "deliver-even" => "391/400 (exact)",
            "nofault-1000" => "(9999999/10000000)^1000 (exact)",
            "seeded-sparse-1000" => "(9/10)^1000 (exact)",
            _ => panic!("unexpected corpus row {id}"),
        },
        &prism_output,
    );
}

#[test]
#[trace("FR-842-AC-5")]
fn every_manifest_model_and_property_input_is_retained() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = repository.join("proposals/exact-probability-corpus-v1");
    let schema: Value =
        serde_json::from_slice(&fs::read(root.join("schema.json")).expect("read corpus schema"))
            .expect("corpus schema is JSON");
    let manifest: Value = serde_json::from_slice(
        &fs::read(root.join("manifest.json")).expect("read corpus manifest"),
    )
    .expect("corpus manifest is JSON");
    let validator = jsonschema::validator_for(&schema).expect("corpus schema is valid");
    validator
        .validate(&manifest)
        .expect("manifest satisfies the corpus schema");
    let mut valid_censored = manifest.clone();
    let censored_run = &mut valid_censored["rows"][0]["runs"][0];
    censored_run["status"] = serde_json::json!("censored");
    censored_run["censor_reason"] = serde_json::json!("Storm unavailable on this test host");
    for field in [
        "version",
        "configured_tolerance",
        "command",
        "reported_result",
        "output_file",
    ] {
        censored_run.as_object_mut().unwrap().remove(field);
    }
    validator
        .validate(&valid_censored)
        .expect("a tool-specific censored run is valid");
    let mut censored_with_output = valid_censored.clone();
    censored_with_output["rows"][0]["runs"][0]["output_file"] =
        serde_json::json!("results/deliver-min-storm-2.0.0.log");
    assert!(
        validator.validate(&censored_with_output).is_err(),
        "a censored run cannot retain result fields"
    );
    let mut referenced = Vec::new();
    for row in manifest["rows"].as_array().expect("rows are an array") {
        referenced.push(row["model"].as_str().expect("model path is a string"));
        referenced.push(
            row["property_file"]
                .as_str()
                .expect("property path is a string"),
        );
        for run in row["runs"].as_array().expect("runs are an array") {
            if run["status"] == "recorded" {
                referenced.push(
                    run["output_file"]
                        .as_str()
                        .expect("recorded result path is a string"),
                );
            }
        }
    }
    for relative in referenced {
        let relative_path = Path::new(relative);
        assert!(
            relative_path
                .components()
                .all(|part| matches!(part, std::path::Component::Normal(_))),
            "unsafe corpus path {relative}"
        );
        assert!(root.join(relative_path).is_file(), "missing {relative}");
    }

    let checksums = fs::read_to_string(root.join("SHA256SUMS")).expect("read corpus digests");
    let mut checksum_paths = Vec::new();
    for line in checksums.lines() {
        let (expected, relative) = line.split_once("  ").expect("checksum row has two fields");
        let relative_path = Path::new(relative);
        assert!(
            relative_path
                .components()
                .all(|part| matches!(part, std::path::Component::Normal(_))),
            "unsafe checksum path {relative}"
        );
        checksum_paths.push(relative);
        let actual = Sha256::digest(
            fs::read(repository.join(relative_path)).expect("read checksummed corpus file"),
        );
        assert_eq!(
            format!("{actual:x}"),
            expected,
            "digest mismatch for {relative}"
        );
    }
    assert!(
        checksum_paths
            .contains(&"proposals/exact-probability-corpus-v1/models/seeded-sparse-1000.prism")
    );

    assert_manifest_row(
        &manifest,
        "deliver-min",
        "models/deliver.prism",
        "models/deliver-min.props",
        [
            "agent-ix/filament-spec-language",
            "d599d92706c49899352670164e1f07b1d8895c9b",
            "fsl-command/tests/it/cli_contract/analyze.rs",
            "exact_probability_deliver_scheduler_extrema_match_the_field",
            "deliver_scheduler_bounds_case; minimum scheduler choice",
        ],
        serde_json::json!({"rational": {"numerator": "24", "denominator": "25"}}),
        "storm --prism models/deliver.prism --prop 'Pmin=? [ F \"delivered\" ]' --exact rationals --precision 1e-6 --tolerance 1e-9",
        "prism models/deliver.prism models/deliver-min.props -exact -epsilon 1e-6",
    );
    assert_manifest_row(
        &manifest,
        "deliver-max",
        "models/deliver.prism",
        "models/deliver-max.props",
        [
            "agent-ix/filament-spec-language",
            "d599d92706c49899352670164e1f07b1d8895c9b",
            "fsl-command/tests/it/cli_contract/analyze.rs",
            "exact_probability_deliver_scheduler_extrema_match_the_field",
            "deliver_scheduler_bounds_case; maximum scheduler choice",
        ],
        serde_json::json!({"rational": {"numerator": "99", "denominator": "100"}}),
        "storm --prism models/deliver.prism --prop 'Pmax=? [ F \"delivered\" ]' --exact rationals --precision 1e-6 --tolerance 1e-9",
        "prism models/deliver.prism models/deliver-max.props -exact -epsilon 1e-6",
    );
    assert_manifest_row(
        &manifest,
        "deliver-even",
        "models/deliver-even.prism",
        "models/deliver-even.props",
        [
            "agent-ix/filament-spec-language",
            "d599d92706c49899352670164e1f07b1d8895c9b",
            "fsl-command/tests/it/cli_contract/analyze.rs",
            "exact_probability_observer_reports_subphases_without_changing_the_outcome",
            "finite_probability_case",
        ],
        serde_json::json!({"rational": {"numerator": "391", "denominator": "400"}}),
        "storm --prism models/deliver-even.prism --prop 'P=? [ F \"delivered\" ]' --exact rationals --precision 1e-6 --tolerance 1e-9",
        "prism models/deliver-even.prism models/deliver-even.props -exact -epsilon 1e-6",
    );
    assert_manifest_row(
        &manifest,
        "nofault-1000",
        "models/nofault-1000.prism",
        "models/nofault-1000.props",
        [
            "agent-ix/filament-spec-language",
            "d599d92706c49899352670164e1f07b1d8895c9b",
            "fsl-command/tests/it/cli_contract/analyze.rs",
            "exact_probability_observer_profiles_nofault_size_ladder",
            "no_fault_probability_case(1000)",
        ],
        serde_json::json!({"expression": "(9999999/10000000)^1000", "definition": "The product of the exact per-tick survival rational over exactly 1,000 independent transitions."}),
        "storm --prism models/nofault-1000.prism --prop 'P=? [ G \"healthy\" ]' --exact rationals --precision 1e-6 --tolerance 1e-9",
        "prism models/nofault-1000.prism models/nofault-1000.props -exact -epsilon 1e-6",
    );
    assert_manifest_row(
        &manifest,
        "seeded-sparse-1000",
        "models/seeded-sparse-1000.prism",
        "models/seeded-sparse-1000.props",
        [
            "agent-ix/filament-specification",
            "corpus-v1",
            "proposals/exact-probability-corpus-v1/generate_sparse.rs",
            "seeded_permutation_and_model_are_stable",
            "generated_model with the manifest seed",
        ],
        serde_json::json!({"expression": "(9/10)^1000", "definition": "The product of the exact advance probability on the unique route through the 1,000 transient states."}),
        "storm --prism models/seeded-sparse-1000.prism --prop 'P=? [ F \"target\" ]' --exact rationals --precision 1e-6 --tolerance 1e-9",
        "prism models/seeded-sparse-1000.prism models/seeded-sparse-1000.props -exact -epsilon 1e-6",
    );
}

fn check_row(root: &Path, row: &Value, numerator: &str, denominator: &str) {
    let expected = Rational {
        numerator: numerator.to_owned(),
        denominator: denominator.to_owned(),
    };
    for tool in ["storm", "prism"] {
        let run = row["runs"]
            .as_array()
            .expect("run records are an array")
            .iter()
            .find(|run| run["tool"] == tool && run["status"] == "recorded")
            .expect("recorded tool output exists");
        let path = root.join(
            run["output_file"]
                .as_str()
                .expect("recorded path is a string"),
        );
        let contents = fs::read_to_string(&path).expect("read retained tool output");
        if tool == "storm" {
            assert_eq!(contents.lines().next(), Some("Storm 2.0.0"));
        } else {
            assert!(contents.lines().any(|line| line == "Version: 4.12"));
        }
        let command = run["command"].as_str().expect("run command is a string");
        let expanded_command =
            command.replace("models/", "proposals/exact-probability-corpus-v1/models/");
        let expected_arguments = if tool == "storm" {
            expanded_command
                .strip_prefix("storm ")
                .expect("Storm command starts with its executable")
        } else {
            expanded_command.as_str()
        };
        let prefix = if tool == "storm" {
            "Command line arguments: "
        } else {
            "Command line: "
        };
        let recorded_arguments = contents
            .lines()
            .find_map(|line| line.strip_prefix(prefix))
            .expect("raw output records the command line");
        assert_eq!(recorded_arguments, expected_arguments);
        assert_eq!(parse_reported_result(&path), expected, "{}", path.display());
    }
}

#[test]
#[trace("FR-842-AC-4")]
fn exact_tool_results_match_every_rational_oracle() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = repository.join("proposals/exact-probability-corpus-v1");
    let manifest: Value = serde_json::from_slice(
        &fs::read(root.join("manifest.json")).expect("read corpus manifest"),
    )
    .expect("corpus manifest is JSON");
    check_row(&root, manifest_row(&manifest, "deliver-min"), "24", "25");
    check_row(&root, manifest_row(&manifest, "deliver-max"), "99", "100");
    check_row(&root, manifest_row(&manifest, "deliver-even"), "391", "400");
    check_row(
        &root,
        manifest_row(&manifest, "nofault-1000"),
        &power(9_999_999, 1_000),
        &power(10_000_000, 1_000),
    );
    check_row(
        &root,
        manifest_row(&manifest, "seeded-sparse-1000"),
        &power(9, 1_000),
        &power(10, 1_000),
    );
}
