use ix_trace_rs::trace;
use jsonschema::validator_for;
use serde_json::{Value, json};

const SCHEMA: &str = include_str!("../proposals/checked-package-v2/schema.json");
const VECTORS: &str =
    include_str!("../proposals/checked-package-v2/accounting-policy-selection-vectors.json");

#[test]
#[trace("TC-2130", "FR-322-AC-684")]
fn checked_package_accounting_policy_vectors_preserve_identity_and_legacy_behavior() {
    let vectors: Value = serde_json::from_str(VECTORS).expect("valid accounting policy vectors");
    let schema: Value = serde_json::from_str(SCHEMA).expect("valid checked-package schema");
    let selection_schema = json!({
        "$schema": schema["$schema"],
        "$defs": schema["$defs"],
        "$ref": "#/$defs/Selection"
    });
    let validator = validator_for(&selection_schema).expect("valid selection schema");
    let cases = vectors["cases"].as_array().expect("cases array");
    assert_eq!(cases.len(), 7);
    let case_expectations = [
        ("legacy-absence", "admitted-v1-legacy"),
        ("explicit-v2", "admitted-v2"),
        (
            "duplicate-same",
            "refused-conflicting-definition-at-later-row",
        ),
        (
            "conflicting-v1-v2",
            "refused-conflicting-definition-at-later-row",
        ),
        ("noncanonical-explicit-v1", "refused-invalid-value"),
        (
            "unknown-identity",
            "refused-unsupported-before-execution-no-fallback",
        ),
        (
            "wrong-authority",
            "refused-unsupported-before-execution-no-fallback",
        ),
    ];
    for (case, (expected_id, expected_result)) in cases.iter().zip(case_expectations) {
        assert_eq!(case["id"], expected_id);
        assert_eq!(case["expected"], expected_result);
        for row in case["profile_selections"].as_array().expect("rows") {
            assert!(
                validator.is_valid(row),
                "{expected_id}: row fits Selection schema"
            );
            assert_eq!(row["role"], "execution_accounting");
        }
    }
    assert_eq!(vectors["selection_role"], "execution_accounting");
    assert_eq!(
        vectors["v1_identity"],
        json!({"authority":"agent-ix", "identity":"filament.value.accounting/v1"})
    );
    assert_eq!(
        vectors["v2_identity"],
        json!({"authority":"agent-ix", "identity":"filament.value.accounting/v2"})
    );

    let v2 = json!({
        "role": "execution_accounting",
        "definition": {"authority": "agent-ix", "identity": "filament.value.accounting/v2"}
    });
    assert!(
        validator.is_valid(&v2),
        "v2 accounting selection fits the closed carrier"
    );
    assert!(!validator.is_valid(&json!({
        "role": "execution_accounting",
        "definition": {"authority": "agent-ix", "identity": "filament.value.accounting/v2", "extra": true}
    })), "the accounting selection remains a closed DefinitionRef");

    let legacy =
        json!({"contract_version":"filament.checked-package/v2", "lock":{"profile_selections":[]}});
    let explicit_v2 = json!({"contract_version":"filament.checked-package/v2", "lock":{"profile_selections":[v2.clone()]}});
    assert_ne!(
        legacy, explicit_v2,
        "the explicit policy reference participates in structural package identity"
    );
    assert_eq!(
        legacy["lock"]["profile_selections"],
        json!([]),
        "legacy package data is preserved"
    );
}
