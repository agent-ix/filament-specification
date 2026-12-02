// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Original semantic transition refusals through the published shared schema.

use super::{composed, definition, positive};
use ix_trace_rs::trace;
use serde_json::{Value, json};

fn native_refusals() -> Vec<Value> {
    let mut cases = vec![];
    for site in [
        json!({"type":"operation"}),
        json!({"type":"receiver"}),
        json!({"type":"argument","index":"0"}),
        json!({"type":"argument","index":"18446744073709551615"}),
    ] {
        cases.push(json!({"code":"invalid_model_transition","cause":"noncanonical-text","detail":{"site":site}}));
    }
    cases.push(json!({"code":"invalid_model_transition","cause":"null-receiver","detail":{"site":{"type":"receiver"}}}));
    cases.push(json!({"code":"invalid_model_transition","cause":"noncanonical-identity"}));
    cases
}

#[trace("FR-272-AC-35", "FR-331-AC-84")]
#[test]
fn model_transition_refusals_preserve_closed_native_sites() {
    let schema = definition("DiagnosticCause");
    let native = definition("ModelTransitionDiagnostic");
    let cases = native_refusals();
    for good in &cases {
        assert!(schema.is_valid(good), "original refusal: {good}");
        assert!(native.is_valid(good), "closed native definition: {good}");
        let wire = serde_json::to_string(good).expect("fixture encodes");
        assert_eq!(serde_json::from_str::<Value>(&wire).unwrap(), *good);
        for code in [
            "runtime_invariant",
            "invalid_runtime_input",
            "noncanonical_wire",
        ] {
            let mut bad = good.clone();
            bad["code"] = json!(code);
            assert!(
                !schema.is_valid(&bad),
                "native cause cannot change family: {bad}"
            );
        }
        for cause in ["unknown", "NotCanonicalJson", "noncanonical-text-extra"] {
            let mut bad = good.clone();
            bad["cause"] = json!(cause);
            assert!(!schema.is_valid(&bad), "closed native cause: {bad}");
        }
        let mut extra = good.clone();
        extra["message"] = json!("not a classification");
        assert!(!schema.is_valid(&extra));
        assert!(!native.is_valid(&extra));
    }
    for bad_detail in [
        Value::Null,
        json!({}),
        json!({"site":"receiver"}),
        json!({"site":{"type":"other"}}),
        json!({"site":{"type":"receiver","index":"0"}}),
        json!({"site":{"type":"operation","index":"0"}}),
        json!({"site":{"type":"argument"}}),
        json!({"site":{"type":"argument","index":"0","other":0}}),
        json!({"site":{"type":"operation"},"path":"/operation"}),
    ] {
        let mut bad = cases[0].clone();
        bad["detail"] = bad_detail;
        assert!(
            !schema.is_valid(&bad),
            "native site remains typed and closed: {bad}"
        );
    }
    let mut missing = cases[0].clone();
    missing.as_object_mut().unwrap().remove("detail");
    assert!(!schema.is_valid(&missing), "constructor site is required");
    for index in [
        json!(0),
        json!(-1),
        json!("-1"),
        json!("00"),
        json!("+1"),
        json!("18446744073709551616"),
    ] {
        let mut bad = cases[2].clone();
        bad["detail"]["site"]["index"] = index;
        assert!(
            !schema.is_valid(&bad),
            "native argument index is exact: {bad}"
        );
    }
    for site in [
        json!({"type":"operation"}),
        json!({"type":"argument","index":"0"}),
        json!({"type":"receiver","index":"0"}),
    ] {
        let mut bad = cases[4].clone();
        bad["detail"]["site"] = site;
        assert!(
            !schema.is_valid(&bad),
            "NullReceiver cannot occur at this site: {bad}"
        );
    }
    for detail in [
        json!({}),
        json!({"site":{"type":"operation"}}),
        json!({"site":{"type":"receiver"}}),
    ] {
        let mut bad = cases[5].clone();
        bad["detail"] = detail;
        assert!(
            !schema.is_valid(&bad),
            "identity refusal has no invented site: {bad}"
        );
    }
}

