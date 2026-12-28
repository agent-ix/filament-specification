// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! FR-336's closed conformance-corpus v1 structural contract.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use filament_verification_contracts::jcs_canonicalize;
use ix_trace_rs::trace;
use serde_json::{Value, json};

#[path = "support/command_routes.rs"]
mod command_routes;
#[path = "support/operand_slots.rs"]
mod operand_slots;

const SCHEMA: &str = include_str!("../proposals/conformance-corpus-v1/schema.json");
const FIXTURE: &str = include_str!("../proposals/conformance-corpus-v1/fixtures/complete-v1.json");
const CHECKED_PACKAGE_SCHEMA: &str = include_str!("../proposals/checked-package-v2/schema.json");
const BACKEND_EXPORT_PACKAGE: &str = include_str!(
    "../proposals/conformance-corpus-v1/fixtures/inputs/backend-export/package.json"
);
const BACKEND_FIDELITY_PACKAGE: &str = include_str!(
    "../proposals/conformance-corpus-v1/fixtures/inputs/backend-fidelity/package.json"
);
const PROTOCOL_019_POSITIVE_PACKAGE: &str = include_str!(
    "../proposals/conformance-corpus-v1/fixtures/inputs/V1-PROT-019-positive/package/handoff/checked-package.json"
);
const PROTOCOL_019_ADVERSE_PACKAGE: &str = include_str!(
    "../proposals/conformance-corpus-v1/fixtures/inputs/V1-PROT-019-adverse/package/handoff/checked-package.json"
);
const V1_CAPABILITY_INVENTORY: &str = include_str!("../docs/v1-capability-inventory.md");

/// A published file in index view: the replay request's embedded package
/// names operands by operand slots, and its document-held ids by index
/// segments, so the oracles compare them in one form (FR-322).
fn parsed(text: &str) -> Value {
    operand_slots::index_view(&serde_json::from_str(text).expect("authored JSON is valid"))
}

fn definition_validator(schema: &Value, name: &str) -> jsonschema::Validator {
    let wrapper = json!({
        "$schema": schema["$schema"],
        "$defs": schema["$defs"],
        "$ref": format!("#/$defs/{name}"),
    });
    compile(&wrapper)
}

/// A corpus node id is the checked-package `NodeId` (FR-336, FR-322 "Operand
/// index segments"), so the corpus schema compiles against that schema.
fn compile(schema: &Value) -> jsonschema::Validator {
    let registry = jsonschema::Registry::new()
        .add(
            "urn:filament:checked-package:v2",
            parsed(CHECKED_PACKAGE_SCHEMA),
        )
        .expect("checked-package schema registers")
        .prepare()
        .expect("registry prepares");
    jsonschema::options()
        .with_registry(&registry)
        .build(schema)
        .expect("schema compiles")
}

fn v1_capabilities(prefix: &str) -> Vec<String> {
    V1_CAPABILITY_INVENTORY
        .lines()
        .filter_map(|line| {
            let id = line.strip_prefix("| ")?.split('|').next()?.trim();
            id.starts_with(prefix).then(|| id.to_owned())
        })
        .collect()
}

fn protocol_adverse_class<'a>(capability: &str, readme: &'a str) -> Option<&'a str> {
    let section = readme
        .split("## Decided recording-obligation wires")
        .nth(1)
        .expect("recording-obligation decisions table exists");
    let row = section
        .lines()
        .find(|line| line.starts_with(&format!("| {capability} |")));
    let row = row?;
    match row.split('|').nth(2).map(str::trim) {
        Some("`refusal`") => Some("refusal"),
        Some("`incomplete`") => Some("incomplete"),
        Some("`just-outside`") => Some("just-outside"),
        other => panic!("{capability} has unsupported README adverse class {other:?}"),
    }
}

const RECORDING_PROTOCOL_ADVERSE_CLASSES: [&str; 3] = ["refusal", "incomplete", "just-outside"];

const WRONG_WIRE_ID: &str = "V1-TOOL-002-refusal-prove-wrong-wire";

fn v1_evidenced_tool_capabilities() -> [&'static str; 6] {
    [
        "V1-PROT-019",
        "V1-PROT-020",
        "V1-PROT-021",
        "V1-TOOL-002",
        "V1-TOOL-004",
        "V1-TOOL-010",
    ]
}

/// FR-833-AC-21: `prove` given a request document of another format refuses
/// before dispatch with the input-admission code, `invalid-request`, exit 20.
/// The refusal names `/format` and the one format `prove` reads, and carries
/// no cause and no locus, so the vector is the complete CLI outcome document.
#[test]
#[trace("FR-833-AC-21")]
fn prove_wrong_wire_vector_is_the_invalid_request_outcome() {
    let corpus = parsed(FIXTURE);
    let vector = corpus["vectors"]
        .as_array()
        .expect("vectors are an array")
        .iter()
        .find(|vector| vector["id"] == WRONG_WIRE_ID)
        .expect("wrong-wire vector exists");
    assert_eq!(vector["class"], "refusal");
    assert_eq!(vector["subject"]["operation"], "prove");
    let expected = &vector["expected"];
    assert_eq!(expected["disposition"], "value");
    let value = &expected["value"];
    assert_eq!(value["format"], "filament-outcome/1");
    assert_eq!(value["operation"], "prove");
    assert_eq!(value["category"], "refusal");
    let diagnostics = value["diagnostics"].as_array().expect("diagnostics");
    assert_eq!(diagnostics.len(), 1);
    let diagnostic = &diagnostics[0];
    assert_eq!(diagnostic["code"], "invalid-request");
    assert!(diagnostic["cause"].is_null());
    assert!(diagnostic["locus"].is_null());
    assert_eq!(
        diagnostic["details"],
        json!({"path": "/format", "accepted": ["native-prove/1"]})
    );
    assert_eq!(
        diagnostic["message"],
        "invalid request: format native-analyze/1 is not read by prove; prove reads native-prove/1"
    );
}

/// Each evidenced tool capability has a positive and README-decided adverse case.
/// `V1-TOOL-010-refusal-generate-empty-items` compares the complete CLI
/// outcome document because FR-834 defines the request refusal but no
/// diagnostic cause or source locus.
#[test]
#[trace("FR-336-AC-1", "FR-059-AC-11")]
fn evidenced_tool_capability_vectors_have_positive_and_adverse_cases() {
    let corpus = parsed(FIXTURE);
    let vectors = corpus["vectors"].as_array().expect("vectors are an array");
    let primary = corpus["coverage"]["primary"]
        .as_array()
        .expect("primary coverage is an array");
    let fixture_root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("proposals/conformance-corpus-v1/fixtures");
    let readme = include_str!("../proposals/conformance-corpus-v1/README.md");

    let tool_rollup = corpus["coverage"]["consumer_rollups"]
        .as_array()
        .expect("consumer rollups are an array")
        .iter()
        .find(|entry| entry["consumer_type"] == "tool")
        .expect("tool consumer rollup exists");
    let rollup_ids: Vec<_> = tool_rollup["capability_ids"]
        .as_array()
        .expect("tool rollup capabilities are an array")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(
        rollup_ids,
        [
            "V1-BACK-001",
            "V1-BACK-002",
            "V1-BACK-014",
            "V1-BACK-015",
            "V1-BACK-016",
            "V1-EVID-001",
            "V1-EVID-003",
            "V1-EVID-004",
            "V1-EVID-006",
            "V1-EVID-007",
            "V1-EVID-008",
            "V1-EVID-009",
            "V1-PROT-003",
            "V1-PROT-014",
            "V1-PROT-019",
            "V1-PROT-020",
            "V1-PROT-021",
            "V1-PROT-027",
            "V1-PROT-028",
            "V1-TOOL-001",
            "V1-TOOL-002",
            "V1-TOOL-003",
            "V1-TOOL-004",
            "V1-TOOL-005",
            "V1-TOOL-006",
            "V1-TOOL-007",
            "V1-TOOL-008",
            "V1-TOOL-010",
            "V1-TOOL-011",
            "V1-TOOL-012"
        ],
        "tool rollup lists all primary tool-facing capabilities"
    );

    for capability in v1_evidenced_tool_capabilities() {
        let adverse_class = protocol_adverse_class(capability, readme).unwrap_or("refusal");
        let route_count = if ["V1-PROT-019", "V1-PROT-020", "V1-PROT-021"].contains(&capability) {
            2
        } else {
            1
        };
        assert_eq!(
            primary
                .iter()
                .filter(|entry| entry["capability_id"] == capability)
                .count(),
            1,
            "{capability} has one primary coverage row"
        );
        assert!(rollup_ids.contains(&capability));

        let cases: Vec<_> = vectors
            .iter()
            .filter(|vector| vector["capability_id"] == capability)
            .collect();
        for class in ["positive", "refusal", "incomplete", "just-outside"] {
            assert_eq!(
                cases
                    .iter()
                    .filter(|vector| vector["class"] == class)
                    .count(),
                route_count * usize::from(class == "positive" || class == adverse_class),
                "{capability} vector count for {class}"
            );
        }

        for vector in cases {
            assert_eq!(vector["subject"]["consumer_type"], "tool");
            let files = vector["input"]["files"]
                .as_array()
                .expect("tool vector inputs are an array");
            assert!(!files.is_empty());
            for file in files {
                let relative = file["path"].as_str().expect("input path is a string");
                assert!(relative.starts_with("inputs/"));
                assert!(fixture_root.join(relative).is_file(), "{relative} exists");
            }
            if vector["class"] == "refusal" {
                if ["V1-PROT-019", "V1-PROT-021"].contains(&capability) {
                    assert_eq!(vector["expected"]["disposition"], "value");
                    assert!(vector["expected"]["value"]["items"].is_array());
                    continue;
                }
                if vector["id"] == "V1-TOOL-010-refusal-generate-empty-items" {
                    let value = &vector["expected"]["value"];
                    assert_eq!(vector["expected"]["disposition"], "value");
                    assert_eq!(value["category"], "refusal");
                    assert_eq!(value["operation"], "generate");
                    assert_eq!(value["diagnostics"][0]["code"], "invalid-request");
                    continue;
                }
                if vector["id"] == WRONG_WIRE_ID {
                    // Checked in `prove_wrong_wire_vector_is_the_invalid_request_outcome`.
                    continue;
                }
                assert!(vector["expected"]["code"].as_str().is_some());
                assert!(vector["expected"]["cause"].as_str().is_some());
                let locus = &vector["expected"]["details"]["locus"];
                assert!(locus.is_object(), "{} has a vector locus", vector["id"]);
                assert!(matches!(
                    locus["kind"].as_str(),
                    Some("region" | "invocation")
                ));
            }
            if vector["class"] == "incomplete" {
                let outcome = &vector["expected"]["value"];
                assert_eq!(outcome["category"], "incomplete");
                assert_eq!(
                    outcome["items"][0]["record"]["cause"],
                    json!({
                        "kind": "limit-reached",
                        "limit": "max_compensation_definitions",
                        "setting": "conformance.max_compensation_definitions",
                        "value": 1
                    })
                );
            }
        }
    }
}

/// Published recording vectors and their prepared producer records resolve to
/// one portable fixture tree; prepared oracle sidecars stay separate.
#[test]
#[trace("FR-336-AC-1")]
fn prepared_recording_receipts_reuse_portable_corpus_inputs() {
    let prepared: Value = serde_json::from_str(include_str!(
        "../proposals/conformance-corpus-v1/drafts/recording/prepared/corpus.json"
    ))
    .expect("prepared corpus JSON");
    let index: Value = serde_json::from_str(include_str!(
        "../proposals/conformance-corpus-v1/drafts/recording/prepared/index.json"
    ))
    .expect("prepared index JSON");
    let prepared_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("proposals/conformance-corpus-v1/drafts/recording/prepared");
    let fixture_inputs = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("proposals/conformance-corpus-v1/fixtures/inputs");
    let vectors = prepared["vectors"].as_array().expect("prepared vectors");

    for id in [
        "V1-PROT-019-positive-source",
        "V1-PROT-019-positive-package",
        "V1-PROT-019-adverse-source",
        "V1-PROT-019-adverse-package",
        "V1-PROT-020-equal-replay-source",
        "V1-PROT-020-equal-replay-package",
        "V1-PROT-020-definitions-one-over-source",
        "V1-PROT-020-definitions-one-over-package",
        "V1-PROT-021-retained-retry-labels-source",
        "V1-PROT-021-retained-retry-labels-package",
        "V1-PROT-021-third-distinct-attempt-source",
        "V1-PROT-021-third-distinct-attempt-package",
    ] {
        let vector = vectors
            .iter()
            .find(|vector| vector["id"] == id)
            .unwrap_or_else(|| panic!("{id} prepared vector exists"));
        for file in vector["input"]["files"]
            .as_array()
            .expect("prepared input files")
        {
            let path = Path::new(file["path"].as_str().expect("input path"));
            let fixture_relative = path
                .strip_prefix("../../../fixtures/inputs")
                .unwrap_or_else(|_| panic!("{id} input resolves through shared fixtures"));
            let resolved = prepared_root.join(path);
            let published = fixture_inputs.join(fixture_relative);
            assert!(resolved.is_file(), "{id} input {path:?} exists");
            assert_eq!(
                resolved.canonicalize().expect("prepared input resolves"),
                published.canonicalize().expect("published fixture exists"),
                "{id} resolves to the corpus-owned input"
            );
        }
    }

    for case in [
        "V1-PROT-019-positive",
        "V1-PROT-019-adverse",
        "V1-PROT-020-equal-replay",
        "V1-PROT-020-definitions-one-over",
        "V1-PROT-021-retained-retry-labels",
        "V1-PROT-021-third-distinct-attempt",
    ] {
        assert!(
            !prepared_root.join(format!("inputs/{case}")).exists(),
            "{case} has no copied prepared input tree"
        );
    }

    for (case_id, route_name) in [
        ("V1-PROT-019-positive", "source"),
        ("V1-PROT-019-positive", "package"),
        ("V1-PROT-019-adverse", "source"),
        ("V1-PROT-019-adverse", "package"),
        ("V1-PROT-020-equal-replay", "source"),
        ("V1-PROT-020-equal-replay", "package"),
        ("V1-PROT-020-definitions-one-over", "source"),
        ("V1-PROT-020-definitions-one-over", "package"),
        ("V1-PROT-021-retained-retry-labels", "source"),
        ("V1-PROT-021-retained-retry-labels", "package"),
        ("V1-PROT-021-third-distinct-attempt", "source"),
        ("V1-PROT-021-third-distinct-attempt", "package"),
    ] {
        let case = index["cases"]
            .as_array()
            .expect("prepared case index")
            .iter()
            .find(|case| case["case_id"] == case_id)
            .unwrap_or_else(|| panic!("{case_id} index record exists"));
        let route = &case["routes"][route_name];
        for field in ["request", "recording"] {
            let path = Path::new(route[field].as_str().expect("route path"));
            let fixture_relative = path
                .strip_prefix("../../../fixtures/inputs")
                .unwrap_or_else(|_| panic!("{case_id}/{route_name} {field} uses shared fixtures"));
            let resolved = prepared_root.join(path);
            let published = fixture_inputs.join(fixture_relative);
            assert!(resolved.is_file(), "{case_id}/{route_name} {field} exists");
            assert_eq!(
                resolved.canonicalize().expect("index route resolves"),
                published.canonicalize().expect("published fixture exists")
            );
        }
        let oracle_path = Path::new(
            route["independent_oracle"]
                .as_str()
                .expect("independent oracle path"),
        );
        assert!(oracle_path.starts_with("oracles"));
        assert!(
            prepared_root.join(oracle_path).is_file(),
            "{case_id}/{route_name} oracle sidecar exists"
        );
    }
}

/// Authored Section 7 pairs have exact primary and consumer rollups.
/// Presence in this structural rollup is not an execution or policy exemption.
#[test]
#[trace("FR-336-AC-1")]
fn grounded_backend_capabilities_have_positive_and_refusal_vectors() {
    let corpus = parsed(FIXTURE);
    let vectors = corpus["vectors"].as_array().expect("vectors are an array");
    let primary = corpus["coverage"]["primary"]
        .as_array()
        .expect("primary coverage is an array");
    let fixture_root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("proposals/conformance-corpus-v1/fixtures");
    let capabilities = ["V1-BACK-025"];

    let primary_back: Vec<_> = primary
        .iter()
        .filter_map(|entry| entry["capability_id"].as_str())
        .filter(|id| id.starts_with("V1-BACK-"))
        .collect();
    assert_eq!(
        primary_back,
        [
            "V1-BACK-001",
            "V1-BACK-002",
            "V1-BACK-004",
            "V1-BACK-010",
            "V1-BACK-011",
            "V1-BACK-014",
            "V1-BACK-015",
            "V1-BACK-016",
            "V1-BACK-021",
            "V1-BACK-025",
        ]
    );

    let language_rollup = corpus["coverage"]["consumer_rollups"]
        .as_array()
        .expect("consumer rollups are an array")
        .iter()
        .find(|entry| entry["consumer_type"] == "language")
        .expect("language rollup exists");
    let rollup_back: Vec<_> = language_rollup["capability_ids"]
        .as_array()
        .expect("language rollup ids are an array")
        .iter()
        .filter_map(Value::as_str)
        .filter(|id| id.starts_with("V1-BACK-"))
        .collect();
    assert_eq!(
        rollup_back,
        ["V1-BACK-010", "V1-BACK-011", "V1-BACK-021", "V1-BACK-025"]
    );

    for capability in capabilities {
        let cases: Vec<_> = vectors
            .iter()
            .filter(|vector| vector["capability_id"] == capability)
            .collect();
        for class in ["positive", "refusal"] {
            assert_eq!(
                cases
                    .iter()
                    .filter(|vector| vector["class"] == class)
                    .count(),
                1,
                "{capability} has one {class} vector"
            );
        }
        for vector in cases {
            assert_eq!(vector["subject"]["consumer_type"], "language");
            for file in vector["input"]["files"]
                .as_array()
                .expect("vector files are an array")
            {
                let relative = file["path"].as_str().expect("input path is a string");
                assert!(relative.starts_with("inputs/"));
                assert!(fixture_root.join(relative).is_file(), "{relative} exists");
            }
            if vector["class"] == "refusal" {
                assert_eq!(vector["expected"]["disposition"], "refusal");
                for member in ["code", "cause"] {
                    assert!(
                        vector["expected"][member]
                            .as_str()
                            .is_some_and(|value| !value.is_empty())
                    );
                }
                assert!(vector["expected"]["details"]["locus"].is_object());
            }
            if capability == "V1-BACK-025" && vector["class"] == "positive" {
                assert_eq!(vector["expected"]["disposition"], "value");
                assert_eq!(
                    vector["expected"]["value"]["export"]["mapping_profile_id"],
                    "filament.output.tla2/v1"
                );
            }
        }
    }
}

