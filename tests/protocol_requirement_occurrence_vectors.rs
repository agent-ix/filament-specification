// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Schema and fixture-data controls for the occurrence carrier.

use ix_trace_rs::trace;
use serde_json::{json, Value};

#[path = "support/operand_slots.rs"]
mod operand_slots;

const SCHEMA: &str = include_str!("../proposals/checked-package-v2/schema.json");
const LOCAL: &str = include_str!(
    "../proposals/checked-package-v2/fixtures/protocol-requirement-occurrences/same-package.json"
);
const FOREIGN: &str = include_str!(
    "../proposals/checked-package-v2/fixtures/protocol-requirement-occurrences/foreign-package.json"
);
const CURRENT_SCHEMA_OVERLAY: &str = include_str!(
    "../proposals/checked-package-v2/fixtures/protocol-requirement-occurrences/current-schema-overlay.json"
);
const VECTORS: &str = include_str!(
    "../proposals/checked-package-v2/fixtures/protocol-requirement-occurrences/vectors.json"
);
const MEMBER: &str = "protocol_requirement_occurrences";

fn parse(text: &str) -> Value {
    serde_json::from_str(text).expect("valid fixture JSON")
}

fn array(value: &Value) -> &[Value] {
    value.as_array().expect("fixture array")
}

fn current_schema_package(base: &Value, overlay: &Value, rows: Option<&Value>) -> Value {
    let mut package = base.clone();
    let checked_term_data = package["checked_term_data"]
        .as_object_mut()
        .expect("base checked-term data object");
    for (field, value) in overlay["checked_term_data"].as_object().unwrap() {
        checked_term_data.insert(field.clone(), value.clone());
    }
    if let Some(rows) = rows {
        package[MEMBER] = rows.clone();
    }
    package
}

fn node<'a>(package: &'a Value, key: &Value) -> Option<&'a Value> {
    array(&package["semantic_graph"]["nodes"])
        .iter()
        .find(|node| node["node_id"] == *key)
}

fn requires(protocol: &Value, target: &Value) -> bool {
    let binding = array(&protocol["body"]["arguments"])
        .iter()
        .find(|argument| argument["name"] == "requirements")
        .expect("requirements argument");
    array(&binding["value"]["members"])
        .iter()
        .any(|member| member["target"] == *target)
}

fn occurrence_source<'a>(package: &'a Value, node: &Value, occurrence: &Value) -> &'a [Value] {
    let entry = array(&package["source_map"])
        .iter()
        .find(|entry| {
            entry["node_id"] == *node
                && entry["role"] == occurrence["role"]
                && entry["ordinal"] == occurrence["ordinal"]
        })
        .expect("exact source-map occurrence");
    let regions = array(&entry["regions"]);
    assert!(!regions.is_empty());
    for region in regions {
        assert!(array(&package["lock"]["sources"]).contains(&region["source"]));
    }
    regions
}

