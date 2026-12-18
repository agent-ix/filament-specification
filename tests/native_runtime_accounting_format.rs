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
#[trace("TC-278", "FR-323-AC-55", "FR-336-AC-29", "FR-461-AC-18")]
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

    let mut extra_policy_member = positive.clone();
    extra_policy_member["accounting_policy"] = json!("filament.value.accounting/v1");
    assert!(
        !validator.is_valid(&extra_policy_member),
        "unknown extra request member is refused"
    );

    let mut no_binding = positive.clone();
    no_binding["package"]
        .as_object_mut()
        .unwrap()
        .remove("accounting_identity");
    assert!(
        !validator.is_valid(&no_binding),
        "package binding is required"
    );
    for foreign in [
        "filament.value.accounting/v1",
        "filament.value.accounting/v3",
    ] {
        let mut foreign_binding = positive.clone();
        foreign_binding["package"]["accounting_identity"] = json!(foreign);
        assert!(
            !validator.is_valid(&foreign_binding),
            "foreign package identity {foreign} is refused"
        );
    }

    let mut partial_limits = positive;
    partial_limits["limits"]["accounting"]
        .as_object_mut()
        .unwrap()
        .remove("projection_bytes");
    assert!(!validator.is_valid(&partial_limits), "no limit inference");
}
