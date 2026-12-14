// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Scoped timed guard schema and authored wire qualification.

use ix_trace_rs::trace;
use serde_json::{Value, json};

#[path = "support/operand_slots.rs"]
mod operand_slots;

const SCHEMA: &str = include_str!("../proposals/checked-package-v2/schema.json");
const BASE: &str = include_str!("../proposals/checked-package-v2/fixtures/positive-timed-clause-nodes.json");

fn aggregate(members: Vec<Value>) -> Value {
    json!({"term":"aggregate", "members":members})
}

fn binding(name: &str, value: Value) -> Value {
    json!({"term":"binding", "name":name, "value":value})
}

fn reference(target: &Value) -> Value {
    json!({"term":"reference", "target":target})
}

fn text(value: &str) -> Value {
    json!({"term":"literal", "type":{"package":"example", "path":["scalar_type","text"],"ordinal":0},"value_kind":"text","value":value})
}

fn node_id(path: Vec<Value>) -> Value {
    json!({"package":"example", "path":path, "ordinal":0})
}

fn replace(value: &mut Value, old: &Value, new: &Value) {
    if value == old {
        *value = new.clone();
    } else {
        match value {
            Value::Array(items) => items.iter_mut().for_each(|item| replace(item, old, new)),
            Value::Object(items) => items.values_mut().for_each(|item| replace(item, old, new)),
            _ => {}
        }
    }
}