/// Each source capability has positive and refusal cases, and its source,
/// model, and operation inputs name checked-in fixtures.
#[test]
#[trace("FR-336-AC-1")]
fn source_capability_vectors_cover_each_v1_src_capability() {
    let corpus = parsed(FIXTURE);
    let vectors = corpus["vectors"].as_array().expect("vectors are an array");
    let primary = corpus["coverage"]["primary"]
        .as_array()
        .expect("primary coverage is an array");
    let fixture_root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("proposals/conformance-corpus-v1/fixtures");
    let capabilities = v1_capabilities("V1-SRC-");
    assert!(
        !capabilities.is_empty(),
        "inventory has source capabilities"
    );

    let primary_source_capabilities: Vec<_> = primary
        .iter()
        .filter_map(|entry| entry["capability_id"].as_str())
        .filter(|id| id.starts_with("V1-SRC-"))
        .collect();
    assert_eq!(
        primary_source_capabilities,
        capabilities.iter().map(String::as_str).collect::<Vec<_>>(),
        "source primary coverage follows the canonical inventory in order"
    );
    let language_rollups: Vec<_> = corpus["coverage"]["consumer_rollups"]
        .as_array()
        .expect("consumer rollups are an array")
        .iter()
        .filter(|entry| entry["consumer_type"] == "language")
        .collect();
    assert_eq!(
        language_rollups.len(),
        1,
        "one language coverage rollup exists"
    );
    let rollup_capabilities: Vec<_> = language_rollups[0]["capability_ids"]
        .as_array()
        .expect("language rollup capabilities are an array")
        .iter()
        .filter_map(Value::as_str)
        .filter(|id| id.starts_with("V1-SRC-"))
        .collect();
    assert_eq!(
        rollup_capabilities,
        capabilities.iter().map(String::as_str).collect::<Vec<_>>(),
        "language consumer rollup follows the canonical inventory in order"
    );

    for capability in capabilities {
        assert_eq!(
            primary
                .iter()
                .filter(|entry| entry["capability_id"] == capability)
                .count(),
            1,
            "{capability} has exactly one primary coverage row"
        );

        let cases: Vec<_> = vectors
            .iter()
            .filter(|vector| vector["capability_id"] == capability)
            .collect();
        for class in ["positive", "refusal"] {
            assert_eq!(
                cases
                    .iter()
                    .filter(|vector| vector["class"] == class)
                    .count(),
                1,
                "{capability} has exactly one {class} vector"
            );
        }

        for vector in cases {
            assert_eq!(vector["subject"]["consumer_type"], "language");
            assert_eq!(vector["subject"]["operation"], "compile");
            let files = vector["input"]["files"]
                .as_array()
                .expect("source vector files are an array");
            assert!(!files.is_empty(), "{} has source input", vector["id"]);
            assert_eq!(
                files.iter().filter(|file| file["kind"] == "source").count(),
                1,
                "{} has exactly one source file",
                vector["id"]
            );
            for file in files {
                let kind = file["kind"].as_str().expect("input kind is a string");
                assert!(matches!(kind, "source" | "model" | "input"));
                let relative = file["path"]
                    .as_str()
                    .expect("source input path is a string");
                assert!(relative.starts_with("inputs/"));
                match kind {
                    "source" => assert!(relative.ends_with(".native")),
                    "model" => assert!(relative.ends_with(".semantic-ir.json")),
                    "input" => assert!(relative.ends_with(".json")),
                    _ => unreachable!(),
                }
                let path = fixture_root.join(relative);
                assert!(
                    path.is_file(),
                    "{} input exists at {}",
                    vector["id"],
                    path.display()
                );
            }

            if vector["id"] == "V1-SRC-013-positive" {
                let source_path = fixture_root.join("inputs/src-013-positive.native");
                let source = std::fs::read_to_string(source_path).expect("SRC-013 source exists");
                for fragment in [
                    "edition \"1-draft\"",
                    "filament.value.complete/v1",
                    "filament.state.core/v1",
                    "filament.state.graph/v1",
                    "function discovered",
                    "invariant Discovered",
                ] {
                    assert!(source.contains(fragment), "SRC-013 exercises {fragment}");
                }
                let applicability = primary
                    .iter()
                    .find(|entry| entry["capability_id"] == "V1-SRC-013")
                    .expect("SRC-013 has a primary row")
                    .get("applicability")
                    .expect("SRC-013 primary row declares applicability");
                assert_eq!(applicability["consumer_types"], json!(["language"]));
                assert_eq!(
                    applicability["semantic_profiles"],
                    json!([
                        "filament.value.complete/v1",
                        "filament.state.core/v1",
                        "filament.state.graph/v1"
                    ]),
                    "SRC-013 records its exact profile bundle"
                );
                let report = vector["expected"]["value"]["capability_report"]
                    .as_array()
                    .expect("SRC-013 records the discovered capability report");
                assert_eq!(
                    report.as_slice(),
                    &[json!({
                        "disposition": "available",
                        "feature": "filament.value.complete/v1"
                    })],
                    "SRC-013 records the exact compiler capability report"
                );
                let value = &vector["expected"]["value"];
                assert_eq!(
                    value["lock"]["edition"]["definition"]["identity"],
                    "ix:native"
                );
                let definition_selections = value["lock"]["definition_selections"]
                    .as_array()
                    .expect("SRC-013 records exact definition selections");
                for profile in [
                    "filament.value.complete/v1",
                    "filament.state.core/v1",
                    "filament.state.graph/v1",
                ] {
                    assert!(
                        definition_selections
                            .iter()
                            .any(|selection| selection["identity"] == profile),
                        "SRC-013 discovers profile {profile}"
                    );
                }
                let nodes = value["semantic_graph"]["nodes"]
                    .as_array()
                    .expect("SRC-013 records declaration-family nodes");
                for node_tag in ["function", "state", "claim", "model"] {
                    assert!(
                        nodes.iter().any(|node| node["node_tag"] == node_tag),
                        "SRC-013 discovers the {node_tag} declaration family"
                    );
                }
            }

            if vector["id"] == "V1-SRC-014-positive" {
                let source_path = fixture_root.join("inputs/src-014-positive.native");
                let source = std::fs::read_to_string(source_path).expect("SRC-014 source exists");
                assert!(
                    source.contains("retention Audit {"),
                    "SRC-014 exercises an explicit extension form"
                );
                assert!(
                    files.iter().any(|file| file["kind"] == "input"),
                    "SRC-014 names its selected extension definition inputs"
                );
                let nodes = vector["expected"]["value"]["semantic_graph"]["nodes"]
                    .as_array()
                    .expect("SRC-014 records its typed extension node");
                assert!(
                    nodes.iter().any(|node| {
                        node["node_tag"] == "extension"
                            && node["semantic_form"] == "extension_form"
                            && node["body"]["definition"]["identity"] == "ext.retention"
                    }),
                    "SRC-014's explicit extension form resolves through its selected definition"
                );
            }

            if vector["id"] == "V1-SRC-016-positive" {
                assert_eq!(
                    vector["expected"]["disposition"], "value",
                    "SRC-016 positive exercises a valid extension definition"
                );
                assert!(
                    files.iter().any(|file| file["kind"] == "input"),
                    "SRC-016 positive names the extension definition inputs"
                );
                assert!(
                    vector["expected"]["value"]["lock"]["definition_selections"]
                        .as_array()
                        .expect("SRC-016 records definition selections")
                        .iter()
                        .any(|selection| selection["identity"] == "ext.retention"),
                    "SRC-016 selects the valid extension definition"
                );
            }

            if vector["class"] == "refusal" {
                assert_eq!(vector["expected"]["disposition"], "refusal");
                for member in ["code", "cause"] {
                    assert!(
                        vector["expected"][member]
                            .as_str()
                            .is_some_and(|value| !value.is_empty()),
                        "{} refusal has a nonempty {member}",
                        vector["id"]
                    );
                }
                assert!(
                    vector["expected"]["details"]["locus"].is_object(),
                    "{} refusal records its expected locus",
                    vector["id"]
                );
                if vector["capability_id"] == "V1-SRC-016" {
                    assert_eq!(vector["expected"]["code"], "invalid_package");
                    assert_eq!(vector["expected"]["cause"], "missing-member");
                    let locus = &vector["expected"]["details"]["locus"];
                    assert_eq!(locus["kind"], "input");
                    assert_eq!(locus["operand"], "inputs/src-016-refusal-compile.json");
                    assert_eq!(locus["member"], "retention-definition-missing-member.json");
                    assert_eq!(locus["pointer"], "/typed_node_schema");
                }
            }
        }
    }
}

#[test]
#[trace("FR-336-AC-1")]
fn type_capability_vectors_cover_each_v1_type_capability() {
    assert_capability_vectors_cover_inventory("V1-TYPE-", 34);
}

#[test]
#[trace("FR-336-AC-1")]
fn expression_vectors_cover_grounded_inventory() {
    assert_capability_vectors_cover_inventory("V1-EXPR-", 29);
}

/// The number of source libraries an analyze vector's request file lists;
/// each is a separate `source` input beside the program.
fn request_library_count(root: &Path, files: &[Value]) -> usize {
    files
        .iter()
        .filter(|file| file["kind"] == "input")
        .filter_map(|file| {
            let path = root.join(file["path"].as_str().expect("input path"));
            let text = std::fs::read_to_string(path).ok()?;
            let request: Value = serde_json::from_str(&text).ok()?;
            Some(
                request["request"]["libraries"]
                    .as_array()
                    .map_or(0, Vec::len),
            )
        })
        .sum()
}

/// V1-EXPR-029 and V1-PROT-029 are the complete `fsl analyze` outcomes of
/// one shared-subject composition context: the acyclic `SysAGRely` proves
/// with its rely discharged by the peer's own guarantee slot, `SysAbsent`
/// refutes with an `absent` interface mismatch naming the peer and its
/// clause, and the mutual-rely `SysCycleAG` stays `unsupported` while its
/// independent sibling keeps its own proof.
#[test]
#[trace(
    "FR-336-AC-1",
    "FR-348-AC-1",
    "FR-348-AC-2",
    "FR-176-AC-1",
    "FR-176-AC-3",
    "FR-176-AC-8",
    "FR-521-AC-2"
)]
fn composition_vectors_carry_the_discharge_record_and_the_interface_mismatch() {
    let corpus = parsed(FIXTURE);
    let vectors = corpus["vectors"].as_array().expect("vectors");
    let outcome = |id: &str| {
        let vector = vectors
            .iter()
            .find(|vector| vector["id"] == id)
            .unwrap_or_else(|| panic!("{id} exists"));
        assert_eq!(vector["subject"]["operation"], "analyze", "{id}");
        assert_eq!(vector["expected"]["disposition"], "value", "{id}");
        vector["expected"]["value"].clone()
    };

    for id in ["V1-EXPR-029-positive", "V1-PROT-029-positive"] {
        let outcome = outcome(id);
        assert_eq!(outcome["category"], "success", "{id}");
        let items = outcome["items"].as_array().expect("items");
        let composition = &items[0];
        assert_eq!(composition["claim_name"], "SysAGRely", "{id}");
        assert_eq!(
            composition["axes"],
            json!({
                "activation": "active", "execution": "completed",
                "truth": "true", "settlement": "decisive-witness",
            }),
            "{id}: a composition is proved by its discharged premise witnesses"
        );
        let record = &composition["record"];
        assert_eq!(record["result"], "proved", "{id}");
        assert_eq!(record["backend"], "fsl-composition", "{id}");
        assert_eq!(record["certification"], "uncertified", "{id}");
        let discharge = &composition["discharge"];
        assert_eq!(discharge["rule"], "assume-guarantee", "{id}");
        assert_eq!(discharge["order"], json!([0, 1]), "{id}");
        let entries: Vec<_> = discharge["discharges"]
            .as_array()
            .expect("discharges")
            .iter()
            .map(|entry| {
                json!([
                    entry["slot"],
                    entry["role"],
                    entry["by"],
                    entry["assumptions"]
                ])
            })
            .collect();
        assert_eq!(
            entries,
            [
                json!([0, "component-guarantee", {"slot": 0}, []]),
                json!([1, "component-guarantee", {"slot": 1}, [0]]),
                json!([2, "rely", {"slot": 0}, null]),
            ],
            "{id}: the rely is discharged by the peer's own guarantee slot"
        );
        let premises: Vec<_> = items[1..]
            .iter()
            .map(|item| (item["claim_name"].clone(), item["record"]["result"].clone()))
            .collect();
        assert_eq!(
            premises,
            [
                (json!("Bounded"), json!("proved")),
                (json!("Capped"), json!("proved"))
            ],
            "{id}: both premises run in the same analysis"
        );
    }

    let refuted = outcome("V1-EXPR-029-refusal");
    assert_eq!(refuted["category"], "violation");
    let composition = &refuted["items"][0];
    assert_eq!(composition["claim_name"], "SysAbsent");
    assert_eq!(composition["record"]["result"], "refuted");
    assert_eq!(composition["axes"]["settlement"], "decisive-counterexample");
    let mismatch = &composition["counterexample"]["counterexample"];
    assert_eq!(mismatch["type"], "interface-mismatch");
    assert_eq!(mismatch["reason"], "absent");
    assert_eq!(mismatch["component"], "PA");
    assert_eq!(mismatch["premise"], 1);
    assert_eq!(mismatch["interface"]["package"], "test/part-a");

    let cycle = outcome("V1-PROT-029-refusal");
    let items = cycle["items"].as_array().expect("two items");
    assert_eq!(items.len(), 2);
    let diagnostic = &items[0]["record"]["diagnostic"];
    assert_eq!(items[0]["claim_name"], "SysCycleAG");
    assert_eq!(items[0]["record"]["result"], "unsupported");
    assert_eq!(
        items[0]["axes"],
        json!({
            "activation": "unavailable", "execution": null,
            "truth": null, "settlement": "unavailable",
        }),
        "the unsupported cycle retains all four unavailable axes"
    );
    assert_eq!(diagnostic["code"], "unsupported_projection");
    assert_eq!(diagnostic["cause"], "unsupported-requested-capability");
    assert_eq!(diagnostic["detail"]["form"], "fixed-point");
    assert_eq!(
        diagnostic["detail"]["cycles"],
        json!([["PB::Capped", "PA::Bounded"]])
    );
    assert_eq!(items[1]["claim_name"], "Local");
    assert_eq!(items[1]["record"]["result"], "proved");

    let readme = include_str!("../proposals/conformance-corpus-v1/README.md");
    assert!(!readme.contains("G-043"), "the composition gap is closed");
}

#[test]
#[trace("FR-336-AC-1")]
fn temporal_vectors_cover_grounded_inventory() {
    assert_capability_vectors_cover_inventory("V1-TEMP-", 26);
}

#[test]
#[trace("FR-336-AC-1", "FR-160-AC-3")]
fn captured_late_repairs_share_the_printed_predecessor() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("proposals/conformance-corpus-v1/fixtures/inputs");
    let read = |suffix: &str| {
        let bytes = std::fs::read(root.join(format!("temp-017-{suffix}.json"))).unwrap();
        let value: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(jcs_canonicalize(&value).unwrap(), bytes, "{suffix}");
        value
    };
    let original_request = read("original-request");
    let trace =
        &original_request["request"]["clause"]["selection"]["temporal"]["trace"]["timestamped"];
    assert_eq!(trace["late_data_cutoff"], json!({"allowed_lateness":2}));
    assert_eq!(
        trace["observations"],
        json!([
            {"arrival":0,"stamp":0,"position":{"sample":{"level":{"integer":"0"}}}},
            {"arrival":6,"stamp":4,"position":{"sample":{"level":{"integer":"0"}}}},
            {"arrival":6,"stamp":3,"position":{"sample":{"level":{"integer":"2"}}}},
            {"arrival":6,"stamp":2,"position":{"sample":{"level":{"integer":"1"}}}}
        ])
    );
    let original = read("original-expected");
    let predecessor = late_repair_item(&original, false);
    assert_eq!(predecessor["relation"], "original");
    assert_eq!(predecessor["lineage"], 0);
    assert_eq!(
        predecessor["counterexample"]["prefix"],
        json!([{"sample":"0"},{"sample":"1"}])
    );
    let ledger = read("evidence-ledger");
    assert_eq!(ledger, predecessor["evidence_ledger"]);
    assert_eq!(ledger["format"], "filament.finite-window-evidence-ledger/1");
    assert_eq!(ledger["results"].as_array().unwrap().len(), 1);
    let entry = &ledger["results"][0];
    assert_eq!(entry["lineage"], 0);
    assert_eq!(entry["superseded"], json!([]));
    assert_eq!(entry["key"]["package"], "inputs/temp-017-positive.native");
    assert_eq!(
        entry["key"]["occurrence"],
        json!({"role":"claim","ordinal":0})
    );
    assert_eq!(entry["key"].get("trigger"), Some(&Value::Null));
    let corpus = parsed(FIXTURE);
    let rows: Vec<_> = corpus["vectors"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["capability_id"] == "V1-TEMP-017")
        .collect();
    assert_eq!(rows.len(), 2);
    let relation = json!({"superseding":predecessor["result_identity"]});
    let mut identities = BTreeSet::new();
    for name in ["input_identity", "result_identity"] {
        assert_eq!(entry[name], predecessor[name]);
        assert!(identities.insert(predecessor[name].as_str().unwrap()));
    }
    for (class, sample) in [
        ("positive", "13:record-sample1:2"),
        ("refusal", "13:record-sample1:1"),
    ] {
        let row = rows.iter().find(|row| row["class"] == class).unwrap();
        assert_eq!(row["id"], format!("V1-TEMP-017-{class}"));
        assert_eq!(
            row["subject"],
            json!({"consumer_type":"runtime","operation":"run"})
        );
        assert_eq!(
            row["input"]["files"],
            json!([
                {"kind":"source","path":"inputs/temp-017-positive.native"},
                {"kind":"input","path":format!("inputs/temp-017-{class}-request.json")},
                {"kind":"bytes","path":"inputs/temp-017-evidence-ledger.json"}
            ])
        );
        // Each repair starts from the same trace, clock, progress and predecessor.
        let mut expected = original_request.clone();
        let selection = &mut expected["request"]["clause"]["selection"]["temporal"];
        selection["relation"] = relation.clone();
        selection["evidence_ledger"] = json!("temp-017-evidence-ledger.json");
        selection["admit_late"] = json!([sample]);
        assert_eq!(read(&format!("{class}-request")), expected);
        assert_eq!(row["expected"]["disposition"], "value");
        let item = late_repair_item(&row["expected"]["value"], class == "positive");
        assert_eq!(item["relation"], relation);
        assert_eq!(item["lineage"], 1);
        let mut updated = ledger.clone();
        let replacement = &mut updated["results"][0];
        replacement["lineage"] = json!(1);
        replacement["superseded"] = json!([predecessor["result_identity"]]);
        for name in ["input_identity", "result_identity"] {
            assert!(
                identities.insert(item[name].as_str().unwrap()),
                "{class}: {name}"
            );
            replacement[name] = item[name].clone();
        }
        assert_eq!(item["evidence_ledger"], updated);
        if class == "refusal" {
            assert_eq!(
                item["counterexample"]["prefix"],
                json!([{"sample":"0"},{"sample":"1"},{"sample":"2"}])
            );
        }
    }
}

