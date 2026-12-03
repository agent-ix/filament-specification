// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Protocol declarations in the published conformance corpus.

use std::path::Path;

use ix_trace_rs::trace;
use serde_json::Value;

const CORPUS: &str = include_str!("../proposals/conformance-corpus-v1/fixtures/complete-v1.json");
const SCHEMA: &str = include_str!("../proposals/conformance-corpus-v1/schema.json");
const PACKAGE_SCHEMA: &str = include_str!("../proposals/checked-package-v2/schema.json");
const GROUNDED: &[&str] = &[
    "V1-PROT-001",
    "V1-PROT-004",
    "V1-PROT-005",
    "V1-PROT-009",
    "V1-PROT-010",
    "V1-PROT-011",
    "V1-PROT-016",
];

#[test]
#[trace("FR-336-AC-1", "FR-336-AC-4")]
fn grounded_protocol_pairs_have_valid_inputs_and_located_refusals() {
    let corpus: Value = serde_json::from_str(CORPUS).expect("corpus JSON");
    let schema: Value = serde_json::from_str(SCHEMA).expect("corpus schema JSON");
    let package: Value = serde_json::from_str(PACKAGE_SCHEMA).expect("package schema JSON");
    let registry = jsonschema::Registry::new()
        .add("urn:filament:checked-package:v2", package)
        .expect("register checked package")
        .prepare()
        .expect("prepare registry");
    let validator = jsonschema::options()
        .with_registry(&registry)
        .build(&schema)
        .expect("compile corpus schema");
    assert!(
        validator.is_valid(&corpus),
        "published corpus conforms to its schema"
    );
    let vectors = corpus["vectors"].as_array().expect("vectors");
    let primary = corpus["coverage"]["primary"]
        .as_array()
        .expect("primary rows");
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("proposals/conformance-corpus-v1/fixtures");
    for capability in GROUNDED {
        assert_eq!(
            primary
                .iter()
                .filter(|row| row["capability_id"] == *capability)
                .count(),
            1
        );
        let rows: Vec<_> = vectors
            .iter()
            .filter(|row| row["capability_id"] == *capability)
            .collect();
        assert_eq!(rows.len(), 2, "{capability}: one positive and one refusal");
        for class in ["positive", "refusal"] {
            let row = rows
                .iter()
                .find(|row| row["class"] == class)
                .expect("class exists");
            for file in row["input"]["files"].as_array().expect("files") {
                let path = file["path"].as_str().expect("path");
                assert!(root.join(path).is_file(), "{capability}: {path}");
            }
            if class == "refusal" {
                let expected = &row["expected"];
                for member in ["code", "cause"] {
                    assert!(!expected[member].as_str().expect(member).is_empty());
                }
                let locus = &expected["details"]["locus"];
                assert_eq!(locus["kind"], "region");
                let source = row["input"]["files"][0]["path"]
                    .as_str()
                    .expect("source path");
                let bytes = std::fs::read(root.join(source)).expect("source bytes");
                let start = locus["start"].as_u64().expect("start");
                let end = locus["end"].as_u64().expect("end");
                assert!(start < end && end <= u64::try_from(bytes.len()).expect("source size"));
                assert_eq!(locus["source"]["identity"], source);
            }
        }
    }
    let listed: Vec<_> = primary
        .iter()
        .filter_map(|row| row["capability_id"].as_str())
        .filter(|id| id.starts_with("V1-PROT-"))
        .collect();
    assert_eq!(
        listed, GROUNDED,
        "unresolved protocol capabilities are not claimed"
    );
}

#[test]
#[trace("FR-050-AC-4", "FR-465-AC-3", "FR-052-AC-3", "FR-053-AC-1")]
fn protocol_oracles_preserve_roles_channels_and_control_forms() {
    let corpus: Value = serde_json::from_str(CORPUS).expect("corpus JSON");
    let vectors = corpus["vectors"].as_array().expect("vectors");
    let positive = |id: &str| {
        vectors
            .iter()
            .find(|row| row["id"] == id)
            .expect("positive row")
    };
    let package = &positive("V1-PROT-001-positive")["expected"]["value"];
    let nodes = package["semantic_graph"]["nodes"]
        .as_array()
        .expect("nodes");
    let roles: Vec<_> = nodes
        .iter()
        .filter(|node| node["node_tag"] == "protocol" && node["semantic_form"] == "role")
        .collect();
    assert_eq!(roles.len(), 2);
    assert_ne!(roles[0]["node_id"], roles[1]["node_id"]);
    for (capability, form) in [
        ("004", "channel"),
        ("005", "channel"),
        ("009", "choice"),
        ("010", "parallel"),
        ("011", "repeat"),
    ] {
        let id = format!("V1-PROT-{capability}-positive");
        let nodes = positive(&id)["expected"]["value"]["semantic_graph"]["nodes"]
            .as_array()
            .expect("nodes");
        assert!(
            nodes.iter().any(|node| node["node_tag"] == "protocol"
                && node["body"]["operation"]["member"]["operator"] == form),
            "{id}: {form}"
        );
    }
    let repeat_refusal = vectors
        .iter()
        .find(|row| row["id"] == "V1-PROT-011-refusal")
        .expect("zero progress refusal");
    assert_eq!(repeat_refusal["expected"]["code"], "unsupported_construct");
    assert_eq!(repeat_refusal["expected"]["cause"], "declaration-form");
}

#[test]
#[trace("FR-053-AC-5")]
fn direct_choice_input_read_refuses_at_the_read() {
    let corpus: Value = serde_json::from_str(CORPUS).expect("corpus JSON");
    let row = corpus["vectors"]
        .as_array()
        .expect("vectors")
        .iter()
        .find(|row| row["id"] == "V1-PROT-016-refusal")
        .expect("direct input read");
    assert_eq!(row["expected"]["code"], "ill_typed");
    assert_eq!(row["expected"]["cause"], "operator-ineligible");
    let locus = &row["expected"]["details"]["locus"];
    let start = usize::try_from(locus["start"].as_u64().expect("start")).expect("start fits");
    let end = usize::try_from(locus["end"].as_u64().expect("end")).expect("end fits");
    let source =
        include_str!("../proposals/conformance-corpus-v1/fixtures/inputs/prot-016-refusal.native");
    assert_eq!(&source[start..end], "input.ready");
}
