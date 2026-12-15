// SPDX-License-Identifier: AGPL-3.0-or-later
//! BP-80 schema and fixture controls. Reader execution belongs to the consumer.

use super::{SCHEMA, VECTORS, apply, composed, definition, parsed, positive, validator};
use ix_trace_rs::trace;
use serde_json::json;

#[trace("TC-431", "FR-331-AC-75")]
#[test]
fn tc_431_state_search_options_require_the_protocol_route() {
    let item = definition("RequestItem");
    let schema = parsed(SCHEMA);
    let kinds = schema["$defs"]["Kind"]["enum"].as_array().unwrap();
    for name in [
        "temporal-request",
        "operation-contract-invariant-request",
        "global-conformance-search-request",
        "global-conformance-deadlock-request",
    ] {
        let base = positive(name)["document"]["request"]["items"][0].clone();
        assert!(base["fingerprint"].is_object());
        assert!(base["spill_memory_ceiling_bytes"].is_u64());
        for (fingerprint, spill) in [(false, false), (true, false), (false, true), (true, true)] {
            let mut request = base.clone();
            if !fingerprint {
                request.as_object_mut().unwrap().remove("fingerprint");
            }
            if !spill {
                request
                    .as_object_mut()
                    .unwrap()
                    .remove("spill_memory_ceiling_bytes");
            }
            assert!(item.is_valid(&request), "{name}: {request}");
            if base["kind"] != "global-conformance" {
                continue;
            }
            for kind in kinds {
                let mut changed = request.clone();
                changed["kind"] = kind.clone();
                assert_eq!(
                    item.is_valid(&changed),
                    kind == "global-conformance",
                    "{changed}"
                );
            }
            let mut all = request.clone();
            all["temporal"]["subject"]["protocol"] = json!({"protocol":"Review"});
            assert!(
                item.is_valid(&all),
                "no synthetic instance key or capacities"
            );
            let mut recording = request.clone();
            recording["options"] = json!({"recording":"review-history"});
            assert!(!item.is_valid(&recording));
            request["temporal"]["subject"]
                .as_object_mut()
                .unwrap()
                .remove("protocol");
            assert!(!item.is_valid(&request), "{name}: {request}");
            request.as_object_mut().unwrap().remove("temporal");
            assert_eq!(item.is_valid(&request), !fingerprint && !spill, "{request}");
        }
    }
}

#[trace("TC-431", "FR-331-AC-75")]
#[test]
fn tc_431_state_search_compensation_only_is_closed_and_refuses_each_option() {
    let item = definition("RequestItem");
    let base = positive("global-conformance-compensation-request");
    let request = &base["document"]["request"]["items"][0];
    assert_eq!(
        request["temporal"],
        json!({"limits":{"max_compensation_definitions":1}})
    );
    assert!(item.is_valid(request));
    let options = positive("global-conformance-search-request");
    for name in ["fingerprint", "spill_memory_ceiling_bytes"] {
        let mut changed = request.clone();
        changed[name] = options["document"]["request"]["items"][0][name].clone();
        assert!(!item.is_valid(&changed), "{changed}");
    }
    for name in [
        "max_compensation_definitions",
        "max_compensation_registrations",
        "max_compensation_order_nodes",
        "max_compensation_order_edges",
        "max_compensation_attempts",
        "max_compensation_identity_bytes",
    ] {
        let mut changed = request.clone();
        changed["temporal"]["limits"] = json!({(name): 1});
        assert!(item.is_valid(&changed), "{changed}");
        changed["temporal"]["limits"][name] = json!(0);
        assert!(!item.is_valid(&changed), "{changed}");
    }
    for temporal in [
        json!({}),
        json!({"limits":{}}),
        json!({"limits":{"max_states":1}}),
        json!({"limits":{"max_compensation_definitions":1,"extra":1}}),
        json!({"limits":{"max_compensation_definitions":1},"fairness":[]}),
    ] {
        let mut changed = request.clone();
        changed["temporal"] = temporal;
        assert!(!item.is_valid(&changed), "{changed}");
    }
}