fn late_repair_item(outcome: &Value, holds: bool) -> &Value {
    assert_eq!(outcome["format"], "filament-outcome/1");
    assert_eq!(outcome["operation"], "monitor");
    assert_eq!(
        outcome["category"],
        if holds { "success" } else { "violation" }
    );
    assert_eq!(outcome["diagnostics"], json!([]));
    assert_eq!(outcome.get("result"), Some(&Value::Null));
    let [item] = outcome["items"].as_array().unwrap().as_slice() else {
        panic!("one Seen obligation")
    };
    assert_eq!(item["clause"], "Seen");
    assert_eq!(item["result"], if holds { "tested" } else { "refuted" });
    assert_eq!(item["axes"]["truth"], if holds { "true" } else { "false" });
    assert_eq!(item["axes"]["settlement"], "closed-scope");
    if holds {
        assert!(item.get("counterexample").is_none());
    } else {
        let witness = &item["counterexample"];
        assert_eq!(witness["trace"], "observed");
        assert_eq!(witness["trace_position"], 0);
        assert_eq!(witness["interval"], json!({"lower":"0","upper":"5"}));
    }
    item
}

#[test]
#[trace("FR-336-AC-1")]
fn captured_infinite_pair_retains_certification_and_reproduced_counterexample() {
    let corpus: Value = serde_json::from_str(FIXTURE).unwrap();
    let vectors = corpus["vectors"].as_array().unwrap();
    let item = |id: &str| {
        &vectors.iter().find(|vector| vector["id"] == id).unwrap()["expected"]["value"]["items"][0]
    };
    let positive = item("V1-TEMP-023-positive");
    assert_eq!(positive["claim_name"], "Bounded");
    assert_eq!(positive["record"]["result"], "proved");
    assert_eq!(positive["record"]["certification"], "certified");
    assert_eq!(positive["exploration"]["states"], "4");
    let negative = item("V1-TEMP-023-refusal");
    assert_eq!(negative["claim_name"], "TooSmall");
    assert_eq!(negative["record"]["result"], "refuted");
    assert_eq!(negative["replay"]["reproduced"], true);
    let source =
        include_str!("../proposals/conformance-corpus-v1/fixtures/inputs/temp-023-counter.native");
    assert!(
        source.contains("pre(self.value) = 3 and self.value = 0"),
        "the model cycles rather than stopping at a finite horizon"
    );
    assert!(source.contains("always holds(c.value <= 3)"));
    assert!(source.contains("always holds(c.value <= 2)"));
}

fn assert_capability_vectors_cover_inventory(prefix: &str, count: usize) {
    let corpus = parsed(FIXTURE);
    let vectors = corpus["vectors"].as_array().expect("vectors are an array");
    let primary = corpus["coverage"]["primary"]
        .as_array()
        .expect("primary coverage is an array");
    let capabilities = v1_capabilities(prefix);
    assert_eq!(capabilities.len(), count, "{prefix} inventory count");
    let primary_ids: Vec<_> = primary
        .iter()
        .filter_map(|row| row["capability_id"].as_str())
        .filter(|id| id.starts_with(prefix))
        .collect();
    assert_eq!(
        primary_ids,
        capabilities.iter().map(String::as_str).collect::<Vec<_>>(),
        "{prefix} primary coverage follows the grounded inventory in order"
    );
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("proposals/conformance-corpus-v1/fixtures");
    let call_validator = definition_validator(&parsed(SCHEMA), "CallInput");
    let tracking = include_str!("../proposals/conformance-corpus-v1/README.md");
    for capability in capabilities {
        let cases: Vec<_> = vectors
            .iter()
            .filter(|vector| vector["capability_id"] == capability)
            .collect();
        for class in ["positive", "refusal"] {
            assert!(
                cases.iter().any(|vector| vector["class"] == class),
                "{capability} has a {class} vector"
            );
        }
        for vector in cases {
            let id = vector["id"].as_str().expect("vector id");
            let consumer = vector["subject"]["consumer_type"]
                .as_str()
                .expect("consumer type");
            assert!(matches!(consumer, "language" | "runtime"), "{id}");
            let operation = vector["subject"]["operation"].as_str().expect("operation");
            assert!(
                matches!(
                    (consumer, operation),
                    ("language", "compile") | ("runtime", "run" | "analyze")
                ),
                "{id} uses an existing public corpus adapter"
            );
            assert!(
                corpus["coverage"]["consumer_rollups"]
                    .as_array()
                    .expect("consumer rollups")
                    .iter()
                    .any(|row| row["consumer_type"] == consumer
                        && row["capability_ids"]
                            .as_array()
                            .expect("capability ids")
                            .iter()
                            .any(|value| value == &capability)),
                "{id} is included in its consumer rollup"
            );
            let files = vector["input"]["files"].as_array().expect("input files");
            assert_eq!(
                files.iter().filter(|file| file["kind"] == "source").count(),
                1 + request_library_count(&root, files),
                "{id} has one source program and one source per request library"
            );
            for file in files {
                let relative = file["path"].as_str().expect("input path");
                assert!(relative.starts_with("inputs/"), "{id}: {relative}");
                let path = root.join(relative);
                assert!(path.is_file(), "{id}: {} exists", path.display());
                if file["kind"] == "call" {
                    let bytes = std::fs::read_to_string(&path).expect("call file reads");
                    assert!(call_validator.is_valid(&parsed(&bytes)), "{id}: {relative}");
                }
                if relative.ends_with(".json") {
                    let bytes = std::fs::read_to_string(&path).expect("JSON file reads");
                    serde_json::from_str::<Value>(&bytes).expect("input JSON is valid");
                }
            }
            let expected = &vector["expected"];
            if operation == "analyze" {
                assert_eq!(expected["disposition"], "value", "{id}");
                let outcome = &expected["value"];
                assert_eq!(outcome["format"], "filament-outcome/1", "{id}");
                assert_eq!(outcome["operation"], "analyze", "{id}");
                if vector["class"] == "refusal" && outcome["category"] == "violation" {
                    let refuted = outcome["items"][0]["record"]["result"] == "refuted";
                    assert!(refuted, "{id} refutes its selected claim");
                } else if id == "V1-TEMP-025-unsupported" {
                    assert_eq!(outcome["category"], "unsupported", "{id}");
                    assert_eq!(
                        outcome["items"][0]["record"]["result"], "unsupported",
                        "{id}"
                    );
                } else if vector["class"] == "refusal" {
                    assert_eq!(outcome["category"], "refusal", "{id}");
                    assert_eq!(outcome["items"], json!([]), "{id}");
                    assert_eq!(outcome["diagnostics"][0]["code"], "invalid-request", "{id}");
                }
            } else if capability == "V1-TEMP-019" {
                assert_eq!(expected["disposition"], "value", "{id}");
                assert_eq!(
                    expected["value"]["format"], "native-tl-lowering-result/1",
                    "{id}"
                );
                let disposition = if vector["class"] == "refusal" {
                    "unsupported"
                } else {
                    "supported"
                };
                assert_eq!(
                    expected["value"]["tl_lowering"]["disposition"], disposition,
                    "{id}"
                );
            } else if capability == "V1-TEMP-017" {
                assert_eq!(expected["disposition"], "value", "{id}");
                assert_eq!(expected["value"]["operation"], "monitor", "{id}");
                if vector["class"] == "refusal" {
                    assert_eq!(expected["value"]["category"], "violation", "{id}");
                    assert_eq!(expected["value"]["items"][0]["result"], "refuted", "{id}");
                }
            } else if vector["class"] == "refusal" {
                assert_eq!(expected["disposition"], "refusal", "{id}");
            }
            if expected["disposition"] == "refusal" {
                for member in ["code", "cause"] {
                    assert!(
                        expected[member]
                            .as_str()
                            .is_some_and(|value| !value.is_empty()),
                        "{id} has a nonempty {member}"
                    );
                }
                let details = expected["details"]
                    .get("details")
                    .unwrap_or(&expected["details"]);
                assert!(
                    details["locus"].is_object()
                        || details["location"].is_object()
                        || (details["span"].is_object() && details["path"].is_string()),
                    "{id} identifies the refused source or runtime expression"
                );
                if vector["class"] == "positive" {
                    assert!(
                        tracking.lines().any(|line| line.contains(id)
                            && ["G-", "QSL-", "STD-"]
                                .iter()
                                .any(|prefix| line.contains(prefix))),
                        "{id} records a tracked unsupported capability"
                    );
                }
            }
        }
    }
}

#[test]
#[trace("TC-969", "FR-336-AC-4", "FR-336-AC-5", "FR-336-AC-6", "FR-336-AC-11")]
fn conformance_corpus_v1_fixture_is_admitted_and_invalid_shapes_are_refused() {
    let schema = parsed(SCHEMA);
    jsonschema::meta::validate(&schema).expect("Draft 2020-12 schema is valid");
    assert_eq!(
        schema["$id"], "urn:filament:conformance-corpus:v1",
        "FR-336 contract id is fixed"
    );
    let validator = compile(&schema);
    let authored_fixture: Value =
        serde_json::from_str(FIXTURE).expect("authored fixture is valid JSON");
    assert_eq!(
        jcs_canonicalize(&authored_fixture).expect("authored fixture canonicalizes"),
        FIXTURE.as_bytes(),
        "authored fixture bytes use canonical JSON"
    );
    let fixture = parsed(FIXTURE);
    assert!(
        validator.is_valid(&fixture),
        "fixture follows the schema: {:?}",
        validator
            .iter_errors(&fixture)
            .map(|error| format!("{} at {}", error, error.instance_path()))
            .collect::<Vec<_>>()
    );

    let mut missing_member = fixture.clone();
    missing_member["vectors"][0]
        .as_object_mut()
        .expect("vector is an object")
        .remove("expected");
    assert!(!validator.is_valid(&missing_member));

    let mut unknown_member = fixture.clone();
    unknown_member["vectors"][0]["invented"] = json!(true);
    assert!(!validator.is_valid(&unknown_member));

    let mut invalid_class = fixture.clone();
    invalid_class["vectors"][0]["class"] = json!("outside-domain");
    assert!(!validator.is_valid(&invalid_class));

    let mut invalid_consumer = fixture.clone();
    invalid_consumer["vectors"][0]["subject"]["consumer_type"] = json!("outside-domain");
    assert!(!validator.is_valid(&invalid_consumer));

    let mut invalid_disposition = fixture;
    invalid_disposition["vectors"][0]["expected"]["disposition"] = json!("outside-domain");
    assert!(!validator.is_valid(&invalid_disposition));

    let kinds = [
        "source",
        "model",
        "input",
        "call",
        "object-context",
        "population",
        "replay-request",
        "bytes",
    ];
    for kind in kinds {
        let mut corpus = parsed(FIXTURE);
        corpus["vectors"][0]["input"]["files"] =
            json!([{ "kind": kind, "path": "input/example.json" }]);
        assert!(
            validator.is_valid(&corpus),
            "input file kind {kind} is admitted"
        );
    }

    let mut invalid_kind = parsed(FIXTURE);
    invalid_kind["vectors"][0]["input"]["files"] =
        json!([{ "kind": "unknown", "path": "input/example.json" }]);
    assert!(!validator.is_valid(&invalid_kind));

    let call_validator = definition_validator(&schema, "CallInput");
    let valid_call = json!({
        "function": "check",
        "arguments": [
            {"kind": "boolean", "value": true},
            {"kind": "integer", "decimal": "-17"},
            {
                "kind": "reference",
                "universe": {"package": "orders", "path": ["Orders"], "ordinal": 0},
                "type": {"package": "orders", "path": ["Orders", "Item"], "ordinal": 0},
                "object_identity": "item-1"
            },
            {"kind": "population", "name": "items"}
        ],
        "value_limits": {"integer_bits": "128", "value_occurrences": "0"}
    });
    assert!(call_validator.is_valid(&valid_call));
    let mut max_u64_limit = valid_call.clone();
    max_u64_limit["value_limits"]["integer_bits"] = json!("18446744073709551615");
    assert!(
        call_validator.is_valid(&max_u64_limit),
        "U64 maximum is admitted"
    );
    let mut overflow_u64_limit = valid_call.clone();
    overflow_u64_limit["value_limits"]["integer_bits"] = json!("18446744073709551616");
    assert!(
        !call_validator.is_valid(&overflow_u64_limit),
        "U64 overflow is refused before call construction"
    );

    let mut unknown_tag = valid_call.clone();
    unknown_tag["arguments"][0]["kind"] = json!("text");
    assert!(!call_validator.is_valid(&unknown_tag));

    let mut malformed_decimal = valid_call.clone();
    malformed_decimal["arguments"][1]["decimal"] = json!("-0");
    assert!(!call_validator.is_valid(&malformed_decimal));

    let mut malformed_identity = valid_call.clone();
    malformed_identity["arguments"][2]["universe"] = json!("not-a-node-id");
    assert!(!call_validator.is_valid(&malformed_identity));

    let mut unknown_call_member = valid_call.clone();
    unknown_call_member["invented"] = json!(true);
    assert!(!call_validator.is_valid(&unknown_call_member));

    let mut named_argument = valid_call.clone();
    named_argument["arguments"][0] = json!({
        "parameter": "enabled",
        "value": {"kind": "boolean", "value": true}
    });
    assert!(!call_validator.is_valid(&named_argument));

    let mut invalid_limit = valid_call.clone();
    invalid_limit["value_limits"]["integer_bits"] = json!("-1");
    assert!(!call_validator.is_valid(&invalid_limit));
    let mut unknown_value_limit = valid_call.clone();
    unknown_value_limit["value_limits"]["work_units"] = json!("1");
    assert!(!call_validator.is_valid(&unknown_value_limit));
    let mut legacy_accounting = valid_call;
    legacy_accounting["accounting"] = json!({"work_units":"1"});
    assert!(!call_validator.is_valid(&legacy_accounting));

    let replay_provision_validator = definition_validator(&schema, "ReplayProvisionPath");
    let valid_provision_path = json!({
        "authority": "fixture",
        "identity": "source.native",
        "bytes_path": "inputs/source.native"
    });
    assert!(replay_provision_validator.is_valid(&valid_provision_path));

    let mut missing_identity = valid_provision_path.clone();
    missing_identity
        .as_object_mut()
        .expect("provision path is an object")
        .remove("identity");
    assert!(!replay_provision_validator.is_valid(&missing_identity));

    // RP-01 is the positive source-key pair; RP-02..RP-05 prove missing or
    // empty authority/identity has no default or inference.
    let mut missing_authority = valid_provision_path.clone();
    missing_authority
        .as_object_mut()
        .expect("provision path is an object")
        .remove("authority");
    assert!(!replay_provision_validator.is_valid(&missing_authority));

    let mut empty_authority = valid_provision_path.clone();
    empty_authority["authority"] = json!("");
    assert!(!replay_provision_validator.is_valid(&empty_authority));

    let mut empty_identity = valid_provision_path.clone();
    empty_identity["identity"] = json!("");
    assert!(!replay_provision_validator.is_valid(&empty_identity));

    let mut extra_provision_member = valid_provision_path;
    extra_provision_member["bytes"] = json!([1, 2, 3]);
    assert!(!replay_provision_validator.is_valid(&extra_provision_member));

    // A corpus node id is the checked-package NodeId: a derived parameter key
    // holds its operands as index segments into the named package's graph,
    // and a nested operand node id is refused.
    let node_id_validator = definition_validator(&schema, "NodeId");
    assert!(node_id_validator.is_valid(&json!({
        "package": "fixture",
        "path": ["value", "parameter", "name", {"node": 2}, "x"],
        "ordinal": 0
    })));
    assert!(!node_id_validator.is_valid(&json!({
        "package": "fixture",
        "path": ["value", "parameter", "name",
            {"package": "fixture", "path": ["scalar_type", "text"], "ordinal": 0}, "x"],
        "ordinal": 0
    })));
}

#[test]
#[trace("FR-322-AC-288")]
fn checked_package_corpus_inputs_follow_the_schema() {
    let validator = compile(&parsed(CHECKED_PACKAGE_SCHEMA));
    for (name, text) in [
        ("backend-export", BACKEND_EXPORT_PACKAGE),
        ("backend-fidelity", BACKEND_FIDELITY_PACKAGE),
        ("V1-PROT-019-positive", PROTOCOL_019_POSITIVE_PACKAGE),
        ("V1-PROT-019-adverse", PROTOCOL_019_ADVERSE_PACKAGE),
    ] {
        let authored: Value = serde_json::from_str(text).unwrap();
        assert_eq!(
            jcs_canonicalize(&authored).unwrap(),
            text.as_bytes(),
            "{name} package is stored as canonical JSON"
        );
        let package = parsed(text);
        let errors: Vec<String> = validator
            .iter_errors(&package)
            .map(|error| format!("{error} at {}", error.instance_path()))
            .collect();
        assert!(errors.is_empty(), "{name} package follows schema: {errors:#?}");
    }

    let export: Value = serde_json::from_str(BACKEND_EXPORT_PACKAGE).unwrap();
    let export_claim = &export["claim_names"][0];
    assert_eq!(
        export["checked_term_data"]["clause_population_bounds"],
        json!([{
            "clause": export_claim["declaration"],
            "occurrence": export_claim["occurrence"],
            "bounds": []
        }]),
        "BACK-010 Low has an explicit empty population-bounds group"
    );

    let fidelity: Value = serde_json::from_str(BACKEND_FIDELITY_PACKAGE).unwrap();
    let fidelity_claim = &fidelity["temporal_clause_names"][0];
    let occurrence = json!({"role": "claim", "ordinal": fidelity_claim["occurrence"]});
    assert_eq!(
        fidelity["checked_term_data"]["clause_population_bounds"],
        json!([{
            "clause": fidelity_claim["declaration"],
            "occurrence": occurrence,
            "bounds": []
        }]),
        "BACK-011 SlowEnough has an explicit empty population-bounds group"
    );
    assert_eq!(
        fidelity["checked_term_data"]["clause_population_domains"],
        json!([{
            "clause": fidelity_claim["declaration"],
            "occurrence": occurrence,
            "domains": []
        }]),
        "BACK-011 SlowEnough has an explicit empty population-domains group"
    );

    for (name, text) in [
        ("V1-PROT-019-positive", PROTOCOL_019_POSITIVE_PACKAGE),
        ("V1-PROT-019-adverse", PROTOCOL_019_ADVERSE_PACKAGE),
    ] {
        let package: Value = serde_json::from_str(text).unwrap();
        assert_eq!(
            package["checked_term_data"]["clause_population_bounds"],
            json!([]),
            "{name} has no clause population bounds"
        );
        assert_eq!(
            package["checked_term_data"]["clause_population_domains"],
            json!([]),
            "{name} has no clause population domains"
        );
    }
}

