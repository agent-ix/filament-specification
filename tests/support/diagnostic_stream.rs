// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::{SCHEMA, VECTORS, apply, composed, definition, parsed, positive};
use ix_trace_rs::trace;
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// The explicit grant admits zero and the full native u64 range, while every
/// counter stays required and the scalar vocabulary stays shared.
#[trace("TC-431", "FR-331-AC-78")]
#[test]
fn tc_431_diagnostic_grant_preserves_native_bounds_and_scalar_vocabulary() {
    let grant = definition("LoadBufferingDiagnosticGrant");
    let document = composed(&positive("diagnostic-grant-request"));
    let good = &document["request"]["diagnostics"]["load_buffering"];
    assert!(grant.is_valid(good), "explicit zero and u64::MAX bounds");
    let limits = &good["scalar_limits"];
    let published = parsed(include_str!(
        "../../proposals/filament-v1/definitions/value-accounting-limit-kind-vectors.json"
    ));
    let names: BTreeSet<&str> = limits
        .as_object()
        .expect("scalar limits")
        .keys()
        .map(String::as_str)
        .collect();
    let expected: BTreeSet<&str> = published["limit_kinds"]
        .as_array()
        .expect("published scalar kinds")
        .iter()
        .map(|kind| kind.as_str().expect("kind"))
        .collect();
    assert_eq!(
        names, expected,
        "grant uses all eleven required scalar counters"
    );
    let mut paths = vec![
        "/retained_bytes".to_owned(),
        "/expansion_limits/max_candidates".to_owned(),
    ];
    paths.extend(names.iter().map(|kind| format!("/scalar_limits/{kind}")));
    for path in paths {
        for value in [
            json!(0),
            json!(-1),
            json!("-1"),
            json!("00"),
            json!("18446744073709551616"),
            Value::Null,
        ] {
            let mut bad = good.clone();
            *bad.pointer_mut(&path).expect("grant bound") = value;
            assert!(!grant.is_valid(&bad), "{path}: malformed bound refused");
        }
        let mut missing = good.clone();
        apply(&mut missing, &json!({"op":"remove","path":path})).expect("remove bound");
        assert!(!grant.is_valid(&missing), "{path}: every bound is explicit");
    }
    for path in ["", "/scalar_limits", "/expansion_limits"] {
        let mut extra = good.clone();
        extra
            .pointer_mut(path)
            .expect("grant object")
            .as_object_mut()
            .expect("object")
            .insert("private_default".into(), json!(1));
        assert!(!grant.is_valid(&extra), "{path}: closed grant object");
    }
}

/// Completion is independent of warning cardinality, and only this producer
/// may appear in the stream. This exercises the actual admitted definitions.
#[trace("TC-431", "FR-331-AC-79", "FR-331-AC-82")]
#[test]
fn tc_431_diagnostic_stream_completion_owns_its_producer_and_cause() {
    let stream = definition("LoadBufferingDiagnosticStream");
    let document = composed(&positive("diagnostic-stream-outcome"));
    for record in document["accounting"].as_array().expect("accounting") {
        let good = &record["load_buffering_diagnostics"];
        assert!(
            stream.is_valid(good),
            "all four status/cardinality combinations"
        );
        for field in ["owner", "status", "warnings", "usage"] {
            let mut bad = good.clone();
            bad.as_object_mut().expect("stream").remove(field);
            assert!(!stream.is_valid(&bad), "missing {field} is not completion");
        }
        for (field, value) in [
            ("status", json!("unknown")),
            ("owner", json!("fairness.strong-would-exclude")),
            ("usage", json!({"work_units":"0"})),
            ("warnings", Value::Null),
        ] {
            let mut bad = good.clone();
            bad[field] = value;
            assert!(!stream.is_valid(&bad), "invalid {field} refused");
        }
        let mut wrong_cause = good.clone();
        if good["status"] == "complete" {
            wrong_cause["cause"] = json!({"type":"cancelled","source":"requested"});
        } else {
            wrong_cause.as_object_mut().expect("stream").remove("cause");
        }
        assert!(
            !stream.is_valid(&wrong_cause),
            "cause exists exactly when incomplete"
        );
    }
    let mut record = document["accounting"][0].clone();
    record["settled_by"] = json!("disposition");
    record.as_object_mut().expect("record").remove("warnings");
    assert!(
        !definition("AccountingRecord").is_valid(&record),
        "disposition has no diagnostic frontier"
    );
    record
        .as_object_mut()
        .expect("record")
        .remove("load_buffering_diagnostics");
    assert!(
        definition("AccountingRecord").is_valid(&record),
        "legacy absence remains admitted without completion evidence"
    );
}

