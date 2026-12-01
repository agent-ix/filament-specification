// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Published own-root examples qualify against the existing wire schema.
//! Strict declaration resolution, coverage and factory outcomes are separately
//! exercised by the native reader constructions in TC-2090, step 14.

use ix_trace_rs::trace;
use serde_json::{Value, json};
use std::collections::BTreeSet;

const SCHEMA: &str = include_str!("../proposals/checked-package-v2/schema.json");
const VECTORS: &str =
    include_str!("../proposals/checked-package-v2/use-location-root-vectors.json");

#[trace("TC-2090", "FR-322-AC-557")]
#[test]
fn own_root_vector_examples_preserve_the_existing_closed_wire_shapes() {
    let vectors: Value = serde_json::from_str(VECTORS).expect("published root vectors");
    let schema: Value = serde_json::from_str(SCHEMA).expect("published V2 schema");
    let validator = |name: &str| {
        jsonschema::validator_for(&json!({
            "$ref": format!("#/$defs/{name}"), "$defs": schema["$defs"]
        }))
        .expect("existing closed schema definition")
    };
    let root_schema = validator("UseLocationRoot");
    let row_schema = validator("UseSemanticLocation");
    let name_schema = validator("ClaimNameRow");
    let mut checked = [0; 3];
    // Visit artifact objects, not semantic package nodes. This validates example
    // shapes without reimplementing the provider's own-declaration resolver.
    let mut pending = vec![&vectors];
    while let Some(value) = pending.pop() {
        match value {
            Value::Array(items) => pending.extend(items),
            Value::Object(members) => {
                let category = if members.contains_key("term_ordinal") {
                    Some((&row_schema, 0))
                } else if members.contains_key("slot") && members.contains_key("declaration") {
                    Some((&root_schema, 1))
                } else if members.contains_key("qualified_name") {
                    Some((&name_schema, 2))
                } else {
                    None
                };
                if let Some((schema, kind)) = category {
                    assert!(schema.is_valid(value), "invalid published example: {value}");
                    let mut extra = value.clone();
                    extra["unknown_member"] = json!(true);
                    assert!(!schema.is_valid(&extra), "the wire object stays closed");
                    checked[kind] += 1;
                }
                pending.extend(members.values());
            }
            _ => {}
        }
    }
    assert!(checked.into_iter().all(|count| count > 0));
}

/// Qualification of the published construction/oracle table only. These checks
/// deliberately make no claim that a JSON schema decides semantic admission.
#[trace("TC-2090")]
#[test]
fn own_root_vectors_publish_distinct_coverage_refusal_and_factory_cases() {
    let vectors: Value = serde_json::from_str(VECTORS).expect("published root vectors");
    assert_eq!(
        vectors["format"],
        "filament.checked-package.use-root-vectors/v1"
    );
    let positive = vectors["positive"]
        .as_array()
        .expect("positive constructions");
    let refusals = vectors["reader_refusals"]
        .as_array()
        .expect("strict reader mutations");
    let factories = vectors["factory_cases"]
        .as_array()
        .expect("factory requests");
    assert_eq!((positive.len(), refusals.len(), factories.len()), (4, 6, 2));
    let mut ids = BTreeSet::new();
    for case in positive.iter().chain(refusals).chain(factories) {
        assert!(ids.insert(case["id"].as_str().expect("unique vector id")));
    }
    for case in refusals.iter().chain(factories) {
        let base = case["base"].as_str().expect("positive construction prefix");
        assert_eq!(
            positive
                .iter()
                .filter(|candidate| { candidate["id"].as_str().unwrap().starts_with(base) })
                .count(),
            1,
            "each construction reference is unambiguous"
        );
    }
    for case in positive {
        assert_eq!(case["expected"], "admitted");
        assert!(!case["eligible_roots"].as_array().unwrap().is_empty());
    }
    let names = vectors["base"]["claim_names"].as_array().unwrap();
    assert_eq!(
        names.len(),
        4,
        "authored and contributing rows remain present"
    );
    assert_eq!(names[0]["qualified_name"], names[2]["qualified_name"]);
    assert_eq!(
        names[0]["declaration_region"],
        names[2]["declaration_region"]
    );
    assert_eq!(names[1]["qualified_name"], names[3]["qualified_name"]);
    assert_eq!(
        names[1]["declaration_region"],
        names[3]["declaration_region"]
    );
    let shared = positive[1]["shared_rows"].as_array().unwrap();
    assert_eq!(shared[0]["application"], shared[1]["application"]);
    assert_ne!(
        shared[0]["root"]["occurrence"],
        shared[1]["root"]["occurrence"]
    );
    assert_ne!(shared[0]["occurrence"], shared[1]["occurrence"]);
    assert_ne!(shared[0]["region"], shared[1]["region"]);
    let own = &positive[2]["eligible_roots"][2];
    let contributing = &positive[2]["non_own_roots"][0];
    assert_eq!(own["declaration"], contributing["declaration"]);
    assert_ne!(own["occurrence"], contributing["occurrence"]);
    assert_eq!(positive[3]["expected_row_count"], 0);
    let loci = [
        "/checked_term_data/use_locations/0/root/declaration",
        "/checked_term_data/use_locations",
        "/checked_term_data/use_locations/0/region",
        "/checked_term_data/use_locations/0/root/occurrence",
        "/checked_term_data/use_locations/0/root/declaration",
        "/claim_names/{i}/qualified_name",
    ];
    for (index, (case, locus)) in refusals.iter().zip(loci).enumerate() {
        let (code, cause) = if index == 5 {
            ("ambiguous_declaration", "ambiguous-name")
        } else {
            ("invalid_package", "invalid-value")
        };
        assert_eq!(case["code"], code);
        assert_eq!(case["cause"], cause);
        assert_eq!(case["locus"], locus);
    }
    let outcomes = |case: &Value| {
        case["requests"]
            .as_array()
            .unwrap()
            .iter()
            .map(|request| request["expected"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        outcomes(&factories[0]),
        ["rows", "rows", "missing_root", "missing_root"]
    );
    assert_eq!(
        outcomes(&factories[1]),
        ["unavailable", "unavailable", "empty_cursor", "missing_root"]
    );
}