#[trace("TC-431", "FR-331-AC-76", "FR-331-AC-77")]
#[test]
fn tc_431_state_search_result_kinds_and_accounting_match_the_vectors() {
    let result = definition("Result");
    let schema = parsed(SCHEMA);
    let kinds = schema["$defs"]["Kind"]["enum"].as_array().unwrap();
    let echo = definition("FingerprintAccounting");
    for (name, request, cause, key_inputs) in [
        (
            "global-conformance-fingerprint-clean",
            "global-conformance-search-request",
            "fingerprint-collision-bound",
            "14",
        ),
        (
            "global-conformance-spill-reached",
            "global-conformance-deadlock-request",
            "limit-reached",
            "0",
        ),
        (
            "global-conformance-spill-failed",
            "global-conformance-search-request",
            "spill-storage-failed",
            "1",
        ),
    ] {
        let vector = positive(name);
        let request = positive(request);
        let origin = &request["document"]["request"]["items"][0];
        let accounting = &vector["document"]["accounting"][0];
        let mut entry = vector["document"]["results"][0].clone();
        assert_eq!(entry["kind"], origin["kind"]);
        assert_eq!(entry["request_index"], origin["request_index"]);
        assert_eq!(accounting["request_index"], origin["request_index"]);
        assert_eq!(
            accounting["spill_memory_ceiling_bytes"],
            origin["spill_memory_ceiling_bytes"]
        );
        assert_eq!(entry["cause"]["type"], cause);
        // The authored stop precedes the first key. The failed store writes
        // the first initial key. Neither count comes from a provider run here.
        let expected = json!({
            "bits": origin["fingerprint"]["bits"],
            "seed": origin["fingerprint"]["seed"],
            "key_inputs": key_inputs,
        });
        assert_eq!(accounting["fingerprint"], expected, "{name}");
        for (field, stale) in [
            ("seed", json!("f".repeat(64))),
            ("key_inputs", json!("15")),
            (
                "bits",
                if expected["bits"] == 64 {
                    json!(128)
                } else {
                    json!(64)
                },
            ),
        ] {
            let mut changed = accounting["fingerprint"].clone();
            changed[field] = stale;
            assert!(echo.is_valid(&changed), "{name}: {field}");
            assert_ne!(changed, expected, "{name}: stale {field}");
        }
        if cause == "fingerprint-collision-bound" {
            for field in ["bits", "seed"] {
                assert_eq!(entry["cause"][field], origin["fingerprint"][field]);
            }
            for field in ["bits", "seed", "key_inputs"] {
                assert_eq!(entry["cause"][field], accounting["fingerprint"][field]);
            }
        } else if cause == "limit-reached" {
            assert_eq!(entry["cause"]["limit"], "spill_memory_bytes");
            assert_eq!(
                entry["cause"]["value"],
                origin["spill_memory_ceiling_bytes"]
            );
            assert_eq!(
                entry["cause"]["setting"],
                "model_check.spill_memory_ceiling_bytes"
            );
        }
        for kind in kinds {
            entry["kind"] = kind.clone();
            let eligible = matches!(
                kind.as_str().unwrap(),
                "temporal-satisfaction" | "operation-contract" | "global-conformance"
            );
            assert_eq!(result.is_valid(&entry), eligible, "{name}: {kind}");
        }
    }
}

#[trace("TC-431", "FR-331-AC-75", "FR-331-AC-76", "FR-331-AC-77")]
#[test]
fn tc_431_state_search_reader_cases_keep_assessment_context_off_wire() {
    let schema = validator();
    let vectors = parsed(VECTORS);
    let cases = vectors["reader_refusals"].as_array().unwrap();
    for (first, assessment) in [(5, "recording"), (10, "compensation-only")] {
        for (offset, (label, pointer)) in [
            ("fingerprint", "/request/items/0/fingerprint"),
            (
                "spill-ceiling",
                "/request/items/0/spill_memory_ceiling_bytes",
            ),
            ("fingerprint-result", "/results/0/cause"),
            ("spill-stop", "/results/0/cause"),
            ("spill-failure", "/results/0/cause"),
        ]
        .into_iter()
        .enumerate()
        {
            let id = format!("FR331-R{}-{label}-on-{assessment}", first + offset);
            let case = cases.iter().find(|case| case["id"] == id).expect(&id);
            assert_eq!(
                case["context"],
                json!({"request_index":0,"kind":"global-conformance","assessment":assessment})
            );
            let mut document = composed(&positive(case["base"].as_str().unwrap()));
            for patch in case["mutation"].as_array().unwrap() {
                apply(&mut document, patch).unwrap();
            }
            assert!(schema.is_valid(&document), "{id}");
            assert!(document.pointer(pointer).is_some(), "{id}");
            let code = if offset < 2 {
                "invalid_runtime_input"
            } else {
                "invalid_result"
            };
            assert_eq!(
                case["expected"],
                json!({"stage":"reader","code":code,"cause":"invalid-value","pointer":pointer})
            );
        }
    }
}