/// Native accounting stops use the single event schedule and closed descriptor.
#[trace(
    "TC-431",
    "FR-331-AC-101",
    "FR-331-AC-102",
    "FR-331-AC-103",
    "FR-323-AC-57"
)]
#[test]
fn tc_431_diagnostic_causes_preserve_native_settings_charges_and_cancellation() {
    let cause = definition("LoadBufferingDiagnosticCause");
    let accounting = definition("DiagnosticAccountingStop");
    let paid_snapshot = json!({
        "integer_bits":"0", "decimal_digits":"0", "scale_expansion":"0",
        "text_input_bytes":"0", "text_scalars":"0", "normalized_scalars":"0",
        "unit_edges":"0", "value_occurrences":"0", "work_units":"2",
        "result_units":"0", "projection_bytes":"4"
    });
    let stop = json!({
        "type":"accounting", "accounting_identity":"filament.value.accounting/v2",
        "cause":"limit-denied", "counter":"projection_bytes",
        "configured_bound":"8", "setting":"accounting.projection_bytes",
        "consumed":"4", "next_charge":"5", "attempted":"9",
        "event":{"kind":"projection-retention", "ordinal":"3", "kind_ordinal":"1", "route_position":"projection.field-map"},
        "paid_snapshot":paid_snapshot.clone()
    });
    assert!(
        accounting.is_valid(&stop),
        "new accounting stop is admitted"
    );
    let mut former_stop = stop.clone();
    former_stop["charge_point"] = json!("projection.retain");
    assert!(
        !accounting.is_valid(&former_stop),
        "v2 stop descriptors do not admit the former charge_point member"
    );
    let cancellation = json!({
        "type":"accounting", "accounting_identity":"filament.value.accounting/v2",
        "cause":"cancelled", "limit":"2", "consumed":"2",
        "event":{"kind":"evaluation.call", "ordinal":"2", "kind_ordinal":"1", "route_position":"evaluation.call"},
        "paid_snapshot":paid_snapshot.clone()
    });
    assert!(
        accounting.is_valid(&cancellation),
        "valid cancellation stop"
    );

    // This schema-only check ensures a physical allocator error cannot be
    // encoded as an accounting stop. The runtime's owning-account snapshot
    // behavior is a separate implementation seam.
    let physical_failure = json!({
        "code":"resource_exhausted",
        "cause":"allocation-failed",
        "detail":{"requested":"4096"}
    });
    assert!(
        !accounting.is_valid(&physical_failure),
        "physical failure is not relabeled as an accounting stop"
    );
    for (counter, setting) in [
        ("projection_bytes", "accounting.projection_bytes"),
        ("work_units", "accounting.work_units"),
        ("live_occurrences", "evaluation.live_occurrences"),
    ] {
        let mut valid = stop.clone();
        valid["counter"] = json!(counter);
        valid["setting"] = json!(setting);
        if counter == "live_occurrences" {
            valid["cause"] = json!("live-occurrence-limit");
        }
        valid["event"]["kind"] = json!(match counter {
            "projection_bytes" => "projection-retention",
            "live_occurrences" => "live-occurrence",
            _ => "evaluation.span",
        });
        assert!(
            accounting.is_valid(&valid),
            "valid {counter}/{setting} pair"
        );
    }
    for (counter, setting, event) in [
        (
            "projection_bytes",
            "model_check.max_states",
            "projection-retention",
        ),
        (
            "work_units",
            "accounting.projection_bytes",
            "evaluation.span",
        ),
        (
            "live_occurrences",
            "accounting.work_units",
            "live-occurrence",
        ),
        (
            "work_units",
            "accounting.work_units",
            "projection-retention",
        ),
        (
            "projection_bytes",
            "accounting.projection_bytes",
            "live-occurrence",
        ),
    ] {
        let mut bad = stop.clone();
        bad["counter"] = json!(counter);
        bad["setting"] = json!(setting);
        bad["event"]["kind"] = json!(event);
        assert!(
            !accounting.is_valid(&bad),
            "invalid counter/setting/event pair {counter}/{setting}/{event} is refused"
        );
    }
    let mut unknown_event = stop.clone();
    unknown_event["event"]["kind"] = json!("projection.private");
    assert!(
        !accounting.is_valid(&unknown_event),
        "unknown event is refused"
    );
    for source in ["requested", "deadline"] {
        let good = json!({"type":"cancelled","source":source});
        assert!(cause.is_valid(&good), "native cancellation source");
        for bad in [
            json!({"type":"cancelled"}),
            json!({"type":"cancelled","source":"timeout"}),
            json!({"type":"cancelled","source":source,"limit":"work_units"}),
        ] {
            assert!(
                !cause.is_valid(&bad),
                "cancellation is closed and cannot become a work shortage"
            );
        }
    }
    for good in [
        json!({"type":"refused","diagnostic":{"code":"invalid_runtime_input","cause":"invalid-value"}}),
        json!({"type":"undefined-evaluation","where":{"locus":{"node":{"ordinal":0,"package":"example","path":["Example","read"]},"occurrence":{"role":"expression","ordinal":0}}},"cause":"absent-key"}),
        json!({"type":"context-unavailable","reason":"dependency-unvisited"}),
        json!({"type":"context-unavailable","reason":"required-producer-context-unavailable"}),
    ] {
        assert!(cause.is_valid(&good), "structured native cause: {good}");
        let mut extra = good.clone();
        extra["message"] = json!("private text");
        assert!(
            !cause.is_valid(&extra),
            "structured cause refuses unknown member"
        );
    }
    let undefined = json!({
        "type":"undefined-evaluation",
        "where":{"locus":{"node":{"ordinal":0,"package":"example","path":["Example","read"]},"occurrence":{"role":"expression","ordinal":0}}},
        "cause":"absent-key", "detail":{"key":"sender","type":"Bindings"}
    });
    assert!(
        cause.is_valid(&undefined),
        "native catalog undefined fields survive"
    );
    for detail in [
        json!({}),
        json!({"key":1}),
        json!({"": "sender"}),
        Value::Null,
    ] {
        let mut bad = undefined.clone();
        bad["detail"] = detail;
        assert!(
            !cause.is_valid(&bad),
            "undefined detail is a nonempty catalog string map"
        );
    }
    for field in ["where", "cause"] {
        let mut bad = undefined.clone();
        bad.as_object_mut().expect("undefined cause").remove(field);
        assert!(!cause.is_valid(&bad), "undefined {field} required");
    }
    assert!(
        !definition("UndefinedEvaluation").is_valid(&undefined),
        "ordinary verdict undefined envelope remains closed"
    );
    let ordinary = definition("LimitReached");
    let good = json!({"type":"limit-reached","limit":"max_states","value":0,"setting":"exact_prob.max_product_working_bytes"});
    assert!(
        ordinary.is_valid(&good),
        "existing verdict limit and working-byte setting remain admitted"
    );
    let mut diagnostic_shape = good;
    diagnostic_shape["attempted"] = json!("1");
    assert!(
        !ordinary.is_valid(&diagnostic_shape),
        "ordinary verdict cause stays closed"
    );
}