#[trace("FR-331-AC-84")]
#[test]
fn model_transition_refusals_remain_refusals_in_diagnostic_completion() {
    let cause = definition("LoadBufferingDiagnosticCause");
    let stream = definition("LoadBufferingDiagnosticStream");
    let outcome = definition("OutcomeStage");
    let original = composed(&positive("diagnostic-stream-outcome"));
    for diagnostic in native_refusals() {
        let refusal = json!({"type":"refused","diagnostic":diagnostic});
        assert!(cause.is_valid(&refusal));
        let mut document = original.clone();
        document["accounting"][3]["load_buffering_diagnostics"]["cause"] = refusal;
        let completion = &document["accounting"][3]["load_buffering_diagnostics"];
        assert!(stream.is_valid(completion));
        assert!(
            outcome.is_valid(&document),
            "same native terminal record admits the refusal"
        );
        assert_eq!(completion["status"], "incomplete");
        assert_eq!(
            completion["warnings"],
            original["accounting"][3]["load_buffering_diagnostics"]["warnings"]
        );
        let mut restored = document.clone();
        restored["accounting"][3]["load_buffering_diagnostics"]["cause"] =
            original["accounting"][3]["load_buffering_diagnostics"]["cause"].clone();
        assert_eq!(
            restored, original,
            "refusal projection changes no verdict, identity or usage member"
        );
        for outcome in ["fault", "stopped", "incomplete"] {
            let bad = json!({"type":"native-stopped","outcome":outcome,"diagnostic":diagnostic});
            assert!(
                !cause.is_valid(&bad),
                "a native refusal cannot become {outcome}"
            );
        }
    }
    for unchanged in [
        json!({"type":"refused","diagnostic":{"code":"invalid_runtime_input","cause":"invalid-value","detail":{"path":"/input"}}}),
        json!({"type":"native-stopped","outcome":"stopped","diagnostic":{"code":"resource_exhausted","cause":"allocation-failed","detail":{"requested":"4096"}}}),
        json!({"type":"native-stopped","outcome":"stopped","diagnostic":{"code":"stage_limit_exceeded","cause":"input-bytes-exceeded","detail":{"bound":"4","actual":"5","setting":"identity.input_bytes"}}}),
    ] {
        assert!(
            cause.is_valid(&unchanged),
            "existing native classification remains admitted"
        );
    }
}

#[trace("FR-271-AC-9", "FR-272-AC-35")]
#[test]
fn model_transition_catalog_rows_preserve_the_same_three_native_variants() {
    let values = include_str!("../../spec/objects/foundation/FR-271-diagnostic-code-vocabulary.md");
    let rows: Vec<_> = values
        .lines()
        .filter(|line| line.starts_with("| `invalid_model_transition` |"))
        .collect();
    assert_eq!(rows.len(), 1);
    assert!(rows[0].contains("Category refusal"));
    for source in [
        include_str!("../../spec/objects/foundation/FR-272-typed-diagnostic-cause.md"),
        filament_specification::NATIVE_DIAGNOSTICS,
    ] {
        let rows: Vec<_> = source
            .lines()
            .filter(|line| line.starts_with("| `invalid_model_transition` |"))
            .collect();
        assert_eq!(rows.len(), 1);
        let variants: Vec<_> = rows[0]
            .split('|')
            .nth(2)
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .split('`')
            .skip(1)
            .step_by(2)
            .collect();
        assert_eq!(
            variants,
            [
                "noncanonical-text",
                "null-receiver",
                "noncanonical-identity"
            ]
        );
        for required in [
            "NotCanonicalJson",
            "NullReceiver",
            "IdentityRefusal::NonCanonical",
            "U64String",
            "receiver",
            "argument",
        ] {
            assert!(
                rows[0].contains(required),
                "original variant/payload {required} is normative"
            );
        }
    }
}

#[trace("FR-272-AC-35", "FR-331-AC-84")]
#[test]
fn model_transition_resource_refusals_keep_the_existing_pairs_and_original_optional_site() {
    let schema = definition("DiagnosticCause");
    for original in [
        json!({"code":"resource_exhausted","cause":"allocation-failed","detail":{"requested":"4096"}}),
        json!({"code":"stage_limit_exceeded","cause":"input-bytes-exceeded","detail":{"kind":"input-bytes-exceeded","bound":"4","actual":"5","setting":"identity.input_bytes"}}),
    ] {
        assert!(
            schema.is_valid(&original),
            "the site-free native identity refusal stays valid"
        );
        for site in [
            json!({"type":"operation"}),
            json!({"type":"receiver"}),
            json!({"type":"argument","index":"17"}),
        ] {
            let mut located = original.clone();
            located["detail"]["site"] = site;
            assert!(
                schema.is_valid(&located),
                "an original constructor site remains typed"
            );
            located["detail"].as_object_mut().unwrap().remove("site");
            assert_eq!(
                located, original,
                "site context changes no original cause/request/bound"
            );
        }
        for site in [
            json!("receiver"),
            json!({"type":"other"}),
            json!({"type":"argument"}),
            json!({"type":"argument","index":17}),
            json!({"type":"receiver","index":"17"}),
        ] {
            let mut bad = original.clone();
            bad["detail"]["site"] = site;
            assert!(
                !schema.is_valid(&bad),
                "present original site obeys the shared grammar: {bad}"
            );
        }
    }
}