#[test]
#[trace("FR-464-AC-28")]
fn protocol_requirement_occurrence_carrier_schema() {
    let schema = parse(SCHEMA);
    assert!(!array(&schema["required"]).contains(&json!(MEMBER)));
    let carrier = jsonschema::validator_for(&json!({
        "$schema": schema["$schema"],
        "$defs": schema["$defs"],
        "type": "object",
        "properties": { MEMBER: schema["properties"][MEMBER] }
    }))
    .expect("valid carrier schema");
    let vectors = parse(VECTORS);
    let rows = &vectors["valid"]["rows"];
    let positive = json!({ MEMBER: rows });
    assert!(carrier.is_valid(&positive));
    assert!(carrier.is_valid(&json!({})));
    assert!(carrier.is_valid(&json!({ MEMBER: [] })));
    assert!(!carrier.is_valid(&json!({ MEMBER: null })));
    assert!(!carrier.is_valid(&json!({ MEMBER: {} })));
    for vector in array(&vectors["refusals"]) {
        assert!(
            carrier.is_valid(&json!({ MEMBER: vector["rows"] })),
            "reader mutation keeps wire shape: {}",
            vector["name"]
        );
    }

    for member in [
        "protocol",
        "protocol_occurrence",
        "required_temporal",
        "temporal_occurrence",
        "requirement_position",
        "temporal_declaration_position",
    ] {
        let mut bad = positive.clone();
        bad[MEMBER][0].as_object_mut().unwrap().remove(member);
        assert!(!carrier.is_valid(&bad), "missing {member}");
    }
    let mut extra = positive.clone();
    extra[MEMBER][0]["source"] = json!("invented");
    assert!(!carrier.is_valid(&extra));
    for member in ["protocol", "required_temporal"] {
        let mut bad = positive.clone();
        bad[MEMBER][0][member]["path"] = json!("not a path array");
        assert!(!carrier.is_valid(&bad), "malformed {member}");
    }
    for member in ["protocol_occurrence", "temporal_occurrence"] {
        let mut bad = positive.clone();
        bad[MEMBER][0][member]["ordinal"] = json!(-1);
        assert!(!carrier.is_valid(&bad), "malformed {member}");
    }

    for member in ["requirement_position", "temporal_declaration_position"] {
        let mut limit = positive.clone();
        limit[MEMBER][0][member] = json!(u64::MAX);
        assert!(carrier.is_valid(&limit), "{member} at u64 maximum");
        for value in [
            json!(-1),
            json!(1.5),
            json!("2"),
            parse("18446744073709551616"),
        ] {
            let mut bad = positive.clone();
            bad[MEMBER][0][member] = value.clone();
            assert!(!carrier.is_valid(&bad), "{member} = {value}");
        }
    }

    let full_schema = jsonschema::validator_for(&schema).expect("valid full package schema");
    let overlay = parse(CURRENT_SCHEMA_OVERLAY);
    let local = parse(LOCAL);
    let foreign = parse(FOREIGN);
    let current_local = current_schema_package(&local, &overlay, Some(rows));
    assert!(
        full_schema.is_valid(&current_local),
        "current-schema positive companion"
    );
    assert!(
        full_schema.is_valid(&current_schema_package(&foreign, &overlay, None)),
        "current-schema foreign capture companion"
    );
    for vector in array(&vectors["refusals"]) {
        assert!(
            full_schema.is_valid(&current_schema_package(
                &local,
                &overlay,
                Some(&vector["rows"])
            )),
            "reader vector remains schema-valid: {}",
            vector["name"]
        );
    }
}

