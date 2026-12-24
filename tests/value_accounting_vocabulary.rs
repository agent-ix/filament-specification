// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;
use serde_json::{Value, json};
use std::collections::BTreeSet;

const VALUE_LIMITS: [&str; 8] = [
    "integer_bits",
    "decimal_digits",
    "scale_expansion",
    "text_input_bytes",
    "text_scalars",
    "normalized_scalars",
    "unit_edges",
    "value_occurrences",
];

fn value(value: &str) -> Value {
    serde_json::from_str(value).expect("valid published JSON")
}

fn required_names(schema: &Value, path: &[&str]) -> BTreeSet<String> {
    let mut current = schema;
    for key in path {
        current = &current[*key];
    }
    current["required"]
        .as_array()
        .expect("required fields")
        .iter()
        .map(|name| name.as_str().expect("field name").to_owned())
        .collect()
}

fn expected_value_limits() -> BTreeSet<String> {
    VALUE_LIMITS.iter().map(|name| (*name).to_owned()).collect()
}

fn reject_legacy_package_identities(value: &Value) {
    match value {
        Value::Object(object) => {
            if let Some(Value::Array(selections)) = object.get("definition_selections") {
                assert!(
                    selections
                        .iter()
                        .all(|selection| selection["identity"] != "filament.value.accounting/v1"),
                    "serialized packages do not select the removed definition"
                );
            }
            for child in object.values() {
                reject_legacy_package_identities(child);
            }
        }
        Value::Array(rows) => rows.iter().for_each(reject_legacy_package_identities),
        Value::String(text) if text.starts_with('{') || text.starts_with('[') => {
            if let Ok(nested) = serde_json::from_str::<Value>(text) {
                reject_legacy_package_identities(&nested);
            }
        }
        _ => {}
    }
}

#[trace("TC-426", "FR-461-AC-9")]
#[test]
fn published_value_limit_schemas_have_no_charge_counters() {
    let corpus: Value = value(include_str!(
        "../proposals/conformance-corpus-v1/schema.json"
    ));
    let provider: Value = value(include_str!("../proposals/backend-provider-v1/schema.json"));
    let expected = expected_value_limits();

    let corpus_limits = &corpus["$defs"]["ScalarLimits"];
    assert_eq!(
        required_names(&corpus, &["$defs", "ScalarLimits"]),
        expected
    );
    assert_eq!(
        corpus_limits["properties"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<BTreeSet<_>>(),
        expected
    );
    let provider_limits = &provider["$defs"]["DiagnosticScalarLimits"];
    assert_eq!(
        required_names(&provider, &["$defs", "DiagnosticScalarLimits"]),
        expected
    );
    assert_eq!(
        provider_limits["properties"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<BTreeSet<_>>(),
        expected
    );

    for (schema, forbidden) in [
        (&corpus, ["result_units", "projection_bytes"].as_slice()),
        (
            &provider,
            ["DiagnosticChargePoint", "DiagnosticAccountingStop"].as_slice(),
        ),
    ] {
        let text = schema.to_string();
        for field in forbidden {
            assert!(!text.contains(field), "obsolete schema member {field}");
        }
    }
    assert!(!corpus.to_string().contains("accounting_limits"));
    let physical_stop = &provider["$defs"]["DiagnosticPhysicalStop"];
    assert_eq!(
        physical_stop["properties"]["physical"]["properties"]["class"]["enum"],
        json!(["workspace", "storage"])
    );
    for required in ["class", "setting", "bound", "requested", "unit"] {
        assert!(
            physical_stop["properties"]["physical"]["required"]
                .as_array()
                .unwrap()
                .iter()
                .any(|field| field == required),
            "PhysicalStop requires {required}"
        );
    }
}

#[trace("TC-426", "FR-331-AC-79", "FR-331-AC-80")]
#[test]
fn frame_replay_and_package_fixtures_have_no_accounting_identity_or_rows() {
    for (fixture, contents) in [
        (
            "frame-replay-structural/packet.json",
            include_str!(
                "../proposals/conformance-corpus-v1/fixtures/frame-replay-structural/packet.json"
            ),
        ),
        (
            "frame-replay-structural/duplicate-member.json",
            include_str!(
                "../proposals/conformance-corpus-v1/fixtures/frame-replay-structural/duplicate-member.json"
            ),
        ),
        (
            "frame-replay-captured/reproduced/request.json",
            include_str!(
                "../proposals/conformance-corpus-v1/fixtures/frame-replay-captured/reproduced/request.json"
            ),
        ),
        (
            "frame-replay-captured/permitted-sibling/request.json",
            include_str!(
                "../proposals/conformance-corpus-v1/fixtures/frame-replay-captured/permitted-sibling/request.json"
            ),
        ),
        (
            "frame-replay-captured/refused/request.json",
            include_str!(
                "../proposals/conformance-corpus-v1/fixtures/frame-replay-captured/refused/request.json"
            ),
        ),
    ] {
        let document: Value = value(contents);
        let text = document.to_string();
        assert!(!text.contains("run_limits"), "{fixture}");
        assert!(!text.contains("charges"), "{fixture}");
        assert!(!text.contains("accounting_limits"), "{fixture}");
        reject_legacy_package_identities(&document);
    }
}

#[trace("TC-426")]
#[test]
fn value_limit_definition_has_eight_limits_and_portable_stops() {
    const DEFINITION: &str =
        include_str!("../proposals/filament-v1/definitions/value-accounting.md");
    const QUANTITY_VECTORS: &str =
        include_str!("../spec/test-cases/TC-187-quantity-and-unit-conversion.md");
    let listed: BTreeSet<_> = VALUE_LIMITS
        .iter()
        .filter(|setting| DEFINITION.contains(&format!("`{setting}`")))
        .map(|setting| (*setting).to_owned())
        .collect();
    assert_eq!(listed, expected_value_limits());
    for required in [
        "value-limit",
        "physical-stop",
        "PhysicalStop",
        "power_product_bits",
        "certified fixed-",
        "workspace",
        "storage",
        "requested",
        "search-limit",
        "live-frames",
        "deadline",
        "cancelled",
        "at-least",
        "numeric lower bound",
        "unrepresentable",
        "monotonic deadline",
        "counter is diagnostic only",
    ] {
        assert!(
            DEFINITION.contains(required),
            "missing contract term {required}"
        );
    }
    for removed in [
        "filament.value.accounting/v1",
        "work_units",
        "result_units",
        "projection_bytes",
        "charge_point",
    ] {
        assert!(
            !DEFINITION.contains(removed),
            "removed contract term {removed}"
        );
    }
    let power_sizing = QUANTITY_VECTORS
        .lines()
        .find(|line| line.starts_with("| U13 |"))
        .expect("U13 power-size qualification row");
    assert!(power_sizing.contains("stops on the exponent operand"));
    assert!(power_sizing.contains("admits the 65-bit exponent and stops on the result"));
    assert!(power_sizing.contains("3^2` with 83 workspace bytes returns top-level `Physical`"));
    assert!(power_sizing.contains("with 84 bytes it refines and returns a value-limit stop"));
    let sum_size = QUANTITY_VECTORS
        .lines()
        .find(|line| line.starts_with("| U46 |"))
        .expect("U46 final-prefix qualification row");
    assert!(sum_size.contains("bound 2 admits the operands"));
    assert!(sum_size.contains("bound: 2, needed: {kind: exact, size: 3}"));
}