/// FR-336-AC-10: an object environment identity is the closed two-member
/// `{authority, identity}`.
#[test]
#[trace("TC-969", "FR-336-AC-10")]
fn object_environment_identity_is_the_closed_two_member_pair() {
    let schema = parsed(SCHEMA);
    let environment = definition_validator(&schema, "ObjectEnvironmentRef");
    let two_member = json!({"identity": {"authority": "agent-ix", "identity": "env"}});
    assert!(
        environment.is_valid(&two_member),
        "AC-10: the environment identity is two-member"
    );
    let extra = json!({"identity": {"authority": "agent-ix", "identity": "env", "other": "x"}});
    assert!(
        !environment.is_valid(&extra),
        "AC-10: no other member on an environment identity"
    );
}

const REPLAY_REQUEST: &str =
    include_str!("../proposals/conformance-corpus-v1/fixtures/replay-request.json");

/// The corpus preserves an absent owning model as `None` and an exact
/// non-empty model identity as `Some`, without a placeholder identity.
#[test]
#[trace("TC-970", "FR-336-AC-12")]
fn replay_obligation_model_preserves_absence_and_present_identity() {
    let schema = parsed(SCHEMA);
    let request = definition_validator(&schema, "ReplayRequest");
    let fixture = parsed(REPLAY_REQUEST);
    assert_eq!(fixture["obligation_identity"]["model"], Value::Null);
    assert!(
        request.is_valid(&fixture),
        "the model-independent function fixture admits an explicit null model"
    );
    let absent: Option<String> =
        serde_json::from_value(fixture["obligation_identity"]["model"].clone())
            .expect("the admitted null model decodes as an optional identity");
    assert_eq!(absent, None, "null does not invent an owning model");

    for identity in ["example/model", "Model/Cafe\u{301}"] {
        let mut present = fixture.clone();
        present["obligation_identity"]["model"] = json!(identity);
        assert!(
            request.is_valid(&present),
            "the non-empty model identity {identity:?} is admitted"
        );
        let decoded: Option<String> =
            serde_json::from_value(present["obligation_identity"]["model"].clone())
                .expect("an admitted model string decodes as an optional identity");
        assert_eq!(
            decoded.as_deref(),
            Some(identity),
            "the model string is preserved without normalization or substitution"
        );
    }
}

/// Nullable does not make the model member optional or widen the closed
/// obligation object to malformed values and unknown members.
#[test]
#[trace("TC-970", "FR-336-AC-12")]
fn replay_obligation_model_refuses_missing_malformed_and_unknown_members() {
    let schema = parsed(SCHEMA);
    let request = definition_validator(&schema, "ReplayRequest");
    let fixture = parsed(REPLAY_REQUEST);
    assert!(request.is_valid(&fixture));

    let mut missing = fixture.clone();
    missing["obligation_identity"]
        .as_object_mut()
        .expect("the fixture obligation identity is an object")
        .remove("model");
    assert!(
        !request.is_valid(&missing),
        "model remains required even when no model owns the obligation"
    );

    for (case, model) in [
        ("empty string", json!("")),
        ("Boolean", json!(true)),
        ("number", json!(0)),
        ("array", json!([])),
        ("object", json!({})),
    ] {
        let mut malformed = fixture.clone();
        malformed["obligation_identity"]["model"] = model;
        assert!(!request.is_valid(&malformed), "a {case} model is refused");
    }

    let mut unknown = fixture;
    unknown["obligation_identity"]["invented"] = json!(true);
    assert!(
        !request.is_valid(&unknown),
        "the obligation identity remains closed"
    );
}

/// FR-336-AC-7: a replay request carries the proved checked package as its
/// closed top-level `package` member, so its node ids have a graph to resolve
/// against; a request without it, or with a package that is not a checked
/// package, is refused.
#[test]
#[trace("TC-970", "FR-336-AC-7")]
fn replay_request_carries_the_proved_checked_package() {
    let schema = parsed(SCHEMA);
    let request = definition_validator(&schema, "ReplayRequest");
    let fixture = parsed(REPLAY_REQUEST);
    assert!(
        request.is_valid(&fixture),
        "AC-7: the published request validates; schema errors: {}",
        request
            .iter_errors(&fixture)
            .map(|error| error.to_string())
            .collect::<Vec<_>>()
            .join("; ")
    );
    assert_eq!(
        fixture.as_object().expect("request is an object").len(),
        16,
        "14 common members, with evaluation_bounds and supplied_limits, plus function-only invocation and observation"
    );
    let limit_names: std::collections::BTreeSet<_> = fixture["evaluation_bounds"]
        .as_object()
        .expect("effective value limits")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        limit_names,
        [
            "value.decimal_digits",
            "value.integer_bits",
            "value.normalized_scalars",
            "value.scale_expansion",
            "value.text_input_bytes",
            "value.text_scalars",
            "value.unit_edges",
            "value.value_occurrences"
        ]
        .into_iter()
        .collect(),
        "replay carries all eight effective value limits"
    );
    assert_eq!(
        fixture["source"]["invocation"], fixture["invocation"],
        "the function source and product invocation references are equal"
    );

    let mut without_package = fixture.clone();
    without_package
        .as_object_mut()
        .expect("request is an object")
        .remove("package");
    assert!(
        !request.is_valid(&without_package),
        "AC-7: package is required"
    );

    let mut not_a_package = fixture;
    not_a_package["package"] = json!({"name": "example"});
    assert!(
        !request.is_valid(&not_a_package),
        "AC-7: package is a closed checked package"
    );
}

/// FR-336-AC-7, FR-323-AC-17: a `dependencies` entry may carry its own lock's
/// `refinement_internals` (absent means the empty list); the member is the
/// checked-package `RefinementInternal` list, non-empty when present, and the
/// entry stays closed.
#[test]
#[trace("TC-970", "FR-336-AC-7")]
fn dependency_entry_carries_optional_refinement_internals() {
    let schema = parsed(SCHEMA);
    let request = definition_validator(&schema, "ReplayRequest");
    let fixture = parsed(REPLAY_REQUEST);
    assert!(
        fixture["dependencies"][0]
            .get("refinement_internals")
            .is_none()
    );
    assert!(request.is_valid(&fixture), "absent member is admitted");

    let mut carried = fixture.clone();
    carried["dependencies"][0]["refinement_internals"] =
        json!([{"refinement": "Spec::Twice", "internal": ["Spec::Twice::finish"]}]);
    assert!(
        request.is_valid(&carried),
        "a refinement_internals list is admitted"
    );

    let mut empty = fixture.clone();
    empty["dependencies"][0]["refinement_internals"] = json!([]);
    assert!(
        !request.is_valid(&empty),
        "an empty list is refused (absent is the empty list)"
    );
    let mut malformed = fixture.clone();
    malformed["dependencies"][0]["refinement_internals"] = json!([{"refinement": "Spec::Twice"}]);
    assert!(
        !request.is_valid(&malformed),
        "a RefinementInternal needs its internal list"
    );
    let mut extra = carried;
    extra["dependencies"][0]["invented"] = json!(true);
    assert!(!request.is_valid(&extra), "the entry stays closed");
}

/// Every NodeId a replay request names, found by shape (`package`, `path`,
/// `ordinal`), outside its embedded `package` member.
fn request_node_ids(value: &Value, found: &mut Vec<Value>) {
    match value {
        Value::Object(members) => {
            if members.len() == 3
                && ["package", "path", "ordinal"]
                    .iter()
                    .all(|key| members.contains_key(*key))
            {
                found.push(value.clone());
            } else {
                members
                    .values()
                    .for_each(|member| request_node_ids(member, found));
            }
        }
        Value::Array(items) => items.iter().for_each(|item| request_node_ids(item, found)),
        _ => {}
    }
}

/// FR-336-AC-7: the request's node ids are ids of the embedded package's
/// graph, and its dependency entries are the lock's selected dependencies.
#[test]
#[trace("TC-970", "FR-336-AC-7")]
fn replay_request_node_ids_resolve_in_its_embedded_package() {
    let fixture = parsed(REPLAY_REQUEST);
    let mut ids = Vec::new();
    for (member, value) in fixture.as_object().expect("request is an object") {
        if member != "package" {
            request_node_ids(value, &mut ids);
        }
    }
    assert_eq!(
        ids.len(),
        3,
        "target, obligation and declared domain name a node each: {ids:?}"
    );
    let graph_ids: Vec<&Value> = fixture["package"]["semantic_graph"]["nodes"]
        .as_array()
        .expect("package graph has nodes")
        .iter()
        .map(|node| &node["node_id"])
        .collect();
    for id in &ids {
        assert!(
            graph_ids.contains(&id),
            "AC-7: {id} resolves in the embedded package"
        );
    }
    let selected: Vec<&Value> = fixture["package"]["lock"]["dependency_selections"]
        .as_array()
        .expect("lock selections")
        .iter()
        .map(|selection| &selection["identity"])
        .collect();
    let entries: Vec<&Value> = fixture["dependencies"]
        .as_array()
        .expect("dependencies array")
        .iter()
        .map(|entry| &entry["identity"])
        .collect();
    assert_eq!(
        entries, selected,
        "AC-7: one dependency entry per selected dependency"
    );
}

/// FR-336-AC-7: unknown members, unknown tags and noncanonical decimals are
/// refused by the closed schema. Stage-limit setting names are FR-255's and
/// the schema admits any non-empty name, so that refusal belongs to the
/// consumer decoder (TC-1325); the schema must not refuse it.
#[test]
#[trace("TC-970", "FR-336-AC-7")]
fn replay_request_mutations_are_refused_one_at_a_time() {
    let schema = parsed(SCHEMA);
    let request = definition_validator(&schema, "ReplayRequest");
    let fixture = parsed(REPLAY_REQUEST);
    assert!(request.is_valid(&fixture));
    assert_eq!(fixture["source"]["invocation"], fixture["invocation"]);
    let parameter = fixture["obligation_identity"]["node_id"].clone();

    let mut missing_observation = fixture.clone();
    missing_observation
        .as_object_mut()
        .expect("request is an object")
        .remove("observation");
    assert!(
        !request.is_valid(&missing_observation),
        "function observation is required"
    );
    for (case, observation) in [
        ("null", json!(null)),
        ("missing label", json!({"authority": "test"})),
        (
            "extra label",
            json!({"authority": "test", "identity": "observations/example-check", "extra": "x"}),
        ),
    ] {
        let mut malformed = fixture.clone();
        malformed["observation"] = observation;
        assert!(
            !request.is_valid(&malformed),
            "function observation refuses {case}"
        );
    }

    let mut missing_source_invocation = fixture.clone();
    missing_source_invocation["source"]
        .as_object_mut()
        .expect("source is an object")
        .remove("invocation");
    assert!(
        !request.is_valid(&missing_source_invocation),
        "function source invocation is required"
    );

    for (case, invocation) in [
        ("null", json!(null)),
        (
            "missing label",
            json!({"authority": "test", "identity": "invocations/example-check", "revision_namespace": "test"}),
        ),
        (
            "extra label",
            json!({"authority": "test", "identity": "invocations/example-check", "revision_namespace": "test", "revision": "1", "extra": "x"}),
        ),
    ] {
        let mut malformed = fixture.clone();
        malformed["source"]["invocation"] = invocation;
        assert!(
            !request.is_valid(&malformed),
            "function source invocation refuses {case}"
        );
    }

    for target in [
        json!({"frame_operation": {"object": "Object", "operation": "step"}}),
        json!({"state_clause": "Clause"}),
    ] {
        let mut non_function = fixture.clone();
        non_function["replay_target"]["members"] = target;
        non_function
            .as_object_mut()
            .expect("request is an object")
            .remove("invocation");
        non_function
            .as_object_mut()
            .expect("request is an object")
            .remove("observation");
        non_function["source"]
            .as_object_mut()
            .expect("source is an object")
            .remove("invocation");
        assert!(
            request.is_valid(&non_function),
            "non-function target omits both invocation references"
        );

        let mut observation_only = non_function.clone();
        observation_only["observation"] = fixture["observation"].clone();
        assert!(
            !request.is_valid(&observation_only),
            "non-function target refuses observation"
        );

        for (add_top_level_reference, add_source_reference) in
            [(true, false), (false, true), (true, true)]
        {
            let mut forbidden = non_function.clone();
            if add_top_level_reference {
                forbidden["invocation"] = fixture["invocation"].clone();
            }
            if add_source_reference {
                forbidden["source"]["invocation"] = fixture["source"]["invocation"].clone();
            }
            assert!(
                !request.is_valid(&forbidden),
                "non-function target refuses either invocation reference alone or both"
            );
        }

        let mut all_three = non_function.clone();
        all_three["observation"] = fixture["observation"].clone();
        all_three["invocation"] = fixture["invocation"].clone();
        all_three["source"]["invocation"] = fixture["source"]["invocation"].clone();
        assert!(
            !request.is_valid(&all_three),
            "non-function target refuses observation with both invocation references"
        );
    }

    let mut unknown_member = fixture.clone();
    unknown_member["invented"] = json!(true);
    assert!(
        !request.is_valid(&unknown_member),
        "top-level unknown member"
    );
    let mut unknown_nested = fixture.clone();
    unknown_nested["evaluation_bounds"]["invented"] = json!("0");
    assert!(
        !request.is_valid(&unknown_nested),
        "structural-object unknown member"
    );

    let mut witness = fixture.clone();
    witness["source"]["assignments"] =
        json!([{"parameter": parameter, "value": {"kind": "integer", "decimal": "7"}}]);
    assert!(
        request.is_valid(&witness),
        "an integer assignment is admitted"
    );
    let mut unknown_witness_tag = witness.clone();
    unknown_witness_tag["source"]["assignments"][0]["value"]["kind"] = json!("text-ish");
    assert!(
        !request.is_valid(&unknown_witness_tag),
        "unknown WitnessValue tag"
    );
    let mut json_number = witness.clone();
    json_number["source"]["assignments"][0]["value"]["decimal"] = json!(7);
    assert!(
        !request.is_valid(&json_number),
        "JSON number in place of a decimal string"
    );
    let mut noncanonical = witness;
    noncanonical["source"]["assignments"][0]["value"]["decimal"] = json!("07");
    assert!(
        !request.is_valid(&noncanonical),
        "noncanonical integer decimal"
    );

    let mut unknown_domain_tag = fixture.clone();
    unknown_domain_tag["declared_domains"][0]["domain"]["kind"] = json!("elsewhere");
    assert!(
        !request.is_valid(&unknown_domain_tag),
        "unknown DomainKey tag"
    );

    let mut leading_zero_limit = fixture.clone();
    leading_zero_limit["evaluation_bounds"]["value.integer_bits"] = json!("00");
    assert!(
        !request.is_valid(&leading_zero_limit),
        "noncanonical limit decimal"
    );

    let mut work_unit_member = fixture.clone();
    work_unit_member["supplied_limits"]["admission_work_units"] = json!("0");
    assert!(
        !request.is_valid(&work_unit_member),
        "supplied_limits has only numeric_magnitude_bits"
    );
    let mut number_magnitude = fixture.clone();
    number_magnitude["supplied_limits"]["numeric_magnitude_bits"] = json!(0);
    assert!(
        !request.is_valid(&number_magnitude),
        "numeric_magnitude_bits is a canonical decimal string"
    );
    let mut no_bounds = fixture.clone();
    no_bounds
        .as_object_mut()
        .unwrap()
        .remove("evaluation_bounds");
    assert!(
        !request.is_valid(&no_bounds),
        "evaluation_bounds is required"
    );
    let mut empty_bounds = fixture.clone();
    empty_bounds["evaluation_bounds"] = json!({});
    assert!(
        request.is_valid(&empty_bounds),
        "an empty evaluation_bounds uses the defaults"
    );
    let mut undotted_bound = fixture.clone();
    undotted_bound["evaluation_bounds"] = json!({"integer_bits": "1"});
    assert!(
        !request.is_valid(&undotted_bound),
        "bounds are named by their value.* setting"
    );
    let mut legacy_limits = fixture.clone();
    legacy_limits["value_limits"] = json!({});
    assert!(
        !request.is_valid(&legacy_limits),
        "no top-level value_limits"
    );
    let mut number_limit = fixture.clone();
    number_limit["stage_limits"] = json!({"format.output_bytes": 5});
    assert!(
        !request.is_valid(&number_limit),
        "stage limit is a decimal string"
    );

    let mut outside_setting = fixture;
    outside_setting["stage_limits"] = json!({"not.a.setting": "5"});
    assert!(
        request.is_valid(&outside_setting),
        "an FR-255 setting name is the consumer decoder's refusal, not the schema's"
    );
}

/// Remaining V1-BACK rows have a recorded gap or ruled library/audit/IR
/// disposition, not a guessed command vector. BACK-025 is outside this range.
const BACK_GAP_IDS: &[&str] = &[
    "V1-BACK-003",
    "V1-BACK-005",
    "V1-BACK-006",
    "V1-BACK-007",
    "V1-BACK-008",
    "V1-BACK-009",
    "V1-BACK-012",
    "V1-BACK-013",
    "V1-BACK-017",
    "V1-BACK-018",
    "V1-BACK-019",
    "V1-BACK-020",
    "V1-BACK-022",
    "V1-BACK-023",
    "V1-BACK-024",
];

/// V1-BACK capabilities of the range that carry a positive and a refusal
/// vector.
/// A refusal is located by `details.locus`; a `read-result` refusal names the
/// document member the reader refuses in `details.member` instead.
fn is_located(vector: &Value) -> bool {
    let details = &vector["expected"]["details"];
    if vector["subject"]["operation"] == "read-result" {
        details["member"]
            .as_str()
            .is_some_and(|member| !member.is_empty())
    } else {
        details["locus"].is_object()
    }
}

const BACK_PAIR_IDS: &[&str] = &[
    "V1-BACK-001",
    "V1-BACK-002",
    "V1-BACK-004",
    "V1-BACK-010",
    "V1-BACK-011",
    "V1-BACK-014",
    "V1-BACK-015",
    "V1-BACK-016",
    "V1-BACK-021",
];