/// Native incompleteness/fault/catalog-only stops and a non-Boolean result
/// retain distinct diagnostic forms rather than changing verdict cause sets.
#[trace("TC-431", "FR-331-AC-80")]
#[test]
fn tc_431_diagnostic_native_stops_keep_class_and_structured_catalog_data() {
    let cause = definition("LoadBufferingDiagnosticCause");
    let verdict = definition("IncompleteCause");
    let document = composed(&positive("diagnostic-native-stop-outcome"));
    let step = definition("DiagnosticAdmissionPathStep");
    for good in [
        json!({"tag":"field","name":"0"}),
        json!({"tag":"option_value"}),
        json!({"tag":"index","index":"0"}),
        json!({"tag":"index","index":"18446744073709551615"}),
    ] {
        assert!(
            step.is_valid(&good),
            "original native path distinction admitted: {good}"
        );
    }
    for bad in [
        json!({"tag":"field","index":"0"}),
        json!({"tag":"option_value","name":"value"}),
        json!({"tag":"member","name":"0"}),
        json!({"tag":"index","index":0}),
        json!({"tag":"index","index":"00"}),
        json!({"tag":"index","index":"18446744073709551616"}),
    ] {
        assert!(
            !step.is_valid(&bad),
            "malformed admission path step refused: {bad}"
        );
    }
    for record in document["accounting"].as_array().expect("accounting") {
        let good = &record["load_buffering_diagnostics"]["cause"];
        assert!(
            cause.is_valid(good),
            "native diagnostic cause admitted: {good}"
        );
        assert!(
            !verdict.is_valid(good),
            "diagnostic-only stop never enters verdict cause union"
        );
        let mut extra = good.clone();
        extra["value"] = json!(false);
        assert!(
            !cause.is_valid(&extra),
            "native stop is closed and does not assert false"
        );
        if good["type"] == "native-stopped" {
            if good["outcome"] == "incomplete" {
                let mut missing_path = good.clone();
                missing_path["diagnostic"]["detail"]
                    .as_object_mut()
                    .expect("native detail")
                    .remove("path");
                assert!(
                    !cause.is_valid(&missing_path),
                    "admission path cannot disappear"
                );
                let mut pointer = good.clone();
                pointer["diagnostic"]["detail"]["path"] = json!("/0/0");
                assert!(
                    !cause.is_valid(&pointer),
                    "lossy pointer is not the native typed path"
                );
            }
            for field in ["outcome", "diagnostic"] {
                let mut missing = good.clone();
                missing.as_object_mut().expect("native stop").remove(field);
                assert!(!cause.is_valid(&missing), "native stop requires {field}");
            }
            for class in ["refused", "complete", "unknown", "non-boolean"] {
                let mut bad = good.clone();
                bad["outcome"] = json!(class);
                assert!(
                    !cause.is_valid(&bad),
                    "native outcome class {class} is not a catalog stop"
                );
            }
            for field in ["code", "cause"] {
                let mut missing = good.clone();
                missing["diagnostic"]
                    .as_object_mut()
                    .expect("diagnostic")
                    .remove(field);
                assert!(
                    !cause.is_valid(&missing),
                    "original catalog {field} remains required"
                );
                let mut malformed = good.clone();
                malformed["diagnostic"][field] = json!(0);
                assert!(!cause.is_valid(&malformed), "catalog {field} is typed");
            }
            for detail in [json!("Senders[2]"), json!([]), json!({}), Value::Null] {
                let mut bad = good.clone();
                bad["diagnostic"]["detail"] = detail;
                assert!(
                    !cause.is_valid(&bad),
                    "native data is structured, never display text"
                );
            }
        }
        let mut located = good.clone();
        located["where"] = json!({"locus":{"node":{"ordinal":0,"package":"example","path":["Example","read"]},"occurrence":{"role":"expression","ordinal":0}}});
        assert!(cause.is_valid(&located), "a known native locus is retained");
        located["where"] = json!({"locus":"read"});
        assert!(
            !cause.is_valid(&located),
            "native locus retains its existing typed envelope"
        );
    }
}

#[trace("TC-431", "FR-331-AC-83")]
#[test]
fn tc_431_diagnostic_contract_is_published_as_authored_bytes() {
    assert_eq!(
        filament_specification::published_file("proposals/backend-provider-v1/schema.json"),
        Some(SCHEMA.as_bytes())
    );
    assert_eq!(
        filament_specification::published_file("proposals/backend-provider-v1/vectors.json"),
        Some(VECTORS.as_bytes())
    );
}
