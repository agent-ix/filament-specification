// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;
use jsonschema::validator_for;
use serde_json::{Value, json};

const SCHEMA: &str = include_str!("../proposals/checked-package-v2/schema.json");

#[test]
#[trace("TC-2130", "FR-322-AC-684", "FR-306-AC-1")]
fn checked_package_uses_one_accounting_format_without_policy_selection() {
    let schema: Value = serde_json::from_str(SCHEMA).expect("valid checked-package schema");
    let _compiled = validator_for(&schema).expect("checked-package schema compiles");
    assert_eq!(schema["$id"], "urn:filament:checked-package:v3");
    assert_eq!(
        schema["properties"]["contract_version"]["const"],
        "filament.checked-package/v3"
    );
    assert_eq!(
        schema["properties"]["accounting_identity"]["const"],
        "filament.value.accounting/v2"
    );

    let package_schema = validator_for(&schema).expect("package validator compiles");
    let fixture: Value = serde_json::from_str(include_str!(
        "../proposals/checked-package-v2/fixtures/positive-all-families.json"
    ))
    .expect("positive package fixture parses");
    assert!(
        package_schema.is_valid(&fixture),
        "fixed accounting binding is admitted"
    );
    let mut missing = fixture.clone();
    missing
        .as_object_mut()
        .unwrap()
        .remove("accounting_identity");
    assert!(
        !package_schema.is_valid(&missing),
        "missing root binding is refused"
    );
    for foreign in [
        "filament.value.accounting/v1",
        "filament.value.accounting/v3",
    ] {
        let mut mismatch = fixture.clone();
        mismatch["accounting_identity"] = json!(foreign);
        assert!(
            !package_schema.is_valid(&mismatch),
            "foreign binding {foreign} is refused"
        );
    }
    let mut obsolete_member = fixture.clone();
    obsolete_member["accounting_policy"] = json!("filament.value.accounting/v2");
    assert!(
        !package_schema.is_valid(&obsolete_member),
        "the former root member is not an alias"
    );

    let version = validator_for(&schema["properties"]["contract_version"])
        .expect("contract version validator compiles");
    assert!(version.is_valid(&json!("filament.checked-package/v3")));
    assert!(
        !version.is_valid(&json!("filament.checked-package/v2")),
        "old format is unknown"
    );

    let mut lock_selector = fixture.clone();
    let item = lock_selector["lock"]["profile_selections"][0]
        .as_object_mut()
        .expect("a real profile selection item");
    item.insert("role".to_owned(), json!("execution_accounting"));
    item.insert(
        "definition".to_owned(),
        json!({"authority":"agent-ix", "identity":"filament.value.accounting/v2"}),
    );
    assert!(
        !package_schema.is_valid(&lock_selector),
        "the closed lock has no accounting selector row"
    );

    let selection = json!({
        "$schema": schema["$schema"],
        "$defs": schema["$defs"],
        "$ref": "#/$defs/Selection"
    });
    let selection = validator_for(&selection).expect("selection validator compiles");
    assert!(
        !selection.is_valid(&json!({
            "role": "execution_accounting",
            "definition": {"authority": "agent-ix", "identity": "filament.value.accounting/v2"}
        })),
        "accounting is not selected by a lock member"
    );
}