fn authored_package() -> (Value, Value) {
    let mut package = operand_slots::index_view(&serde_json::from_str(BASE).expect("clause base"));
    let base_nodes = package["semantic_graph"]["nodes"].as_array().expect("nodes").clone();
    let id = |index: usize| base_nodes[index]["node_id"].clone();
    let mut place = base_nodes[57].clone();
    replace(&mut place, &json!("ts"), &json!("us"));
    replace(&mut place, &json!("ix://acme/orders/Order/ts"), &json!("ix://acme/orders/Order/us"));
    // The original collection's bound belongs to its resolved field row.
    place["body"]["members"][1]["value"]["members"][1]["members"][4]["value"]["value"] = json!("unbounded");
    place["body"]["members"][2]["value"]["members"][0]["members"][6]["value"]["value"] = json!("unbounded");
    replace(&mut place["node_id"]["path"], &json!("3"), &json!("unbounded"));
    place["semantic_type"] = place["node_id"].clone();
    let place_id = place["node_id"].clone();
    let set_id = node_id(vec![json!("composite_type"),json!("set"),json!({"node":24})]);
    let set = json!({"schema_version":{"major":2,"minor":0},"node_tag":"composite_type","semantic_form":"set","node_id":set_id,"semantic_type":set_id,"occurrences":[{"role":"generated","ordinal":0}],"dependencies":[id(24)],"body":aggregate(vec![reference(&id(24))])});
    let domain_id = node_id(vec![json!("expression"),json!("presence_read"),json!({"node":89}),json!({"node":65}),json!("filament.op.option.slots"),json!("slots"),json!({"node":90})]);
    let mut domain = base_nodes[68].clone();
    domain["node_id"] = domain_id.clone();
    domain["semantic_type"] = set_id.clone();
    domain["dependencies"] = json!([place_id,id(65),set_id]);
    domain["body"] = json!({"term":"application","operation":{"identity":"filament.op.option.slots","laws":[],"leaves":[],"member":null,"mode":null},"operator":"slots","arguments":[reference(&place_id),reference(&id(65))],"result_type":set_id});
    let mut constraints = Vec::new();
    for (comparison, bound) in [("lt", "5/1000"), ("gt", "7/1000")] {
        let mut constraint = base_nodes[76].clone();
        constraint["body"]["members"][1]["value"] = reference(&place_id);
        constraint["body"]["members"][2]["value"] = reference(&id(65));
        constraint["body"]["members"][3]["value"] = aggregate(vec![reference(&id(66))]);
        constraint["body"]["members"][4]["value"] = text(comparison);
        constraint["body"]["members"][5]["value"]["value"] = json!(bound);
        constraint["node_id"] = node_id(vec![json!("timed_model"),json!("clock_constraint"),json!("kind"),json!({"node":23}),json!("place"),json!({"node":89}),json!("owner"),json!({"node":65}),json!("slots"),json!({"node":66}),json!("comparison"),json!(comparison),json!("bound"),json!({"node":43}),json!(bound)]);
        constraint["semantic_type"] = constraint["node_id"].clone();
        constraint["dependencies"] = json!([place_id,id(65),id(66)]);
        constraints.push(constraint);
    }
    let predicate = binding("predicate", reference(&id(4)));
    let parts: Vec<_> = constraints.iter().map(|constraint| aggregate(vec![predicate.clone(),reference(&constraint["node_id"])] )).collect();
    let family = aggregate(vec![binding("domain",reference(&domain_id)),binding("binders",aggregate(vec![reference(&id(66))])),binding("quantifier",text("each")),binding("parts",aggregate(parts))]);
    let mut guard = base_nodes[47].clone();
    guard["body"] = aggregate(vec![binding("operation",reference(&id(70))),binding("parts",aggregate(vec![aggregate(vec![predicate,binding("families",aggregate(vec![family]))])]))]);
    guard["node_id"] = node_id(vec![json!("timed_model"),json!("clock_guard"),json!("operation"),json!({"node":70}),json!("parts"),json!("predicate"),json!({"node":4}),json!("families"),json!("part"),json!("0"),json!("family"),json!("0"),json!("domain"),json!({"node":91}),json!("binders"),json!({"node":66}),json!("quantifier"),json!("each"),json!("parts"),json!("part"),json!("0"),json!("predicate"),json!({"node":4}),json!("constraints"),json!({"node":92}),json!("end_part"),json!("part"),json!("1"),json!("predicate"),json!({"node":4}),json!("constraints"),json!({"node":93}),json!("end_part"),json!("end_family")]);
    guard["semantic_type"] = guard["node_id"].clone();
    guard["dependencies"] = json!([id(4),id(66),id(70),domain_id,constraints[0]["node_id"],constraints[1]["node_id"]]);
    let guard_id = guard["node_id"].clone();
    let nodes = package["semantic_graph"]["nodes"].as_array_mut().expect("nodes");
    nodes.extend([place,set,domain,constraints[0].clone(),constraints[1].clone(),guard]);
    // Keep original clause membership and all carrier rows intact.
    let root = &mut nodes[52]["body"]["members"];
    root[3]["value"]["members"].as_array_mut().expect("places").insert(2,reference(&place_id));
    root[5]["value"]["members"].as_array_mut().expect("guards").insert(0,reference(&guard_id));
    root[8]["value"]["members"].as_array_mut().expect("constraints").extend(constraints.iter().map(|constraint| reference(&constraint["node_id"])));
    nodes[52]["dependencies"].as_array_mut().expect("root dependencies").extend([place_id,guard_id,constraints[0]["node_id"].clone(),constraints[1]["node_id"].clone()]);
    let mut document: Value = serde_json::from_str(include_str!("../proposals/checked-package-v2/domain-package-acme-timed-clauses.json")).expect("selected document");
    let mut field = document["types"][3]["fields"][2].clone();
    field["name"] = json!("us");
    field["identity"] = json!("ix://acme/orders/Order/us");
    field["multiplicity"].as_object_mut().expect("multiplicity").remove("upper");
    document["types"][3]["fields"].as_array_mut().expect("fields").push(field);
    (operand_slots::slot_view(&package),document)
}

#[trace("FR-322-AC-568", "FR-322-AC-569", "FR-322-AC-570")]
#[test]
fn scoped_guard_family_schema_qualification() {
    let schema: Value = serde_json::from_str(SCHEMA).expect("schema");
    let validator = jsonschema::validator_for(&schema).expect("validator");
    let (package, document) = authored_package();
    if std::env::var_os("GUARD_FAMILY_AUTHOR").is_some() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("proposals/checked-package-v2");
        std::fs::write(root.join("fixtures/positive-guard-families.json"),serde_json::to_vec_pretty(&package).expect("package JSON")).expect("write authored fixture");
        std::fs::write(root.join("domain-package-acme-guard-families.json"),serde_json::to_vec_pretty(&document).expect("document JSON")).expect("write selected document");
    }
    let errors: Vec<_> = validator.iter_errors(&package).map(|error|format!("{} at {}",error,error.instance_path())).collect();
    assert!(errors.is_empty(),"authored guard package schema: {errors:?}");
}