const CAPTURED_BACKEND_IDS: &[&str] = &[
    "V1-BACK-001",
    "V1-BACK-002",
    "V1-BACK-004",
    "V1-BACK-010",
    "V1-BACK-011",
    "V1-BACK-014",
];

fn captured_backend<'a>(corpus: &'a Value, id: &str) -> &'a Value {
    corpus["vectors"]
        .as_array()
        .expect("vectors")
        .iter()
        .find(|vector| vector["id"] == id)
        .unwrap_or_else(|| panic!("required captured vector {id}"))
}

fn backend_request(vector: &Value) -> (PathBuf, Value) {
    let inputs: Vec<_> = vector["input"]["files"]
        .as_array()
        .expect("files")
        .iter()
        .filter(|file| file["kind"] == "input")
        .collect();
    assert_eq!(inputs.len(), 1, "one complete command request");
    let relative = PathBuf::from(inputs[0]["path"].as_str().expect("request path"));
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("proposals/conformance-corpus-v1/fixtures");
    let document =
        serde_json::from_slice(&std::fs::read(root.join(&relative)).expect("request bytes"))
            .expect("request JSON");
    (relative, document)
}

/// The declaration pair retains the public compile request, corrected model,
/// whole checked artifact, and the sole malformed Rust-path mutation.
#[test]
#[trace(
    "FR-336-AC-1",
    "FR-336-AC-18",
    "FR-450-AC-5",
    "FR-353-AC-1",
    "FR-451-AC-9"
)]
fn captured_backend_abstraction_pair_keeps_whole_package_and_exact_rust_binding() {
    let corpus = parsed(FIXTURE);
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("proposals/conformance-corpus-v1/fixtures");
    let cases: Vec<_> = corpus["vectors"]
        .as_array()
        .expect("vectors")
        .iter()
        .filter(|vector| vector["capability_id"] == "V1-BACK-021")
        .collect();
    assert_eq!(cases.len(), 2, "exactly the two required classes");
    let model = r#"language "ix:native" edition "1-draft";
domain "example/shop";
object Order identity (id) {
  id: Int[0, 999];
  operation pay(): Boolean modifies self.id {
    pre CanPay { self.id > 0 };
    post Paid { pre(self.id) > 0 implies self.id = pre(self.id) - 1 };
  }
}
"#;
    let positive_unit = "language \"ix:native\" edition \"1-draft\";\n\
profile P = \"filament.model.complete/v1\";\n\
model M = \"example/shop\";\n\
abstraction Link using P { type M::Order to \"store::Order\" { id to \"id\"; }; }\n";
    for class in ["positive", "refusal"] {
        let vector = captured_backend(&corpus, &format!("V1-BACK-021-{class}"));
        assert_eq!(vector["class"], class);
        assert_eq!(
            vector["applicability"],
            json!({"consumer_types":["language"]})
        );
        assert_eq!(
            vector["subject"],
            json!({"consumer_type":"language","operation":"compile"})
        );
        let directory = format!("inputs/backend-abstraction/{class}");
        assert_eq!(
            vector["input"],
            json!({"files":[
                {"kind":"input","path":format!("{directory}/compile.json")},
                {"kind":"source","path":format!("{directory}/unit.native")},
                {"kind":"model","path":format!("{directory}/shop.fsl")}
            ]}),
            "the complete three-file closure, with no output as input"
        );
        let (_, request) = backend_request(vector);
        assert_eq!(
            request,
            json!({"format":"native-compile/1","request":{
                "program":{"source":{"file":"unit.native","authority":"test","identity":"abstraction-rust-unit","document":"Abstraction","formal_revision":1}},
                "models":[{"format":"native-model-unit/1","source":{"file":"shop.fsl","authority":"test","identity":"abstraction-rust-model","document":"Shop","formal_revision":1}}]
            }})
        );
        assert_eq!(
            std::fs::read_to_string(root.join(&directory).join("shop.fsl")).expect("model"),
            model
        );
        let unit =
            std::fs::read_to_string(root.join(&directory).join("unit.native")).expect("unit");
        assert_eq!(
            unit,
            if class == "positive" {
                positive_unit.to_owned()
            } else {
                positive_unit.replace("store::Order", "9lives")
            },
            "only the quoted type path differs"
        );
    }
    let positive = captured_backend(&corpus, "V1-BACK-021-positive");
    assert_eq!(positive["expected"]["disposition"], "value");
    let package = &positive["expected"]["value"];
    assert_eq!(package["contract_version"], "filament.checked-package/v2");
    assert_eq!(package["name"], "abstraction-rust-unit");
    assert!(
        package.get("result").is_none(),
        "the oracle is the artifact, not stdout metadata"
    );
    let validator = compile(&parsed(CHECKED_PACKAGE_SCHEMA));
    let errors: Vec<String> = validator
        .iter_errors(package)
        .map(|error| format!("{error} at {}", error.instance_path()))
        .collect();
    assert!(
        errors.is_empty(),
        "the whole artifact follows its owning schema: {errors:#?}"
    );
    let nodes = package["semantic_graph"]["nodes"]
        .as_array()
        .expect("nodes");
    let relations: Vec<_> = nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| node["semantic_form"] == "abstraction_relation")
        .collect();
    assert_eq!(relations.len(), 1);
    let (relation_index, relation) = relations[0];
    // FR-451-AC-9 and FR-322 "Operand index segments": the id slots are numbered by first
    // occurrence over the node's whole serialization, body first. The body names the field view
    // type and, inside it, an Integer scalar (slot 0 = node 1); the view type itself is slot 1 and
    // Order slot 2. The node-held path counts the direct targets only (view type, Order).
    let path = relation["node_id"]["path"]
        .as_array()
        .expect("node id path");
    let slots: Vec<usize> = path[2..]
        .iter()
        .map(|slot| usize::try_from(slot["node"].as_u64().expect("operand node ref")).unwrap())
        .collect();
    assert_eq!(slots.len(), 2, "the view type, then Order");
    assert_eq!(
        package["semantic_graph"]["operand_rows"][relation_index],
        json!([1, slots[0], slots[1]]),
        "the operand row names the embedded Integer, the view type, then Order"
    );
    assert_eq!(nodes[1]["semantic_form"], "integer");
    assert_eq!(nodes[slots[0]]["semantic_form"], "integer_range");
    assert_eq!(nodes[slots[1]]["semantic_form"], "object_type");
    assert_eq!(
        relation["dependencies"][0], nodes[slots[0]]["node_id"],
        "the first dependency is the view type, resolved through the relation's own row"
    );
    // A reader refuses a package with a dependency that no node of it has as its id.
    let ids: Vec<&Value> = nodes.iter().map(|node| &node["node_id"]).collect();
    for node in nodes {
        for dependency in node["dependencies"].as_array().expect("dependencies") {
            assert!(
                ids.contains(&dependency) || dependency["package"] != package["name"],
                "{} names a node the package does not have: {dependency}",
                node["node_id"]
            );
        }
    }
    let order = json!({"ordinal":0,"package":"example/shop","path":["model","object_type","ix://example/shop/Order"]});
    assert_eq!(relation["node_tag"], "correspondence");
    assert_eq!(relation["node_id"]["package"], "abstraction-rust-unit");
    let id_type = json!({"ordinal":0,"package":"abstraction-rust-unit","path":["bounded_domain","integer_range","min",{"node":1},"0","max","999"]});
    assert_eq!(relation["dependencies"], json!([id_type, order]));
    assert_eq!(
        relation["body"],
        json!({"term":"abstraction_relation","objects":[{
        "type":order,"rust_type":["store","Order"],"fields":[{"name":"id","rust_field":"id","view":{"type":id_type,"members":[]}}]
    }],"populations":[],"frames":[]})
    );
    let locations: Vec<_> = package["source_map"]
        .as_array()
        .expect("source map")
        .iter()
        .filter(|location| location["node_id"] == relation["node_id"])
        .collect();
    assert_eq!(
        locations.len(),
        1,
        "Link's exact authored name locates the relation"
    );
    assert_eq!(locations[0]["role"], "declaration");
    assert_eq!(
        locations[0]["regions"],
        json!([{"start":120,"end":124,"source":{"authority":"test","identity":"abstraction-rust-unit"}}])
    );
    assert_eq!(&positive_unit[120..124], "Link");
    let refusal = captured_backend(&corpus, "V1-BACK-021-refusal");
    assert_eq!(
        refusal["expected"],
        json!({"disposition":"refusal","code":"invalid_model_binding","cause":"malformed-declaration","details":{"locus":{
            "kind":"region","source":{"authority":"test","identity":"abstraction-rust-unit"},"start":153,"end":159
        }}})
    );
    let refusal_unit = positive_unit.replace("store::Order", "9lives");
    assert_eq!(
        &refusal_unit[153..159],
        "9lives",
        "the malformed segment itself, excluding quotes"
    );
    assert!(
        refusal["expected"].get("value").is_none(),
        "no checked relation accompanies the refusal"
    );
}

#[test]
#[trace("FR-336-AC-1")]
fn captured_backend_prove_values_preserve_selection_and_sibling_terminals() {
    let corpus = parsed(FIXTURE);
    for capability in ["V1-BACK-001", "V1-BACK-002", "V1-BACK-014"] {
        let count = corpus["vectors"]
            .as_array()
            .expect("vectors")
            .iter()
            .filter(|vector| vector["capability_id"] == capability)
            .count();
        assert_eq!(
            count, 4,
            "source/package positive and refusal for {capability}"
        );
        for class in ["positive", "refusal"] {
            let source = captured_backend(&corpus, &format!("{capability}-{class}-source"));
            let package = captured_backend(&corpus, &format!("{capability}-{class}-package"));
            assert_eq!(
                source["expected"], package["expected"],
                "whole public source/package output"
            );
            assert_eq!(
                source["subject"],
                json!({"consumer_type":"tool","operation":"prove"})
            );
            assert_eq!(source["expected"]["disposition"], "value");
            for vector in [source, package] {
                let (_, document) = backend_request(vector);
                let items = if class == "positive" {
                    json!([{"claim":"VV01","kind":"value-validity","backend":"value-checker"}])
                } else if capability == "V1-BACK-002" {
                    json!([
                        {"claim":"VV01","kind":"value-validity","backend":"value-checker"},
                        {"claim":"VV01","kind":"value-validity","backend":"absent"}
                    ])
                } else {
                    json!([{"claim":"VV01","kind":"value-validity","backend":"contract-checker"}])
                };
                assert_eq!(
                    document["request"]["items"], items,
                    "ordered actual prove items"
                );
                let returned = vector["expected"]["value"]["items"]
                    .as_array()
                    .expect("returned items");
                assert_eq!(
                    returned.len(),
                    items.as_array().expect("requested items").len()
                );
                for item in returned {
                    assert_eq!(item["claim_name"], "VV01");
                }
                if class == "positive" || capability == "V1-BACK-002" {
                    assert_eq!(returned[0]["request_index"], 0);
                    assert_eq!(returned[0]["accounting"]["request_index"], 0);
                    assert_eq!(returned[0]["accounting"]["settled_by"], "result");
                }
            }
        }
    }
    let terminal = json!({"backend":"value-checker","basis":{"type":"exhaustive"},
        "cause":null,"certification":"uncertified","result":"proved","settled_by":"result"});
    for route in ["source", "package"] {
        let positive = &captured_backend(&corpus, &format!("V1-BACK-001-positive-{route}"))["expected"]
            ["value"];
        assert_eq!(positive["format"], "filament-outcome/1");
        assert_eq!(positive["operation"], "prove");
        assert_eq!(positive["category"], "success");
        assert_eq!(
            positive["aggregate"],
            json!({"status":"complete","gaps":[]})
        );
        assert_eq!(positive["items"].as_array().expect("items").len(), 1);
        assert_eq!(positive["items"][0]["record"], terminal);
        assert_eq!(positive["items"][0]["request"]["backend"], "value-checker");
        assert_eq!(positive["items"][0]["request"]["kind"], "value-validity");
        assert_eq!(
            positive["items"][0]["request"]["candidates"],
            json!({"type":"set","backends":["value-checker"]})
        );
        for capability in ["V1-BACK-002", "V1-BACK-014"] {
            assert_eq!(
                positive,
                &captured_backend(&corpus, &format!("{capability}-positive-{route}"))["expected"]["value"],
                "shared capture, no invented second execution"
            );
        }
        let unsupported = &captured_backend(&corpus, &format!("V1-BACK-001-refusal-{route}"))["expected"]
            ["value"];
        assert_eq!(unsupported["category"], "unsupported");
        assert_eq!(
            unsupported["items"]
                .as_array()
                .expect("unsupported items")
                .len(),
            1
        );
        assert_eq!(
            unsupported["items"][0]["request"]["claim"],
            positive["items"][0]["request"]["claim"]
        );
        assert_eq!(
            unsupported["items"][0]["request"]["backend"],
            "contract-checker"
        );
        assert_eq!(
            unsupported["items"][0]["request"]["candidates"],
            json!({"type":"set","backends":[]})
        );
        assert_eq!(
            unsupported["items"][0]["record"],
            json!({"settled_by":"disposition","result":"unsupported",
            "diagnostic":{"code":"unsupported_projection","cause":"unsupported-requested-capability","detail":{"kind":"value-validity"}}})
        );
        assert_eq!(
            unsupported["items"][0]["accounting"],
            json!({"request_index":0,"settled_by":"disposition"})
        );
        assert_eq!(
            unsupported,
            &captured_backend(&corpus, &format!("V1-BACK-014-refusal-{route}"))["expected"]["value"]
        );
        let sibling = &captured_backend(&corpus, &format!("V1-BACK-002-refusal-{route}"))["expected"]
            ["value"];
        assert_eq!(sibling["category"], "refusal");
        assert_eq!(sibling["items"].as_array().expect("sibling items").len(), 2);
        assert_eq!(
            sibling["items"][0], positive["items"][0],
            "complete supported sibling is unchanged"
        );
        assert_eq!(sibling["items"][1]["request_index"], 1);
        assert_eq!(sibling["items"][1]["request"]["backend"], "absent");
        assert_eq!(
            sibling["items"][1]["request"]["claim"],
            positive["items"][0]["request"]["claim"]
        );
        assert_eq!(
            sibling["items"][1]["record"],
            json!({"settled_by":"disposition",
            "diagnostic":{"code":"invalid_capability","cause":"unknown-backend","detail":{"backend":"absent"}}})
        );
        assert_eq!(
            sibling["items"][1]["accounting"],
            json!({"request_index":1,"settled_by":"disposition"})
        );
        assert_eq!(
            sibling["aggregate"],
            json!({"status":"incomplete","gaps":[{"reason":"not-proved","request_index":1,"result":"invalid-request"}]})
        );
    }
}

#[test]
#[trace("FR-336-AC-1")]
fn captured_backend_runtime_values_keep_typed_source_and_package_results() {
    let corpus = parsed(FIXTURE);
    let count = corpus["vectors"]
        .as_array()
        .expect("vectors")
        .iter()
        .filter(|vector| vector["capability_id"] == "V1-BACK-004")
        .count();
    assert_eq!(
        count, 8,
        "all four families have source and package positive cases"
    );
    for (family, expected) in [
        ("boolean", json!({"type":"boolean","value":true})),
        (
            "integer",
            json!({"type":"integer","value":"12345678901234567890123"}),
        ),
        (
            "rational",
            json!({"type":"rational","numerator":"2","denominator":"3"}),
        ),
        (
            "collection",
            json!({"sequence":[{"integer":"3"},{"integer":"1"},{"integer":"2"}]}),
        ),
    ] {
        for route in ["source", "package"] {
            let positive = captured_backend(
                &corpus,
                &format!("V1-BACK-004-positive-{family}-{route}"),
            );
            assert_eq!(
                positive["subject"],
                json!({"consumer_type":"runtime","operation":"run"})
            );
            let completed = &positive["expected"]["value"];
            assert_eq!(completed["format"], "filament-outcome/1");
            assert_eq!(completed["operation"], "execute");
            assert_eq!(completed["category"], "success");
            assert_eq!(
                completed["result"],
                json!({"kind":"completed","value":expected})
            );
            let (_, positive_request) = backend_request(positive);
            assert!(positive_request["request"]["call"]
                .get("accounting")
                .is_none());
            assert!(positive_request["request"].get("engine").is_none());
        }
        let source = captured_backend(&corpus, &format!("V1-BACK-004-positive-{family}-source"));
        let package = captured_backend(&corpus, &format!("V1-BACK-004-positive-{family}-package"));
        assert_eq!(source["expected"], package["expected"], "typed output equality");
    }
}

