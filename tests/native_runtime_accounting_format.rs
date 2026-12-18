// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;
use jsonschema::validator_for;
use serde_json::{Value, json};

const SCHEMA: &str =
    include_str!("../proposals/filament-v1/definitions/native-runtime-v2.schema.json");
const VECTORS: &str =
    include_str!("../proposals/filament-v1/definitions/native-runtime-v2-vectors.json");

#[test]
#[trace(
    "TC-278",
    "FR-323-AC-55",
    "FR-323-AC-56",
    "FR-336-AC-29",
    "FR-461-AC-18"
)]
fn native_runtime_v2_has_one_closed_accounting_format() {
    let schema: Value = serde_json::from_str(SCHEMA).expect("schema JSON");
    let validator = validator_for(&schema).expect("native-runtime schema compiles");
    assert_eq!(schema["$id"], "urn:filament:native-runtime:v2");

    let vectors: Value = serde_json::from_str(VECTORS).expect("vector JSON");
    assert_eq!(vectors["format"], "filament.native-runtime/v2");
    assert_eq!(vectors["schema"], "native-runtime-v2.schema.json");
    let positive = vectors["positive"].clone();
    assert!(
        validator.is_valid(&positive),
        "complete v2 request is admitted"
    );
    assert_eq!(positive["contract_version"], "filament.native-runtime/v2");
    assert_eq!(
        positive["package"]["accounting_identity"],
        "filament.value.accounting/v2"
    );
    assert_eq!(
        positive["limits"]["accounting"].as_object().unwrap().len(),
        11
    );

    let mut old = positive.clone();
    old["contract_version"] = vectors["former_format"].clone();
    assert!(!validator.is_valid(&old), "former format has no fallback");

    let mut unknown_extra_member = positive.clone();
    let member = vectors["unknown_extra_member"]
        .as_str()
        .expect("unknown extra request member name");
    unknown_extra_member[member] = json!("filament.value.accounting/v2");
    assert!(
        !validator.is_valid(&unknown_extra_member),
        "{member} is an unknown extra request member"
    );

    for refusal in vectors["checked_package_binding_refusals"]
        .as_array()
        .expect("nested checked-package refusal vectors")
    {
        let mut candidate = positive.clone();
        let pointer = refusal["pointer"].as_str().expect("mutation pointer");
        if refusal["remove"].as_bool() == Some(true) {
            let (parent, member) = pointer.rsplit_once('/').expect("member pointer");
            candidate
                .pointer_mut(parent)
                .and_then(Value::as_object_mut)
                .expect("package reference object")
                .remove(member)
                .expect("binding member exists");
        } else {
            *candidate
                .pointer_mut(pointer)
                .expect("binding pointer exists") = refusal["replacement"].clone();
        }
        assert_eq!(refusal["outcome"], "refused:malformed_wire");
        assert!(
            !validator.is_valid(&candidate),
            "{} is refused by the native-runtime v2 schema",
            refusal["id"]
        );
    }

    let physical = &vectors["physical_failure_after_paid_grant"];
    assert_eq!(physical["id"], "V2-PHYSICAL-FAILURE-RETAINS-OWNING-SNAPSHOT");
    assert_eq!(
        physical["events"][0],
        json!({
            "event":"evaluation.call",
            "location":"/body/call",
            "delta":{"work_units":"1"}
        })
    );
    assert_eq!(physical["physical_failure"]["code"], "resource_exhausted");
    assert_eq!(physical["physical_failure"]["cause"], "allocation-failed");
    assert_eq!(physical["physical_failure"]["requested"], "4096");
    assert_eq!(physical["expected"]["status"], "failed");
    assert!(physical["expected"]["stop"].is_null());
    assert!(physical["expected"]["failure_snapshot"].is_null());
    assert_eq!(
        physical["expected"]["owning_account_snapshot"],
        json!({
            "integer_bits":"0", "decimal_digits":"0", "scale_expansion":"0",
            "text_input_bytes":"0", "text_scalars":"0", "normalized_scalars":"0",
            "unit_edges":"0", "value_occurrences":"0", "work_units":"1",
            "result_units":"0", "projection_bytes":"0"
        })
    );

    let mut partial_limits = positive;
    partial_limits["limits"]["accounting"]
        .as_object_mut()
        .unwrap()
        .remove("projection_bytes");
    assert!(!validator.is_valid(&partial_limits), "no limit inference");
}
