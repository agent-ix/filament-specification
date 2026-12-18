use ix_trace_rs::trace;
use jsonschema::validator_for;
use serde_json::{Value, json};

const SCHEMA: &str = include_str!("../proposals/checked-package-v2/schema.json");

#[test]
#[trace("TC-2130", "FR-322-AC-684")]
fn checked_package_uses_one_accounting_format_without_policy_selection() {
    let schema: Value = serde_json::from_str(SCHEMA).expect("valid checked-package schema");
    let _compiled = validator_for(&schema).expect("checked-package schema compiles");
    assert_eq!(schema["$id"], "urn:filament:checked-package:v3");
    assert_eq!(schema["properties"]["contract_version"]["const"], "filament.checked-package/v3");
    assert!(schema["properties"].get("accounting_policy").is_none());

    let version = validator_for(&schema["properties"]["contract_version"])
        .expect("contract version validator compiles");
    assert!(version.is_valid(&json!("filament.checked-package/v3")));
    assert!(!version.is_valid(&json!("filament.checked-package/v2")), "old format is unknown");

    let selection = json!({
        "$schema": schema["$schema"],
        "$defs": schema["$defs"],
        "$ref": "#/$defs/Selection"
    });
    let selection = validator_for(&selection).expect("selection validator compiles");
    assert!(!selection.is_valid(&json!({
        "role": "execution_accounting",
        "definition": {"authority": "agent-ix", "identity": "filament.value.accounting/v2"}
    })), "accounting is not selected by a lock member");
}