#[test]
#[trace("FR-336-AC-1")]
fn captured_backend_exports_keep_complete_accounting_and_real_adverse_boundaries() {
    let corpus = parsed(FIXTURE);
    for capability in ["V1-BACK-010", "V1-BACK-011"] {
        let count = corpus["vectors"]
            .as_array()
            .expect("vectors")
            .iter()
            .filter(|vector| vector["capability_id"] == capability)
            .count();
        assert_eq!(count, 8, "both targets/routes have positive/adverse cases");
        for target in ["tla", "lean"] {
            for class in ["positive", "refusal"] {
                let source =
                    captured_backend(&corpus, &format!("{capability}-{class}-{target}-source"));
                let package =
                    captured_backend(&corpus, &format!("{capability}-{class}-{target}-package"));
                assert_eq!(
                    source["expected"], package["expected"],
                    "complete export result equality"
                );
                assert_eq!(
                    source["subject"],
                    json!({"consumer_type":"language","operation":"export"})
                );
                assert_eq!(
                    source["expected"]["value"]["kind"], "exported",
                    "owned adapter result, no fabricated outer envelope"
                );
            }
            for route in ["source", "package"] {
                let positive =
                    captured_backend(&corpus, &format!("{capability}-positive-{target}-{route}"));
                let adverse =
                    captured_backend(&corpus, &format!("{capability}-refusal-{target}-{route}"));
                let export = &positive["expected"]["value"]["export"];
                let failed = &adverse["expected"]["value"]["export"];
                assert_eq!(export["status"], "assembled");
                assert_eq!(export["target_family"], target);
                let profile = if target == "tla" {
                    "filament.output.tla2/v1"
                } else {
                    "filament.output.lean4/v1"
                };
                assert_eq!(export["mapping_profile_id"], profile);
                assert_eq!(export["package"]["target_profile"], profile);
                let records = export["records"].as_array().expect("complete accounting");
                assert_eq!(records.len(), 1);
                assert!(failed.get("package").is_none());
                assert!(failed.get("target_text").is_none());
                let (_, mut positive_request) = backend_request(positive);
                let (_, mut adverse_request) = backend_request(adverse);
                if capability == "V1-BACK-010" {
                    let (length, regions) = if target == "tla" {
                        (2621, json!([[2319, 2397], [2581, 2614]]))
                    } else {
                        (5307, json!([[4601, 4739], [4923, 5009], [5193, 5251]]))
                    };
                    assert_eq!(
                        export["target_text"].as_str().expect("target text").len(),
                        length
                    );
                    assert_eq!(
                        records[0],
                        json!({"obligation":"Low","disposition":"preserved","conditions":[],"causes":[],"regions":regions})
                    );
                    assert_eq!(failed["status"], "incomplete");
                    assert_eq!(failed["records"], json!([]));
                    assert_eq!(
                        failed["cause"],
                        json!({"type":"limit-reached","limit":"output_bytes","setting":"export.output_bytes","value":length-1})
                    );
                    assert!(
                        positive_request["request"]["export"]
                            .get("limits")
                            .is_none()
                    );
                    assert_eq!(
                        adverse_request["request"]["export"]["limits"],
                        json!({"export.output_bytes":length-1})
                    );
                    adverse_request["request"]["export"]
                        .as_object_mut()
                        .expect("export")
                        .remove("limits");
                } else {
                    assert_eq!(records[0]["obligation"], "SlowEnough");
                    assert_eq!(records[0]["disposition"], "unrepresented");
                    assert_eq!(records[0]["conditions"], json!([]));
                    assert_eq!(records[0]["regions"], json!([]));
                    let causes = records[0]["causes"]
                        .as_array()
                        .expect("unrepresented causes");
                    assert_eq!(causes.len(), 2);
                    for cause in causes {
                        assert_eq!(cause["kind"], "target-unrepresentable");
                        assert_eq!(cause["target"], target);
                        assert!(cause["locus"].is_object());
                    }
                    assert_eq!(failed["status"], "refused");
                    assert_eq!(failed["records"], export["records"]);
                    assert_eq!(failed["refusal"]["code"], "unsupported_projection");
                    assert_eq!(failed["refusal"]["cause"], "below-fidelity-floor");
                    assert_eq!(
                        failed["refusal"]["failing"], export["records"],
                        "the actual unrepresented obligation names the failure"
                    );
                    assert_eq!(
                        positive_request["request"]["export"]["minimum_fidelity"],
                        "any"
                    );
                    assert!(
                        adverse_request["request"]["export"]
                            .get("minimum_fidelity")
                            .is_none()
                    );
                    positive_request["request"]["export"]
                        .as_object_mut()
                        .expect("export")
                        .remove("minimum_fidelity");
                }
                assert_eq!(
                    positive_request, adverse_request,
                    "one real negative boundary changes"
                );
            }
        }
    }
}

#[test]
#[trace("FR-336-AC-1")]
fn captured_backend_vectors_list_the_exact_public_request_file_closure() {
    let corpus = parsed(FIXTURE);
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("proposals/conformance-corpus-v1/fixtures");
    let cases: Vec<_> = corpus["vectors"]
        .as_array()
        .expect("vectors")
        .iter()
        .filter(|vector| {
            CAPTURED_BACKEND_IDS.contains(&vector["capability_id"].as_str().expect("capability"))
        })
        .collect();
    assert_eq!(cases.len(), 44, "only the six captured capability families");
    for vector in cases {
        let (request_path, document) = backend_request(vector);
        let request = &document["request"];
        let capability = vector["capability_id"].as_str().expect("capability");
        let id = vector["id"].as_str().expect("id");
        let class = vector["class"].as_str().expect("class");
        assert!(id.starts_with(&format!("{capability}-{class}-")));
        let (consumer, operation, format) = match capability {
            "V1-BACK-001" | "V1-BACK-002" | "V1-BACK-014" => ("tool", "prove", "native-prove/1"),
            "V1-BACK-004" => ("runtime", "run", "native-run/1"),
            "V1-BACK-010" | "V1-BACK-011" => ("language", "export", "native-run/1"),
            _ => panic!("unexpected captured capability {capability}"),
        };
        assert_eq!(
            vector["subject"],
            json!({"consumer_type":consumer,"operation":operation})
        );
        assert_eq!(document["format"], format);
        if id.ends_with("-source") {
            assert!(
                request.get("package").is_none(),
                "{id} is exclusively source"
            );
            assert!(
                !request["program"]["source"]["file"]
                    .as_str()
                    .expect("source file")
                    .is_empty()
            );
        } else {
            assert!(id.ends_with("-package"), "{id} names its route");
            assert!(
                request.get("program").is_none(),
                "{id} is exclusively package"
            );
            let package = request["package"].as_object().expect("package arm");
            if operation == "prove" {
                assert_eq!(package.len(), 1, "prove uses its directory handoff");
                assert!(
                    !package["directory"]
                        .as_str()
                        .expect("handoff directory")
                        .is_empty()
                );
            } else {
                assert!(!package["file"].as_str().expect("package file").is_empty());
                assert!(!package.contains_key("directory"));
                if operation == "export" {
                    assert!(
                        !package["equality"]
                            .as_str()
                            .expect("package equality")
                            .is_empty()
                    );
                } else {
                    assert_eq!(package.len(), 1, "run uses the package-file arm");
                }
            }
        }
        let directory = request_path.parent().expect("request directory");
        let paths: Vec<_> = vector["input"]["files"]
            .as_array()
            .expect("files")
            .iter()
            .map(|file| PathBuf::from(file["path"].as_str().expect("file path")))
            .collect();
        let listed: BTreeSet<_> = paths.iter().cloned().collect();
        assert_eq!(paths.len(), listed.len(), "listed paths unique");
        for path in &listed {
            assert!(path.is_relative());
            assert!(
                !path
                    .components()
                    .any(|part| matches!(part, Component::ParentDir))
            );
            assert!(root.join(path).is_file(), "{} exists", path.display());
        }
        let mut required = BTreeSet::from([request_path.clone()]);
        for file in [
            request["program"]["source"]["file"].as_str(),
            request["package"]["file"].as_str(),
            request["package"]["equality"].as_str(),
        ]
        .into_iter()
        .flatten()
        {
            required.insert(directory.join(file));
        }
        for model in request["models"].as_array().expect("models") {
            required.insert(directory.join(model["source"]["file"].as_str().expect("model file")));
        }
        if let Some(handoff) = request["package"]["directory"].as_str() {
            let handoff = directory.join(handoff);
            for file in [
                "checked-package.json",
                "dependencies.json",
                "equality.json",
                "identities.json",
                "inventory.json",
                "selection.json",
            ] {
                required.insert(handoff.join(file));
            }
            let selection: Value = serde_json::from_slice(
                &std::fs::read(root.join(&handoff).join("selection.json")).expect("real selection"),
            )
            .expect("selection JSON");
            required.insert(
                handoff.join(
                    selection["package"]["unit"]
                        .as_str()
                        .expect("selected source"),
                ),
            );
        }
        assert!(request.get("libraries").is_none());
        assert!(request.get("documents").is_none());
        assert_eq!(
            listed, required,
            "{} has every exact transitive input, including package equality",
            vector["id"]
        );
    }
}

#[test]
#[trace("FR-336-AC-1")]
fn backend_vectors_001_to_024_have_pairs_or_recorded_gaps() {
    let corpus = parsed(FIXTURE);
    let vectors = corpus["vectors"].as_array().expect("vectors are an array");
    let primary: Vec<&str> = corpus["coverage"]["primary"]
        .as_array()
        .expect("primary coverage is an array")
        .iter()
        .filter_map(|entry| entry["capability_id"].as_str())
        .collect();
    let inventory = v1_capabilities("V1-BACK-");
    assert_eq!(inventory.len(), 25, "V1-BACK inventory count");
    let readme = include_str!("../proposals/conformance-corpus-v1/README.md");

    // Every id 001..=024 is either a pair or a gap, never both or neither.
    for number in 1..=24 {
        let id = format!("V1-BACK-{number:03}");
        assert!(inventory.contains(&id), "{id} is an inventory row");
        let paired = BACK_PAIR_IDS.contains(&id.as_str());
        let gap = BACK_GAP_IDS.contains(&id.as_str());
        assert!(paired ^ gap, "{id} is exactly one of pair or gap");
        assert_eq!(primary.contains(&id.as_str()), paired, "{id} primary entry");
    }

    for capability in BACK_PAIR_IDS {
        let cases: Vec<_> = vectors
            .iter()
            .filter(|vector| vector["capability_id"] == *capability)
            .collect();
        for class in ["positive", "refusal"] {
            assert!(
                cases.iter().any(|vector| vector["class"] == class),
                "{capability} has a {class} vector"
            );
        }
        for vector in cases {
            let id = vector["id"].as_str().expect("vector id");
            let expected = &vector["expected"];
            if vector["class"] == "refusal" {
                if CAPTURED_BACKEND_IDS.contains(capability) {
                    assert_eq!(expected["disposition"], "value", "{id}");
                    let value = &expected["value"];
                    match vector["subject"]["operation"].as_str().expect("operation") {
                        "prove" | "run" => {
                            assert_eq!(value["format"], "filament-outcome/1", "{id}")
                        }
                        "export" => assert_eq!(value["kind"], "exported", "{id}"),
                        operation => panic!("unexpected backend command {operation}: {id}"),
                    }
                } else {
                    assert_eq!(expected["disposition"], "refusal", "{id}");
                }
            }
            if expected["disposition"] == "refusal" {
                for member in ["code", "cause"] {
                    assert!(
                        expected[member]
                            .as_str()
                            .is_some_and(|value| !value.is_empty()),
                        "{id} has a nonempty {member}"
                    );
                }
                assert!(
                    is_located(vector),
                    "{id} has a locus or, for a result read, a member"
                );
            }
        }
    }

    // A gap has no vector or primary entry and remains in the gap table.
    for gap in BACK_GAP_IDS {
        assert!(
            !vectors.iter().any(|vector| vector["capability_id"] == *gap),
            "{gap} has no guessed vector"
        );
        readme
            .lines()
            .find(|line| line.starts_with(&format!("| {gap} |")))
            .unwrap_or_else(|| panic!("{gap} is recorded in a README gap table"));
    }

    // No vector may claim the removed unrouted-verb refusal.
    assert!(
        !vectors
            .iter()
            .any(|vector| vector["expected"]["cause"] == "operation-not-routed"),
        "prove and generate are routed; no vector expects operation-not-routed"
    );
}

/// Section 8 rows with no grounded vector; each has primary coverage and is
/// recorded in the gap table instead of a guessed pair.
fn section_8_gaps() -> [&'static str; 7] {
    [
        "V1-EVID-001",
        "V1-EVID-006",
        "V1-TOOL-001",
        "V1-TOOL-005",
        "V1-TOOL-006",
        "V1-TOOL-007",
        "V1-TOOL-008",
    ]
}

/// The published protocol questions use the public request route and only
/// compare the semantic members whose values the authored cases derive.
#[test]
#[trace("FR-336-AC-1")]
fn protocol_analysis_vectors_use_public_requests_and_semantic_oracles() {
    let corpus = parsed(FIXTURE);
    let vectors = corpus["vectors"].as_array().expect("vectors");
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("proposals/conformance-corpus-v1/fixtures");
    for (number, kind) in [("027", "local-projection"), ("028", "realizability")] {
        let capability = format!("V1-PROT-{number}");
        let cases: Vec<_> = vectors
            .iter()
            .filter(|vector| vector["capability_id"] == capability)
            .collect();
        assert_eq!(
            cases.len(),
            3,
            "{capability} has no unsupported-construct oracle"
        );
        for (class, label) in [
            ("positive", "proved"),
            ("refusal", "refuted"),
            ("incomplete", "inconclusive"),
        ] {
            let vector = cases.iter().find(|v| v["class"] == class).expect(class);
            assert_eq!(
                vector["subject"],
                json!({"consumer_type": "tool", "operation": "protocol-analysis"})
            );
            assert_eq!(vector["expected"]["disposition"], "value");
            let value = &vector["expected"]["value"];
            assert_eq!(value["label"], label);
            assert_eq!(value.as_object().expect("projection").len(), 5);
            let files = vector["input"]["files"].as_array().expect("files");
            for file in files {
                assert!(root.join(file["path"].as_str().expect("path")).is_file());
            }
            let input = files
                .iter()
                .find(|file| file["kind"] == "input")
                .expect("request");
            let request: Value = serde_json::from_slice(
                &std::fs::read(root.join(input["path"].as_str().expect("request path")))
                    .expect("request bytes"),
            )
            .expect("request JSON");
            assert_eq!(request["format"], "native-analyze/1");
            let request = &request["request"];
            assert_eq!(request["program"]["source"]["identity"], "pkg");
            assert_eq!(request["require_certified"], false);
            assert_eq!(request["items"].as_array().expect("one item").len(), 1);
            let item = &request["items"][0];
            assert_eq!(item["kind"], kind);
            assert_eq!(item["temporal"]["profile"], "bounded-static");
            if number == "028" {
                assert_eq!(item["options"]["environment"], "[]");
                assert_eq!(
                    item["options"]["role_knowledge"],
                    if class == "incomplete" { "null" } else { "[]" }
                );
            } else {
                assert_eq!(item["options"], json!({"role": "Warehouse"}));
            }
            match (number, class) {
                ("027", "refusal") => {
                    assert_eq!(value["counterexample_kind"], "projection");
                    let node: Value = serde_json::from_str(
                        value["deciding_element"].as_str().expect("node text"),
                    )
                    .expect("node identity");
                    assert_eq!(
                        node["path"],
                        json!(["Flow", "run", "Main", "Decide", "Ship", "PickedUp"])
                    );
                    assert_eq!(value["trace_position"], "1");
                    assert!(value["cause"].is_null());
                }
                ("028", "refusal") => {
                    assert_eq!(value["counterexample_kind"], "indistinguishable-histories");
                    let node: Value = serde_json::from_str(
                        value["deciding_element"].as_str().expect("node text"),
                    )
                    .expect("node identity");
                    assert_eq!(node["path"], json!(["Flow", "finish", "Done"]));
                    assert_eq!(value["trace_position"], "2");
                    assert!(value["cause"].is_null());
                }
                (_, _) => {
                    for member in ["counterexample_kind", "deciding_element", "trace_position"] {
                        assert!(
                            value[member].is_null(),
                            "{capability} {class} has no {member}"
                        );
                    }
                    if class == "incomplete" {
                        let expected = if number == "027" {
                            assert_eq!(item["temporal"]["max_depth"], 1);
                            json!({"kind": "bound-reached", "depth": 1})
                        } else {
                            json!({"kind": "premise-not-stated"})
                        };
                        assert_eq!(value["cause"], expected);
                    } else {
                        assert!(value["cause"].is_null());
                    }
                }
            }
        }
    }
}

/// The CST pair requires explicit source-owned recoveries without fixing a
/// parser's insertion or deletion strategy.
#[test]
#[trace("FR-336-AC-1")]
fn cst_vectors_require_recovery_without_prescribing_an_edit_strategy() {
    let corpus = parsed(FIXTURE);
    let vectors = corpus["vectors"].as_array().expect("vectors");
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("proposals/conformance-corpus-v1/fixtures");
    let mut sources = Vec::new();
    for class in ["positive", "refusal"] {
        let vector = vectors
            .iter()
            .find(|vector| vector["id"] == format!("V1-TOOL-003-{class}"))
            .expect(class);
        assert_eq!(
            vector["subject"],
            json!({"consumer_type": "tool", "operation": "parse-cst"})
        );
        assert_eq!(vector["expected"]["disposition"], "value");
        let value = &vector["expected"]["value"];
        assert_eq!(value.as_object().expect("CST projection").len(), 3);
        assert_eq!(value["round_trip_identical"], true);
        assert_eq!(value["recovered"], class == "refusal");
        assert_eq!(value["recovery_loci_valid"], true);
        let files = vector["input"]["files"].as_array().expect("files");
        assert_eq!(files.len(), 1);
        assert_eq!(files[0]["kind"], "source");
        let source = std::fs::read_to_string(root.join(files[0]["path"].as_str().expect("path")))
            .expect("source bytes");
        if class == "positive" {
            assert!(source.starts_with("// retained comment\n"));
        }
        sources.push(source);
    }
    assert_eq!(sources[0], format!("{}}}\n", sources[1]));
}

/// Every section-8 id has a primary row; grounded ids have positive and
/// refusal vectors, and the remaining seven have gap-table entries.
#[test]
#[trace("FR-336-AC-1")]
fn section_8_capabilities_are_grounded_or_recorded_gaps() {
    let corpus = parsed(FIXTURE);
    let vectors = corpus["vectors"].as_array().expect("vectors are an array");
    let primary: Vec<&str> = corpus["coverage"]["primary"]
        .as_array()
        .expect("primary coverage is an array")
        .iter()
        .filter_map(|row| row["capability_id"].as_str())
        .collect();
    let gaps = section_8_gaps();
    let tracking = include_str!("../proposals/conformance-corpus-v1/README.md");

    let mut inventory = v1_capabilities("V1-EVID-");
    inventory.extend(v1_capabilities("V1-TOOL-"));
    assert_eq!(inventory.len(), 7 + 11, "section 8 inventory count");

    for capability in &inventory {
        let cases: Vec<_> = vectors
            .iter()
            .filter(|vector| vector["capability_id"] == capability.as_str())
            .collect();
        if gaps.contains(&capability.as_str()) {
            assert!(
                primary.contains(&capability.as_str()) && cases.is_empty(),
                "{capability} has primary coverage and no guessed vector"
            );
            tracking
                .lines()
                .find(|line| line.starts_with(&format!("| {capability} |")))
                .unwrap_or_else(|| panic!("{capability} records its gap"));
        } else {
            assert!(
                primary.contains(&capability.as_str()),
                "{capability} is in coverage.primary"
            );
            for class in ["positive", "refusal"] {
                assert!(
                    cases.iter().any(|vector| vector["class"] == class),
                    "{capability} has a {class} vector"
                );
            }
        }
    }
    assert_eq!(
        inventory
            .iter()
            .filter(|id| !gaps.contains(&id.as_str()))
            .count(),
        11,
        "TOOL-003 joins the ten previously grounded section-8 capabilities"
    );
    let residuals = tracking
        .split("| Capability | Residual |")
        .nth(1)
        .expect("residual table")
        .split("\n## ")
        .next()
        .expect("residual table rows");
    for capability in ["V1-EVID-003", "V1-TOOL-012"] {
        residuals
            .lines()
            .find(|line| line.starts_with(&format!("| {capability} |")))
            .unwrap_or_else(|| panic!("{capability} records its residual"));
    }
}