#[test]
#[trace("FR-464-AC-31")]
fn protocol_requirement_occurrence_fixture_data() {
    let local = operand_slots::index_view(&parse(LOCAL));
    let foreign = operand_slots::index_view(&parse(FOREIGN));
    assert!(local.get(MEMBER).is_none());
    assert!(foreign.get(MEMBER).is_none());
    let vectors = parse(VECTORS);
    assert_eq!(
        vectors["bases"],
        json!(["same-package.json", "same-package.json"])
    );
    assert_eq!(
        vectors["producer_source_orders"],
        json!([["a", "b", "c"], ["c", "b", "a"]])
    );

    let rows = array(&vectors["valid"]["rows"]);
    let mut names = Vec::new();
    for row in rows {
        let owner = node(&local, &row["protocol"]).expect("local protocol");
        assert_eq!(owner["semantic_form"], "protocol_clause");
        let target = &row["required_temporal"];
        assert_eq!(
            node(&local, target).unwrap()["semantic_form"],
            "temporal_clause"
        );
        assert!(requires(owner, target));
        occurrence_source(&local, &row["protocol"], &row["protocol_occurrence"]);
        let regions = occurrence_source(&local, target, &row["temporal_occurrence"]);
        let name = array(&local["temporal_clause_names"])
            .iter()
            .find(|name| {
                name["declaration"] == *target
                    && name["occurrence"] == row["temporal_occurrence"]["ordinal"]
            })
            .expect("exact name row");
        let declaration = &name["declaration_region"];
        assert!(regions.iter().any(|region| {
            region["source"] == declaration["source"]
                && declaration["start"].as_u64().unwrap() <= region["start"].as_u64().unwrap()
                && region["end"].as_u64().unwrap() <= declaration["end"].as_u64().unwrap()
        }));
        names.push(name["name"].as_str().unwrap());
    }
    assert_eq!(names, ["Due", "Twin", "Earlier", "Due"]);
    assert_eq!(json!(names), vectors["valid"]["source_target_names"]);
    assert_eq!(rows[0]["required_temporal"], rows[1]["required_temporal"]);
    assert_ne!(
        rows[0]["temporal_occurrence"],
        rows[1]["temporal_occurrence"]
    );
    assert_eq!(rows[0]["protocol"], rows[1]["protocol"]);
    assert_eq!(rows[0]["requirement_position"], 0);
    assert_eq!(rows[1]["requirement_position"], 2);
    assert_eq!(rows[0]["temporal_declaration_position"], 1);
    assert_eq!(rows[1]["temporal_declaration_position"], 2);
    assert_eq!(rows[2]["temporal_declaration_position"], 0);
    assert_eq!(rows[3]["temporal_declaration_position"], 1);
    assert_ne!(rows[0]["protocol"], rows[3]["protocol"]);
    assert_eq!(rows[0]["required_temporal"], rows[3]["required_temporal"]);
    assert_eq!(
        rows[0]["temporal_occurrence"],
        rows[3]["temporal_occurrence"]
    );

    let case = |name: &str| {
        array(&vectors["refusals"])
            .iter()
            .find(|case| case["name"] == name)
            .expect("published reader vector")
    };
    let extra = &case("extra-valid-local-temporal-target")["rows"][1];
    let extra_target = &extra["required_temporal"];
    assert_eq!(
        node(&local, extra_target).unwrap()["semantic_form"],
        "temporal_clause"
    );
    assert!(!requires(
        node(&local, &extra["protocol"]).unwrap(),
        extra_target
    ));

    let swapped = &case("swapped-valid-local-protocol-owner")["rows"][2];
    assert_ne!(swapped["protocol"], rows[2]["protocol"]);
    assert_eq!(swapped["required_temporal"], rows[2]["required_temporal"]);
    let swapped_owner = node(&local, &swapped["protocol"]).unwrap();
    assert_eq!(swapped_owner["semantic_form"], "protocol_clause");
    assert!(!requires(swapped_owner, &swapped["required_temporal"]));

    let wrong_form = &case("local-wrong-target-form")["rows"][0]["required_temporal"];
    assert_ne!(
        node(&local, wrong_form).unwrap()["semantic_form"],
        "temporal_clause"
    );
    let foreign_target = &case("genuine-foreign-temporal-target")["rows"][0]["required_temporal"];
    assert!(node(&local, foreign_target).is_none());
    assert_eq!(
        node(&foreign, foreign_target).unwrap()["semantic_form"],
        "temporal_clause"
    );

    let conflict = case("conflicting-package-position-for-one-target-across-two-owners");
    let earlier = &conflict["rows"][0];
    let later = &conflict["rows"][3];
    assert_ne!(earlier["protocol"], later["protocol"]);
    assert_eq!(earlier["required_temporal"], later["required_temporal"]);
    assert_eq!(earlier["temporal_occurrence"], later["temporal_occurrence"]);
    assert_ne!(
        earlier["temporal_declaration_position"],
        later["temporal_declaration_position"]
    );
    assert_eq!(
        conflict["expect"]["pointer"],
        "/protocol_requirement_occurrences/3/temporal_declaration_position"
    );
}

fn population_groups(package: &Value) -> (Value, Value) {
    let viewed = operand_slots::index_view(package);
    let nodes = array(&viewed["semantic_graph"]["nodes"]);
    let mut bounds = Vec::new();
    let mut domains = Vec::new();
    for node in nodes.iter().filter(|node| {
        matches!(node["semantic_form"].as_str(), Some("state_clause" | "temporal_clause"))
    }) {
        let temporal = node["semantic_form"] == "temporal_clause";
        for occurrence in array(&node["occurrences"])
            .iter()
            .filter(|occurrence| occurrence["role"] == "claim")
        {
            bounds.push(json!({
                "clause": node["node_id"],
                "occurrence": occurrence,
                "bounds": []
            }));
            if temporal {
                domains.push(json!({
                    "clause": node["node_id"],
                    "occurrence": occurrence,
                    "domains": []
                }));
            }
        }
    }
    (json!(bounds), json!(domains))
}

#[test]
#[trace("TC-233", "FR-322-AC-288")]
fn protocol_occurrence_packages_cover_temporal_population_groups() {
    for (name, text) in [("same-package.json", LOCAL), ("foreign-package.json", FOREIGN)] {
        let package = parse(text);
        let (bounds, domains) = population_groups(&package);
        assert_eq!(package["checked_term_data"]["clause_population_bounds"], bounds, "{name}");
        assert_eq!(package["checked_term_data"]["clause_population_domains"], domains, "{name}");
    }
}
