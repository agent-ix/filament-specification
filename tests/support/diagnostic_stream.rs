// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::{SCHEMA, VECTORS, apply, composed, definition, parsed, positive};
use ix_trace_rs::trace;
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// The explicit grant admits zero and the full native u64 range, while all
/// eight semantic value limits stay required.
#[trace("TC-431", "FR-331-AC-81")]
#[test]
fn tc_431_diagnostic_grant_preserves_native_bounds_and_scalar_vocabulary() {
    let grant = definition("LoadBufferingDiagnosticGrant");
    let document = composed(&positive("diagnostic-grant-request"));
    let good = &document["request"]["diagnostics"]["load_buffering"];
    assert!(grant.is_valid(good), "explicit zero and u64::MAX bounds");
    let limits = &good["scalar_limits"];
    let names: BTreeSet<&str> = limits
        .as_object()
        .expect("scalar limits")
        .keys()
        .map(String::as_str)
        .collect();
    let expected: BTreeSet<&str> = [
        "integer_bits",
        "decimal_digits",
        "scale_expansion",
        "text_input_bytes",
        "text_scalars",
        "normalized_scalars",
        "unit_edges",
        "value_occurrences",
    ]
    .into_iter()
    .collect();
    assert_eq!(
        names, expected,
        "grant uses the eight semantic value limits"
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
#[trace("TC-431", "FR-331-AC-82")]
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
        let mut zero_usage = good.clone();
        zero_usage["usage"] = json!({"retained_bytes":"0"});
        assert!(stream.is_valid(&zero_usage), "canonical zero usage is valid");
        for field in ["owner", "status", "warnings", "usage"] {
            let mut bad = good.clone();
            bad.as_object_mut().expect("stream").remove(field);
            assert!(!stream.is_valid(&bad), "missing {field} is not completion");
        }
        for (field, value) in [
            ("status", json!("unknown")),
            ("owner", json!("fairness.strong-would-exclude")),
            ("usage", json!({"retained_bytes":0})),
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

/// Native cause payloads preserve the portable value-stop record and its
/// owning setting without evaluator counters or charge points.
#[trace("TC-431", "FR-331-AC-80", "FR-461-AC-8")]
#[test]
fn tc_431_diagnostic_causes_preserve_value_stops_and_cancellation() {
    let cause = definition("LoadBufferingDiagnosticCause");
    let schema = parsed(SCHEMA);
    assert!(schema["$defs"].get("DiagnosticChargePoint").is_none());
    assert!(schema["$defs"].get("DiagnosticAccountingStop").is_none());
    let stop = json!({
        "type": "limit-stop",
        "cause": "value-limit",
        "setting": "value.integer_bits",
        "bound": "8",
        "needed": {"kind": "exact", "size": "9"},
        "unit": "bits",
        "where": {"locus": {"node": {"ordinal": 0, "package": "example", "path": ["Example", "read"]}, "occurrence": {"role": "expression", "ordinal": 0}}},
        "call_stack": []
    });
    assert!(
        cause.is_valid(&stop),
        "complete portable value stop admitted"
    );
    let mut missing_operation_locus = stop.clone();
    missing_operation_locus["where"] = json!({"position": 2});
    assert!(
        !cause.is_valid(&missing_operation_locus),
        "operation-origin value stop requires its source locus"
    );
    for field in [
        "cause",
        "setting",
        "bound",
        "needed",
        "unit",
        "where",
        "call_stack",
    ] {
        let mut missing = stop.clone();
        missing.as_object_mut().expect("stop").remove(field);
        assert!(!cause.is_valid(&missing), "missing {field} refused");
    }
    for field in [
        "consumed",
        "next_charge",
        "charge_point",
        "work_units",
        "result_units",
        "projection_bytes",
    ] {
        let mut bad = stop.clone();
        bad[field] = json!("1");
        assert!(!cause.is_valid(&bad), "legacy {field} refused");
    }
    for needed in [
        json!({"kind":"exact","size":"9"}),
        json!({"kind":"at-least","size":"10"}),
        json!({"kind":"unrepresentable"}),
    ] {
        let mut admitted = stop.clone();
        admitted["needed"] = needed;
        assert!(cause.is_valid(&admitted), "tagged size is admitted");
    }
    for needed in [
        json!("at-least"),
        json!({"kind":"at-least"}),
        json!({"kind":"exact","size":9}),
        json!({"kind":"exact","size":"09"}),
        json!({"kind":"unknown","size":"9"}),
    ] {
        let mut refused = stop.clone();
        refused["needed"] = needed;
        assert!(
            !cause.is_valid(&refused),
            "malformed tagged size is refused"
        );
    }
    for (limit, setting) in [
        ("max_candidates", "expansion.max_candidates"),
        ("retained_bytes", "analysis.retained_bytes"),
    ] {
        let good = json!({"type":"limit-reached","limit":limit,"value":"0","setting":setting,"attempted":"18446744073709551616"});
        assert!(
            cause.is_valid(&good),
            "{limit}: zero cap and exact attempted charge"
        );
        for field in ["limit", "value", "setting", "attempted"] {
            let mut missing = good.clone();
            missing.as_object_mut().expect("cause").remove(field);
            assert!(!cause.is_valid(&missing), "{limit}: {field} required");
        }
        let mut bad = good.clone();
        bad["setting"] = json!("accounting.work_units");
        assert!(
            !cause.is_valid(&bad),
            "{limit}: setting belongs to native owner"
        );
    }
    for source in ["requested", "deadline"] {
        let good = json!({
            "type": "cancelled", "source": source,
            "where": {"locus": {"node": {"ordinal": 0, "package": "example", "path": ["Example", "read"]}, "occurrence": {"role": "expression", "ordinal": 0}}},
            "call_stack": [], "position": 3
        });
        assert!(
            cause.is_valid(&good),
            "native cancellation retains portable context"
        );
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

    let physical = json!({
        "type":"physical-stop",
        "physical":{"class":"storage","setting":"storage.bytes","bound":"8","requested":"9","unit":"bytes"},
        "where":{"locus":{"node":{"ordinal":0,"package":"example","path":["Example","read"]},"occurrence":{"role":"expression","ordinal":0}}},
        "call_stack":[]
    });
    assert!(
        cause.is_valid(&physical),
        "physical denial carries one outer locus and stack"
    );
    let mut contradictory_inner_locus = physical.clone();
    let mut valid_inner_locus = physical["where"].clone();
    valid_inner_locus["locus"]["node"]["path"][0] = json!("Another");
    contradictory_inner_locus["physical"]["where"] = valid_inner_locus;
    assert!(
        !cause.is_valid(&contradictory_inner_locus),
        "nested physical locus is forbidden"
    );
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