/// A refusal in a V1-TOOL or V1-EVID vector names a nonempty
/// code, cause and locus; an `unsupported_operation` refusal also names its
/// flip key. This is a STD-707 corpus rule, not a per-capability FR-336-AC-1
/// criterion, so it carries no trace tag.
#[test]
fn tool_refusals_name_code_cause_locus_and_flip_key() {
    let corpus = parsed(FIXTURE);
    let tracking = include_str!("../proposals/conformance-corpus-v1/README.md");
    for vector in corpus["vectors"].as_array().expect("vectors") {
        let capability = vector["capability_id"].as_str().expect("capability id");
        if !(capability.starts_with("V1-TOOL-") || capability.starts_with("V1-EVID-")) {
            continue;
        }
        let id = vector["id"].as_str().expect("vector id");
        let expected = &vector["expected"];
        if expected["disposition"] != "refusal" {
            continue;
        }
        for member in ["code", "cause"] {
            assert!(
                expected[member].as_str().is_some_and(|v| !v.is_empty()),
                "{id} has a nonempty {member}"
            );
        }
        assert!(
            is_located(vector),
            "{id} has a locus or, for a result read, a member"
        );
        if expected["code"] == "unsupported_operation" {
            assert!(
                tracking.lines().any(|line| line.contains(id)
                    && ["QSL-", "STD-"].iter().any(|key| line.contains(key))),
                "{id} records the key that removes its refusal"
            );
        }
    }
}

/// The gate and corpus-qualification capabilities carry typed documents as
/// `input` files and value dispositions: each has one primary row, a positive
/// and a refusal vector, only existing input files (the corpus itself may be
/// listed by its own name) and, for gates, a verdict and an exit code.
#[test]
#[trace("FR-336-AC-1")]
fn gate_and_corpus_qualification_vectors_are_grounded() {
    let corpus = parsed(FIXTURE);
    let vectors = corpus["vectors"].as_array().expect("vectors");
    let primary = corpus["coverage"]["primary"].as_array().expect("primary");
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("proposals/conformance-corpus-v1/fixtures");
    for capability in ["V1-TOOL-011", "V1-TOOL-012", "V1-EVID-003", "V1-EVID-004"] {
        assert_eq!(
            primary
                .iter()
                .filter(|row| row["capability_id"] == capability)
                .count(),
            1,
            "{capability} has one primary row"
        );
        let cases: Vec<_> = vectors
            .iter()
            .filter(|vector| vector["capability_id"] == capability)
            .collect();
        for class in ["positive", "refusal"] {
            assert!(
                cases.iter().any(|vector| vector["class"] == class),
                "{capability} has a {class} vector"
            );
        }
        for vector in cases {
            let id = vector["id"].as_str().expect("id");
            let operation = vector["subject"]["operation"].as_str().expect("operation");
            assert_eq!(vector["subject"]["consumer_type"], "tool", "{id}");
            assert!(
                ["refinement-gate", "qualify-corpus"].contains(&operation),
                "{id} names a gate or corpus-qualification operation"
            );
            assert_eq!(vector["expected"]["disposition"], "value", "{id}");
            let value = &vector["expected"]["value"];
            assert!(value.is_object(), "{id} expects a typed result");
            if operation == "refinement-gate" {
                assert!(value["verdict"].is_string(), "{id} has a verdict");
                assert!(value["exit"].is_u64(), "{id} has an exit code");
            }
            let files = vector["input"]["files"].as_array().expect("files");
            assert!(
                files.iter().any(|file| file["kind"] == "input"),
                "{id} lists its request"
            );
            for file in files {
                let path = file["path"].as_str().expect("path");
                assert!(
                    path == "complete-v1.json" || path.starts_with("inputs/"),
                    "{id} lists {path} under inputs/ or the corpus itself"
                );
                assert!(root.join(path).is_file(), "{id} input {path} exists");
            }
        }
    }
}

/// Each `tool` / `read-result` capability has one primary row, a positive and
/// a refusal vector, existing input files, a whole-document positive value and
/// a refusal that names its member (README "Result-reader vectors").
#[test]
#[trace("FR-336-AC-1")]
fn read_result_capabilities_have_one_primary_row_and_complete_pairs() {
    let corpus = parsed(FIXTURE);
    let vectors = corpus["vectors"].as_array().expect("vectors are an array");
    let primary = corpus["coverage"]["primary"].as_array().expect("primary");
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("proposals/conformance-corpus-v1/fixtures");
    for capability in [
        "V1-BACK-015",
        "V1-BACK-016",
        "V1-EVID-007",
        "V1-EVID-008",
        "V1-EVID-009",
    ] {
        assert_eq!(
            primary
                .iter()
                .filter(|row| row["capability_id"] == capability)
                .count(),
            1,
            "{capability} has one primary row"
        );
        let cases: Vec<_> = vectors
            .iter()
            .filter(|vector| vector["capability_id"] == capability)
            .collect();
        for class in ["positive", "refusal"] {
            assert!(
                cases.iter().any(|vector| vector["class"] == class),
                "{capability} has a {class} vector"
            );
        }
        for vector in cases {
            let id = vector["id"].as_str().expect("vector id");
            assert_eq!(vector["subject"]["operation"], "read-result", "{id}");
            let files = vector["input"]["files"].as_array().expect("files");
            assert_eq!(files.len(), 1, "{id} lists one result document");
            let path = root.join(files[0]["path"].as_str().expect("path"));
            let bytes = std::fs::read(&path).unwrap_or_else(|_| panic!("{id}: input exists"));
            let expected = &vector["expected"];
            if vector["class"] == "positive" {
                assert_eq!(expected["disposition"], "value", "{id}");
                let document: Value = serde_json::from_slice(&bytes).expect("document");
                assert_eq!(expected["value"], document, "{id}: read-back equality");
            } else {
                assert_eq!(expected["disposition"], "refusal", "{id}");
                assert!(is_located(vector), "{id} names its member");
            }
        }
    }
}

/// V1-EVID-001 and V1-EVID-006 are decided (FR-310, FR-312) but have no
/// corpus consumer. They have primary rows and no vectors; their input
/// fixtures exist and parse.
#[test]
fn decided_evidence_rows_are_held_for_their_consumer() {
    let corpus = parsed(FIXTURE);
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("proposals/conformance-corpus-v1/fixtures/inputs");
    for (capability, files) in [
        (
            "V1-EVID-001",
            [
                "evid-001-positive.json",
                "evid-001-refusal.json",
                "evid-001-unresolved-cycle.json",
            ]
            .as_slice(),
        ),
        (
            "V1-EVID-006",
            [
                "evid-006-positive.json",
                "evid-006-positive-redacted.json",
                "evid-006-refusal-verdict.json",
                "evid-006-refusal-domain.json",
            ]
            .as_slice(),
        ),
    ] {
        assert!(
            corpus["vectors"]
                .as_array()
                .expect("vectors")
                .iter()
                .all(|v| v["capability_id"] != capability),
            "{capability} has no vector"
        );
        let primary: Vec<_> = corpus["coverage"]["primary"]
            .as_array()
            .expect("primary")
            .iter()
            .filter(|row| row["capability_id"] == capability)
            .collect();
        assert_eq!(primary.len(), 1, "{capability} has one primary row");
        assert_eq!(
            primary[0]["applicability"]["consumer_types"],
            json!(["tool"])
        );
        for file in files {
            let bytes = std::fs::read(root.join(file)).expect("held fixture exists");
            assert!(
                serde_json::from_slice::<Value>(&bytes).is_ok(),
                "{file} parses"
            );
        }
    }
}

/// V1-PROT-018 still lacks a grounded activation oracle. The supplied
/// relationship replay pair closes the former V1-PROT-007 input gap.
#[test]
#[trace("FR-336-AC-1", "FR-059-AC-2")]
fn protocol_rows_without_grounded_oracles_are_recorded_gaps() {
    let corpus = parsed(FIXTURE);
    let readme = include_str!("../proposals/conformance-corpus-v1/README.md");
    {
        let capability = "V1-PROT-018";
        assert!(
            corpus["vectors"]
                .as_array()
                .expect("vectors")
                .iter()
                .all(|v| v["capability_id"] != capability),
            "{capability} has no guessed vector"
        );
        assert!(
            corpus["coverage"]["primary"]
                .as_array()
                .expect("primary")
                .iter()
                .all(|r| r["capability_id"] != capability),
            "{capability} has no primary row"
        );
        readme
            .lines()
            .find(|line| line.starts_with(&format!("| {capability} |")))
            .unwrap_or_else(|| panic!("{capability} has a README gap row"));
    }
    for capability in [
        "V1-PROT-002",
        "V1-PROT-003",
        "V1-PROT-006",
        "V1-PROT-007",
        "V1-PROT-008",
        "V1-PROT-015",
    ] {
        let rows = corpus["vectors"]
            .as_array()
            .expect("vectors")
            .iter()
            .filter(|v| v["capability_id"] == capability)
            .count();
        assert!(rows >= 2, "{capability} is grounded by a pair");
        assert!(
            !readme
                .lines()
                .any(|l| l.starts_with(&format!("| {capability} |"))),
            "{capability} is not a gap row"
        );
    }
    // Each authored outcome identifies the misordered Placed to Got
    // communication at its own expected witness positions (FR-059-AC-2).
    for (id, witness) in [
        ("V1-PROT-008-refusal", json!([0, 3])),
        ("V1-PROT-015-refusal", json!([3, 0])),
    ] {
        let vector = corpus["vectors"]
            .as_array()
            .expect("vectors")
            .iter()
            .find(|v| v["id"] == id)
            .expect(id);
        let item = &vector["expected"]["value"]["items"][0];
        assert_eq!(item["global"]["label"], "refuted", "{id}");
        assert!(
            item["obligations"]
                .as_array()
                .expect("obligations")
                .iter()
                .any(|o| {
                    o["obligation"]["kind"] == "causal-order"
                        && o["obligation"]["node"] == "Flow::Main::Placed -> Flow::Main::Got"
                        && o["verdict"] == "violated"
                        && o["cause"] == "misordered"
                        && o["witness"] == witness
                }),
            "{id} names the misordered Placed to Got communication"
        );
    }
}

/// Native protocol-analysis vectors retain full outcomes and only project
/// FR-336's three non-normative exploration counts to zero placeholders.
#[test]
#[trace("FR-336-AC-1")]
fn protocol_lifecycle_and_capacity_vectors_have_complete_oracles() {
    let corpus = parsed(FIXTURE);
    let vectors = corpus["vectors"].as_array().expect("vectors");
    let cases = [
        ("V1-PROT-012-positive", "proved"),
        ("V1-PROT-012-refusal", "refuted"),
        ("V1-PROT-013-positive", "proved"),
        ("V1-PROT-013-refusal", "refuted"),
    ];
    for (id, result) in cases {
        let vector = vectors
            .iter()
            .find(|vector| vector["id"] == id)
            .unwrap_or_else(|| panic!("{id} exists"));
        assert_eq!(vector["expected"]["disposition"], "value", "{id}");
        let outcome = &vector["expected"]["value"];
        assert_eq!(outcome["format"], "filament-outcome/1", "{id}");
        assert_eq!(outcome["operation"], "analyze", "{id}");
        assert_eq!(
            outcome.as_object().expect("whole outcome").len(),
            10,
            "{id}"
        );
        let items = outcome["items"].as_array().expect("one item");
        assert_eq!(items.len(), 1, "{id}");
        let item = &items[0];
        assert_eq!(item["record"]["result"], result, "{id}");
        let exploration = item["exploration"].as_object().expect("exploration");
        for count in ["states", "transitions", "automaton_states"] {
            assert_eq!(
                exploration[count], "0",
                "{id} comparison placeholder for {count}"
            );
        }
        assert!(
            item["request"]["temporal"]["subject"]["protocol"].is_object(),
            "{id}"
        );
        if result == "refuted" && id == "V1-PROT-012-refusal" {
            let counterexample = &item["counterexample"];
            assert_eq!(counterexample["kind"], "deadlock", "{id}");
            assert_eq!(
                counterexample["blocked"][0]["cause"]["type"], "no-role-instance",
                "{id}"
            );
            assert_eq!(counterexample["blocked"][0]["cause"]["role"], "w", "{id}");
            assert_eq!(
                counterexample["blocked"][0]["rest"]["node"], "Main/Tx",
                "{id}"
            );
            assert_eq!(item["replay"]["reproduced"], true, "{id}");
        }
        if result == "refuted" && id == "V1-PROT-013-refusal" {
            let counterexample = &item["counterexample"];
            assert_eq!(counterexample["kind"], "deadlock", "{id}");
            assert_eq!(
                counterexample["blocked"][0]["cause"]["type"], "full-queue",
                "{id}"
            );
            assert_eq!(
                counterexample["blocked"][0]["cause"]["channel"], "P::ch",
                "{id}"
            );
            assert_eq!(
                counterexample["blocked"][0]["rest"]["node"], "Main/B",
                "{id}"
            );
            assert_eq!(
                counterexample["prefix"][0]["transition"]["node"], "Main/A",
                "{id}"
            );
            assert_eq!(item["replay"]["reproduced"], true, "{id}");
        }
    }
    let readme = include_str!("../proposals/conformance-corpus-v1/README.md");
    for capability in ["V1-PROT-012", "V1-PROT-013"] {
        assert!(
            !readme
                .lines()
                .any(|line| line.starts_with(&format!("| {capability} |"))),
            "{capability} is no longer listed as a gap"
        );
    }
}

/// The loop proof vectors cover both obligations, both counterexample causes,
/// a bounded incomplete exploration and the ill-typed variant refusal.
#[test]
#[trace("FR-171-AC-6")]
fn protocol_loop_vectors_have_complete_oracles() {
    let corpus = parsed(FIXTURE);
    let vectors = corpus["vectors"].as_array().expect("vectors");
    let vector = |id: &str| {
        vectors
            .iter()
            .find(|vector| vector["id"] == id)
            .unwrap_or_else(|| panic!("{id} exists"))
    };

    let positive = vector("V1-PROT-014-positive");
    let outcome = &positive["expected"]["value"];
    assert_eq!(positive["subject"]["operation"], "analyze");
    assert_eq!(outcome["format"], "filament-outcome/1");
    assert_eq!(outcome["operation"], "analyze");
    let items = outcome["items"].as_array().expect("two loop items");
    assert_eq!(items.len(), 2);
    let assert_loop_anchor = |item: &Value| {
        assert_eq!(
            item["request"]["claim"]["occurrence"]["role"],
            "declaration"
        );
        assert_eq!(item["request"]["claim"]["occurrence"]["ordinal"], 0);
    };
    for (item, kind) in items.iter().zip(["loop-invariant", "loop-termination"]) {
        assert_eq!(item["record"]["result"], "proved");
        assert_eq!(item["request"]["temporal"]["item_kind"], kind);
        assert_loop_anchor(item);
        for count in ["states", "transitions", "automaton_states"] {
            assert!(
                item["exploration"][count].as_str().is_some(),
                "{kind}/{count}"
            );
        }
    }

    for (id, item_kind, failure) in [
        (
            "V1-PROT-014-termination-refuted",
            "loop-termination",
            "variant-did-not-decrease",
        ),
        (
            "V1-PROT-014-invariant-refuted",
            "loop-invariant",
            "invariant-false",
        ),
    ] {
        let outcome = &vector(id)["expected"]["value"];
        assert_eq!(outcome["category"], "violation", "{id}");
        let item = &outcome["items"][0];
        assert_eq!(item["record"]["result"], "refuted", "{id}");
        assert_eq!(item["request"]["temporal"]["item_kind"], item_kind, "{id}");
        assert_loop_anchor(item);
        assert_eq!(
            item["counterexample"]["loop_proof"]["failure"], failure,
            "{id}"
        );
        assert_eq!(item["replay"]["reproduced"], true, "{id}");
    }

    let incomplete = &vector("V1-PROT-014-incomplete")["expected"]["value"];
    assert_eq!(incomplete["category"], "incomplete");
    for item in incomplete["items"]
        .as_array()
        .expect("both loop obligations")
    {
        assert_eq!(item["record"]["result"], "incomplete");
        assert_eq!(item["record"]["cause"]["limit"], "max_states");
        assert_eq!(item["request"]["temporal"]["limits"]["max_states"], 1);
        assert_loop_anchor(item);
    }

    let ill_typed = &vector("V1-PROT-014-ill-typed")["expected"]["value"];
    assert_eq!(ill_typed["category"], "refusal");
    assert_eq!(ill_typed["diagnostics"][0]["code"], "ill_typed");
    assert_eq!(ill_typed["diagnostics"][0]["cause"], "type-mismatch");
    assert_eq!(ill_typed["diagnostics"][0]["locus"]["kind"], "region");
}

/// Every protocol capability is either a published positive/adverse pair or
/// an explicit README gap, never silently omitted or claimed both ways.
#[test]
#[trace("FR-336-AC-1", "FR-059-AC-9", "FR-059-AC-11")]
fn every_protocol_capability_has_vectors_or_a_documented_gap() {
    let corpus = parsed(FIXTURE);
    let vectors = corpus["vectors"].as_array().expect("vectors are an array");
    let primary = corpus["coverage"]["primary"]
        .as_array()
        .expect("primary coverage is an array");
    let readme = include_str!("../proposals/conformance-corpus-v1/README.md");
    let capabilities = v1_capabilities("V1-PROT-");
    assert_eq!(capabilities.len(), 31, "protocol inventory count");

    for capability in capabilities {
        let adverse_class = protocol_adverse_class(&capability, readme);
        let required_adverse_class = adverse_class.unwrap_or("refusal");
        assert!(
            RECORDING_PROTOCOL_ADVERSE_CLASSES.contains(&required_adverse_class),
            "{capability} uses a closed recording-protocol adverse class"
        );
        let cases: Vec<_> = vectors
            .iter()
            .filter(|vector| vector["capability_id"] == capability)
            .collect();
        let primary_count = primary
            .iter()
            .filter(|entry| entry["capability_id"] == capability)
            .count();
        let gap = readme
            .lines()
            .take_while(|line| *line != "## Decided recording-obligation wires")
            .find(|line| line.starts_with(&format!("| {capability} |")));

        if gap.is_some() {
            assert!(cases.is_empty(), "{capability} gap has no guessed vectors");
            assert_eq!(primary_count, 0, "{capability} gap has no primary row");
        } else {
            assert_eq!(primary_count, 1, "{capability} pair has one primary row");
            for class in ["positive", required_adverse_class] {
                assert!(
                    cases.iter().any(|vector| vector["class"] == class),
                    "{capability} has a {class} vector"
                );
            }
            let adverse = cases
                .iter()
                .find(|vector| vector["class"] == required_adverse_class)
                .expect("required adverse vector exists");
            let outcome = &adverse["expected"]["value"];
            if let Some(adverse_class) = adverse_class {
                assert_eq!(adverse["class"], adverse_class);
                if outcome["category"].is_string() {
                    assert_eq!(outcome["category"], adverse_class);
                } else {
                    assert!(
                        outcome["items"].is_array(),
                        "{capability} uses its schema-defined recording projection"
                    );
                }
                match adverse_class {
                    "incomplete" => {
                        let cause = &outcome["items"][0]["record"]["cause"];
                        assert_eq!(cause["kind"], "limit-reached");
                        assert_eq!(cause["limit"], "max_compensation_definitions");
                        assert_eq!(cause["setting"], "conformance.max_compensation_definitions");
                        assert_eq!(cause["value"], 1);
                    }
                    "just-outside" => {
                        let window = outcome["items"][0]["obligations"]
                            .as_array()
                            .expect("violation obligations are an array")
                            .iter()
                            .find(|entry| entry["obligation"]["kind"] == "window")
                            .expect("decided window entry exists");
                        assert_eq!(window["verdict"], "violated");
                        assert_eq!(window["cause"], "unexpected");
                        assert_eq!(window["witness"], json!([1]));
                    }
                    "refusal" => {}
                    _ => unreachable!("README adverse class was validated above"),
                }
            }
        }
    }
}

/// V1-PROT-017 and 022 remain gaps; 019 and 021 have qualified captured pairs.
/// The prepared index keeps the selected candidate classes and qualification
/// status bound to the shared fixture inputs and independent oracle sidecars.
#[test]
#[trace("FR-336-AC-1", "FR-059-AC-9", "FR-058-AC-11")]
fn decided_recording_obligation_rows_have_vectors_or_documented_gaps() {
    let corpus = parsed(FIXTURE);
    let prepared: Value = serde_json::from_str(include_str!(
        "../proposals/conformance-corpus-v1/drafts/recording/prepared/index.json"
    ))
    .expect("prepared index JSON");
    let readme = include_str!("../proposals/conformance-corpus-v1/README.md");
    let mentions = |value: &Value, capability: &str| value.to_string().contains(capability);
    for capability in ["V1-PROT-017", "V1-PROT-022"] {
        assert!(
            corpus["vectors"]
                .as_array()
                .expect("vectors")
                .iter()
                .all(|v| v["capability_id"] != capability),
            "{capability} has no vector"
        );
        for list in ["primary", "criteria_rollups", "consumer_rollups"] {
            assert!(
                !mentions(&corpus["coverage"][list], capability),
                "{capability} is in no {list}"
            );
        }
        for list in ["cases", "inventory"] {
            assert!(
                prepared[list]
                    .as_array()
                    .expect("prepared rows")
                    .iter()
                    .any(|row| row["capability_id"] == capability),
                "{capability} has prepared {list}"
            );
        }
    }

    let adverse_id = "V1-PROT-019-adverse";
    let authority = "QSL-4329 architecture ruling 532b521c: protocol adverse vector classes are refusal, incomplete, or just-outside; PROT-019 captured CLI category is violation";
    let adverse_case = prepared["cases"]
        .as_array()
        .expect("prepared cases")
        .iter()
        .find(|case| case["case_id"] == adverse_id)
        .expect("PROT-019 adverse candidate exists");
    assert_eq!(adverse_case["classification"], "just-outside");
    assert_eq!(adverse_case["class_authority"], authority);
    assert_eq!(
        adverse_case["output_qualification"],
        "QUALIFIED-COHORT-E-EXACT-CLI-STDOUT-SOURCE-PACKAGE-BYTE-IDENTICAL; see QSL-4329 comment 08900407"
    );
    for route in ["source", "package"] {
        let inventory = prepared["inventory"]
            .as_array()
            .expect("prepared inventory")
            .iter()
            .find(|row| row["id"] == format!("{adverse_id}-{route}"))
            .unwrap_or_else(|| panic!("{adverse_id}-{route} inventory row exists"));
        assert_eq!(inventory["proposed_class"], "just-outside");
        assert_eq!(inventory["class_authority"], authority);
        assert_eq!(
            inventory["status"],
            "genuine-input-independent-oracle-preparation-PASSED-COHORT-E-OUTPUT-QUALIFIED"
        );
    }
    assert_eq!(
        protocol_adverse_class("V1-PROT-019", readme),
        Some("just-outside")
    );
    assert!(
        !readme
            .lines()
            .take_while(|line| *line != "## Decided recording-obligation wires")
            .any(|line| line.starts_with("| V1-PROT-019 |"))
    );

    let adverse_021 = prepared["cases"]
        .as_array()
        .expect("prepared cases")
        .iter()
        .find(|case| case["case_id"] == "V1-PROT-021-third-distinct-attempt")
        .expect("PROT-021 adverse candidate exists");
    assert_eq!(adverse_021["classification"], "refusal");
    assert_eq!(
        adverse_021["output_qualification"],
        "QUALIFIED-COHORT-E-EXACT-CLI-STDOUT-SOURCE-PACKAGE-BYTE-IDENTICAL; see QSL-4329 comment 08900407"
    );
    for route in ["source", "package"] {
        let inventory = prepared["inventory"]
            .as_array()
            .expect("prepared inventory")
            .iter()
            .find(|row| row["id"] == format!("V1-PROT-021-third-distinct-attempt-{route}"))
            .expect("PROT-021 adverse route inventory row exists");
        assert_eq!(inventory["proposed_class"], "refusal");
        assert_eq!(
            inventory["status"],
            "genuine-input-independent-oracle-preparation-PASSED-COHORT-E-OUTPUT-QUALIFIED"
        );
    }
}

#[test]
#[trace("FR-056-AC-6", "FR-059-AC-10", "FR-059-AC-11")]
fn recording_compensation_vectors_preserve_replay_and_definition_limit_wires() {
    let corpus = parsed(FIXTURE);
    let vectors = corpus["vectors"].as_array().expect("vectors are an array");
    let vector = |id: &str| {
        vectors
            .iter()
            .find(|vector| vector["id"] == id)
            .unwrap_or_else(|| panic!("{id} vector exists"))
    };

    for route in ["source", "package"] {
        let positive = vector(&format!("V1-PROT-020-equal-replay-{route}"));
        assert_eq!(positive["class"], "positive");
        let projection = &positive["expected"]["value"];
        let projected_items = projection["items"]
            .as_array()
            .expect("positive projection items are an array");
        assert_eq!(projected_items.len(), 1);
        let selected = &projected_items[0];
        assert_eq!(selected["request_index"], 0);
        assert_eq!(selected["claim_name"], "Pay");
        assert_eq!(
            selected["recording"],
            json!({"authority":"test","identity":"recording"})
        );
        let instance = json!({
            "authority":"test/workflow",
            "identity":[119,45,49],
            "kind":"workflow-instance"
        });
        assert_eq!(
            selected["instance_recovery"],
            json!([{"instance":instance,"outcome":"untriggered"}])
        );
        let obligations = selected["obligations"]
            .as_array()
            .expect("positive obligations are an array");
        let compensation: Vec<_> = obligations
            .iter()
            .filter(|entry| entry["obligation"]["kind"] == "compensation")
            .collect();
        assert_eq!(compensation.len(), 1);
        assert_eq!(
            compensation[0],
            &json!({
                "attempt_outcomes":[],
                "basis":"observed",
                "obligation":{
                    "instance":instance,
                    "kind":"compensation",
                    "node":"Pay::Main::Paid"
                },
                "verdict":"satisfied",
                "witness":[0]
            })
        );

        let adverse = vector(&format!("V1-PROT-020-definitions-one-over-{route}"));
        assert_eq!(adverse["class"], "incomplete");
        let outcome = &adverse["expected"]["value"];
        assert_eq!(outcome["category"], "incomplete");
        assert_eq!(
            outcome["items"][0]["record"]["cause"],
            json!({
                "kind": "limit-reached",
                "limit": "max_compensation_definitions",
                "setting": "conformance.max_compensation_definitions",
                "value": 1
            })
        );
    }
}

/// Cohort-E source/package projections preserve the decided window and retry
/// wires; captured full outcomes remain attached to the QSL-4329 evidence.
#[test]
#[trace(
    "FR-059-AC-9",
    "FR-058-AC-11",
    "FR-059-AC-15",
    "FR-059-AC-18",
    "FR-059-AC-21"
)]
fn recording_window_and_retry_vectors_match_captured_projections() {
    let corpus = parsed(FIXTURE);
    let vectors = corpus["vectors"].as_array().expect("vectors are an array");
    let vector = |id: &str| {
        vectors
            .iter()
            .find(|vector| vector["id"] == id)
            .unwrap_or_else(|| panic!("{id} vector exists"))
    };
    let instance = json!({
        "authority":"test/workflow",
        "identity":[119,45,49],
        "kind":"workflow-instance"
    });
    let recording = json!({"authority":"test","identity":"recording"});
    // The complete ordered raw rows captured from the native package outcome.
    let third_distinct_retained_obligations = parsed(include_str!(
        "fixtures/recording/prot-021-third-distinct-retained-obligations.json"
    ));

    for route in ["source", "package"] {
        let positive_019 = vector(&format!("V1-PROT-019-positive-{route}"));
        let adverse_019 = vector(&format!("V1-PROT-019-adverse-{route}"));
        assert_eq!(positive_019["class"], "positive");
        assert_eq!(adverse_019["class"], "just-outside");
        let positive_item = &positive_019["expected"]["value"]["items"][0];
        let adverse_item = &adverse_019["expected"]["value"]["items"][0];
        assert_eq!(positive_item["request_index"], 0);
        assert_eq!(positive_item["claim_name"], "P");
        assert_eq!(positive_item["recording"], recording);
        assert_eq!(
            positive_item["instance_recovery"],
            json!([{"instance":instance,"outcome":"untriggered"}])
        );
        assert_eq!(
            positive_item["obligations"],
            json!([{
                "basis":"observed",
                "obligation":{"instance":instance,"kind":"window","node":"P::Main::W1"},
                "verdict":"satisfied",
                "witness":[1]
            }])
        );
        assert_eq!(adverse_item["request_index"], 0);
        assert_eq!(adverse_item["claim_name"], "P");
        assert_eq!(adverse_item["recording"], recording);
        assert_eq!(
            adverse_item["instance_recovery"],
            json!([{"instance":instance,"outcome":"untriggered"}])
        );
        assert_eq!(
            adverse_item["obligations"],
            json!([{
                "basis":"observed",
                "cause":"unexpected",
                "obligation":{"instance":instance,"kind":"window","node":"P::Main::W1"},
                "verdict":"violated",
                "witness":[1]
            }])
        );
        assert_eq!(
            positive_019["expected"],
            vector("V1-PROT-019-positive-package")["expected"]
        );
        assert_eq!(
            adverse_019["expected"],
            vector("V1-PROT-019-adverse-package")["expected"]
        );

        let positive_021 = vector(&format!("V1-PROT-021-retained-retry-labels-{route}"));
        let adverse_021 = vector(&format!("V1-PROT-021-third-distinct-attempt-{route}"));
        assert_eq!(positive_021["class"], "positive");
        assert_eq!(adverse_021["class"], "refusal");
        let positive_item = &positive_021["expected"]["value"]["items"][0];
        let adverse_item = &adverse_021["expected"]["value"]["items"][0];
        assert_eq!(positive_item["request_index"], 0);
        assert_eq!(positive_item["claim_name"], "Pay");
        assert_eq!(positive_item["recording"], recording);
        assert_eq!(
            positive_item["instance_recovery"],
            json!([{"instance":instance,"outcome":"recovered"}])
        );
        assert_eq!(
            positive_item["obligations"],
            json!([
                {
                    "basis":"observed",
                    "obligation":{"instance":instance,"kind":"window","node":"Pay::Main::Paid"},
                    "verdict":"satisfied",
                    "witness":[1]
                },
                {
                    "basis":"observed",
                    "obligation":{"instance":instance,"kind":"window","node":"Pay::Main::Paid"},
                    "verdict":"satisfied",
                    "witness":[2]
                },
                {
                    "attempt_outcomes":[{"observation":1,"outcome":"failed"},{"observation":2,"outcome":"successful"}],
                    "basis":"observed",
                    "obligation":{"instance":instance,"kind":"compensation","node":"Pay::Main::Paid"},
                    "verdict":"satisfied",
                    "witness":[0,1,2,4]
                }
            ])
        );
        assert_eq!(adverse_item["request_index"], 0);
        assert_eq!(adverse_item["claim_name"], "Pay");
        assert_eq!(adverse_item["recording"], recording);
        assert_eq!(
            adverse_item["obligations"],
            json!([
                {
                    "basis":"observed",
                    "obligation":{"instance":instance,"kind":"window","node":"Pay::Main::Paid"},
                    "verdict":"satisfied",
                    "witness":[1]
                },
                {
                    "basis":"observed",
                    "obligation":{"instance":instance,"kind":"window","node":"Pay::Main::Paid"},
                    "verdict":"satisfied",
                    "witness":[2]
                },
                {
                    "basis":"observed",
                    "obligation":{"instance":instance,"kind":"window","node":"Pay::Main::Paid"},
                    "verdict":"satisfied",
                    "witness":[7]
                },
                {
                    "attempt_outcomes":[{"observation":1,"outcome":"failed"},{"observation":2,"outcome":"successful"},{"observation":7,"outcome":"successful"}],
                    "basis":"observed",
                    "cause":"unexpected",
                    "obligation":{"instance":instance,"kind":"compensation","node":"Pay::Main::Paid"},
                    "verdict":"violated",
                    "violations":["retry-bound-exceeded"],
                    "witness":[0,1,2,4,7]
                }
            ])
        );
        assert_eq!(adverse_item["record"]["backend"], "protocol-analysis");
        assert_eq!(
            adverse_item["record"]["cause"],
            json!({"code":"invalid_runtime_input","kind":"invalid-input"})
        );
        assert_eq!(
            adverse_item["record"]["closure"],
            json!({
                "premises":[
                    {"kind":"execution","node":"Pay::Done"},
                    {"kind":"workflow","node":"Pay::Main::Paid"}
                ],
                "producer":"recording",
                "state":"closed"
            })
        );
        assert_eq!(
            adverse_item["record"]["diagnostic"],
            json!({"cause":"invalid-value","code":"invalid_runtime_input","detail":{"pointer":"/lifecycle/bindings/7/transition"}})
        );
        assert_eq!(adverse_item["record"]["recording"], recording);
        assert_eq!(adverse_item["record"]["result"], "declined");
        assert_eq!(adverse_item["record"]["settled_by"], "result");
        assert_eq!(
            adverse_item["record"]["obligations"], third_distinct_retained_obligations,
            "the {route} refusal retains every known obligation in capture order"
        );
        assert!(adverse_item["record"].get("instance_recovery").is_none());
        assert!(adverse_item["record"].get("global").is_none());
        assert!(adverse_item.get("instance_recovery").is_none());
        assert!(adverse_item.get("global").is_none());
        assert_eq!(
            positive_021["expected"],
            vector("V1-PROT-021-retained-retry-labels-package")["expected"]
        );
        assert_eq!(
            adverse_021["expected"],
            vector("V1-PROT-021-third-distinct-attempt-package")["expected"]
        );
    }
}

#[test]
#[trace("FR-336-AC-1", "FR-322-AC-667", "FR-520-AC-21")]
fn induction_and_empty_registry_vectors_assert_the_public_wire_contracts() {
    let corpus = parsed(FIXTURE);
    let vectors = corpus["vectors"].as_array().unwrap();
    let vector = |id: &str| vectors.iter().find(|vector| vector["id"] == id).unwrap();
    let positive = vector("V1-EXPR-028-positive");
    assert_eq!(
        positive["subject"],
        json!({"consumer_type":"language","operation":"compile"})
    );
    let package = &positive["expected"]["value"];
    assert_eq!(package["contract_version"], "filament.checked-package/v2");
    let nodes = package["semantic_graph"]["nodes"].as_array().unwrap();
    let induction = nodes
        .iter()
        .find(|node| node["semantic_form"] == "induction")
        .unwrap();
    assert_eq!(induction["declaration"]["qualified_name"], json!(["I"]));
    assert_eq!(induction["semantic_type"], induction["node_id"]);
    let roles = induction["body"]["members"].as_array().unwrap();
    assert_eq!(roles.len(), 4);
    for ((binding, role), name) in roles
        .iter()
        .zip(["property", "base", "step", "order"])
        .zip(["Holds", "IsBase", "Extends", "Measure"])
    {
        assert_eq!(binding["name"], role);
        let function = nodes
            .iter()
            .find(|node| node["node_id"] == binding["value"]["target"])
            .unwrap();
        assert_eq!(function["declaration"]["qualified_name"], json!([name]));
    }
    let refusal = vector("V1-EXPR-028-refusal");
    assert_eq!(refusal["expected"]["code"], "invalid_model_binding");
    assert_eq!(refusal["expected"]["cause"], "malformed-declaration");
    let source =
        include_str!("../proposals/conformance-corpus-v1/fixtures/inputs/expr-028-refusal.native");
    let span = &refusal["expected"]["details"]["details"]["span"];
    let start = usize::try_from(span["start"]["byte"].as_u64().unwrap()).unwrap();
    let end = usize::try_from(span["end"]["byte"].as_u64().unwrap()).unwrap();
    assert_eq!(&source[start..end], "I");
    let empty = &vector("V1-TEMP-026-positive")["expected"]["value"];
    assert_eq!(
        empty["registry"],
        json!([{ "backend":"fsl-hybrid-reference", "tool":{"name":"fsl-analyze","version":"0.3.0"} }])
    );
    assert_eq!(empty["category"], "unsupported");
    assert_eq!(
        empty["items"][0]["record"]["diagnostic"]["cause"],
        "unsupported-requested-capability"
    );
    assert_eq!(
        empty["items"][0]["request"]["candidates"]["backends"],
        json!([])
    );
    let request = &empty["items"][0]["request"];
    let extent = &request["extent"];
    assert_eq!(extent["classification"], "unbounded");
    assert_eq!(extent["finite_bound_available"], false);
    let domains = extent["domains"].as_array().unwrap();
    assert_eq!(domains.len(), 2);
    assert_eq!(domains[0]["kind"], "infinite-trace");
    assert_eq!(domains[0]["domain"]["node"], request["claim"]["node"]);
    assert_eq!(domains[0]["domain"]["path"], json!([]));
    assert_eq!(domains[0]["domain"]["type"], "node");
    assert_eq!(domains[1]["kind"], "population");
    assert_eq!(
        domains[1]["domain"]["member_type"]["package"],
        "test/counter"
    );
    assert_eq!(
        domains[1]["domain"]["member_type"]["path"],
        json!(["model", "object_type", "ix://test/counter/Counter"])
    );
    let invalid = &vector("V1-TEMP-026-refusal")["expected"]["value"];
    assert_eq!(invalid["category"], "refusal");
    assert_eq!(invalid["diagnostics"][0]["code"], "invalid-request");
    assert_eq!(invalid["items"], json!([]));
    assert!(invalid["last_stage"].is_null());
}
