// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! FR-725 transport qualification against the published provider schema.
//! These fixtures do not establish source-model premises, complete native key
//! algebra, gain/value equality, anchor feasibility or numerical correctness.

use filament_verification_contracts::jcs_canonicalize;
use ix_trace_rs::trace;
use serde_json::{Value, json};

use super::{definition, encode, parsed};

fn root_key() -> Value {
    json!([
        "filament.probability-product-key/v1",
        null,
        null,
        null,
        [
            "filament.simulation.state-key/v1",
            [
                "boundary-region",
                [],
                ["unit", "ms"],
                "1",
                [[["Cell", "x", ["u", "c"]], "0", "4", "0"]],
                null,
                "running",
                ["0"],
                "1"
            ]
        ],
        ["delay-long-run", "reset", true],
        null,
        null
    ])
}

fn key_text(key: &Value) -> String {
    encode(&jcs_canonicalize(key).expect("fixture key canonicalizes"))
}

fn endpoint_key() -> Value {
    let root = root_key();
    let mut endpoint = root.clone();
    endpoint[4][1][4][0][1] = json!("1");
    endpoint[4][1][4][0][3] = json!("1");
    endpoint[4][1][7] = json!(["1"]);
    endpoint[5] = json!([
        "delay-long-run", "endpoint", true, key_text(&root),
        ["identity", [{"package":"cycle", "path":["Cell", "up"], "ordinal":0},
            {"type":"reference", "universe":"u", "id":"c"}, []]],
        {"lower":"1", "lower_closed":false, "upper":"3", "upper_closed":true},
        "lower"
    ]);
    endpoint
}

fn fixed_certificate() -> Value {
    let root = root_key();
    let state = key_text(&root);
    json!({
        "identity": {"node_id":{"package":"cycle", "path":["ratio"], "ordinal":0},
            "model":null, "ordinal":0},
        "objective": {
            "profile":"filament.probability-objective/timed-product/v1",
            "optimization":"maximum", "fairness":[], "predicate_states":[state],
            "timed":{"route":"region", "unit":["unit","ms"], "scale":"1",
                "form":"delay-weighted-long-run", "semantics":"directional-limits/v1",
                "reading":"limsup", "projection":"reset-position/v1"}
        },
        "kind":"long-run", "values":[{"state":state,"value":{"numerator":"3","denominator":"4"}}],
        "ranking":[], "policy":[],
        "components":[{"value":{"numerator":"3","denominator":"4"},
            "gain":{"numerator":"3","denominator":"4"},
            "bias":[{"state":state,"value":{"numerator":"0","denominator":"1"}}],
            "policy":[{"state":state,"choice":["post-state",root]}]}],
        "realization":{"kind":"fixed/v1"}
    })
}

fn strict_certificate() -> Value {
    let mut certificate = fixed_certificate();
    let state = key_text(&root_key());
    let choice = json!(["post-state", endpoint_key()]);
    certificate["objective"]["optimization"] = json!("minimum");
    certificate["objective"]["timed"]["reading"] = json!("liminf");
    certificate["policy"] = json!([{"state":state,"choice":choice}]);
    certificate["ranking"] = json!([{"state":state,"rank":1}]);
    certificate["components"][0]["policy"][0]["choice"] = choice.clone();
    certificate["realization"] = json!({"kind":"reset-epsilon/v1", "anchors":[
        {"scope":["quotient"],"state":state,"choice":choice,
            "anchor":{"numerator":"3","denominator":"2"}},
        {"scope":["component",state],"state":state,"choice":choice,
            "anchor":{"numerator":"3","denominator":"2"}}
    ]});
    certificate
}

fn accepts(validator: &jsonschema::Validator, value: &Value, context: &str) {
    let errors = validator
        .iter_errors(value)
        .map(|error| error.to_string())
        .collect::<Vec<_>>();
    assert!(errors.is_empty(), "{context}: {errors:?}");
}

fn refuses(validator: &jsonschema::Validator, value: &Value, context: &str) {
    assert!(
        !validator.is_valid(value),
        "unexpected admission: {context}"
    );
}

#[trace("FR-725-AC-11")]
#[test]
fn both_projection_values_preserve_fixed_and_strict_transport() {
    let validator = definition("ProbabilityCertificate");
    let legacy = definition("LegacyProbabilityCertificate");
    for projection in ["reset-position/v1", "observed-reset-position/v1"] {
        for (name, mut certificate) in [
            ("fixed maximum", fixed_certificate()),
            ("strict minimum", strict_certificate()),
        ] {
            certificate["objective"]["timed"]["projection"] = json!(projection);
            let context = format!("{projection}: {name}");
            accepts(&validator, &certificate, &context);
            refuses(&legacy, &certificate, &context);

            let bytes = jcs_canonicalize(&certificate).expect("certificate canonicalizes");
            let read = parsed(std::str::from_utf8(&bytes).expect("JSON UTF-8"));
            accepts(&validator, &read, &context);
            assert_eq!(read, certificate, "{context}: canonical transport");
        }
    }
}

#[trace("FR-725-AC-11")]
#[test]
fn projection_metadata_rejects_unknown_values_masks_and_legacy_fallback() {
    let validator = definition("ProbabilityCertificate");
    let legacy = definition("LegacyProbabilityCertificate");
    for projection in ["reset-position/v1", "observed-reset-position/v1"] {
        for mut original in [fixed_certificate(), strict_certificate()] {
            original["objective"]["timed"]["projection"] = json!(projection);
            accepts(&validator, &original, projection);
            for wrong in [json!("observed-reset-position/v2"), Value::Null, json!([])] {
                let mut changed = original.clone();
                changed["objective"]["timed"]["projection"] = wrong;
                refuses(&validator, &changed, "unknown projection value or type");
            }

            let mut missing = original.clone();
            missing["objective"]["timed"]
                .as_object_mut()
                .expect("timed metadata")
                .remove("projection");
            refuses(&validator, &missing, "projection is required");

            for pointer in ["", "/objective/timed", "/components/0"] {
                let mut changed = original.clone();
                changed
                    .pointer_mut(pointer)
                    .expect("fixture object")
                    .as_object_mut()
                    .expect("fixture object")
                    .insert("clock_mask".into(), json!(["x"]));
                refuses(
                    &validator,
                    &changed,
                    "no supplied clock mask or extra member",
                );
            }

            let mut fallback = original;
            fallback["kind"] = json!("exact");
            fallback["objective"]["timed"]["form"] = json!("reach");
            let timed = fallback["objective"]["timed"]
                .as_object_mut()
                .expect("timed metadata");
            timed.remove("semantics");
            timed.remove("reading");
            for member in ["components", "realization", "policy", "ranking"] {
                fallback
                    .as_object_mut()
                    .expect("certificate")
                    .remove(member);
            }
            let mut legacy_control = fallback.clone();
            legacy_control["objective"]["timed"]
                .as_object_mut()
                .expect("timed metadata")
                .remove("projection");
            accepts(
                &legacy,
                &legacy_control,
                "legacy control without projection",
            );
            accepts(&validator, &legacy_control, "ordinary reach family control");
            refuses(
                &legacy,
                &fallback,
                "projection alone excludes legacy admission",
            );
            refuses(
                &validator,
                &fallback,
                "projection cannot switch to the reach family",
            );
        }
    }
}

#[trace("FR-725-AC-5", "FR-725-AC-6")]
#[test]
fn fixed_and_transient_component_strict_recipes_use_the_published_family() {
    let validator = definition("ProbabilityCertificate");
    let legacy = definition("LegacyProbabilityCertificate");
    for (name, certificate) in [
        ("fixed maximum", fixed_certificate()),
        ("strict minimum", strict_certificate()),
    ] {
        accepts(&validator, &certificate, name);
        refuses(
            &legacy,
            &certificate,
            "the new discriminator is not a legacy form",
        );
    }
    let mut identity = fixed_certificate();
    identity["components"][0]["policy"][0]["choice"] = json!([
        "identity", [{"package":"cycle","path":["Cell","up"],"ordinal":0},
            {"type":"reference","universe":"u","id":"c"}, []]
    ]);
    accepts(&validator, &identity, "shared Identity schedule triple");
}

#[trace("FR-725-AC-5")]
#[test]
fn joint_discriminator_and_closed_metadata_cannot_fall_back_to_legacy() {
    let validator = definition("ProbabilityCertificate");
    let original = fixed_certificate();
    for pointer in [
        "/identity",
        "/objective",
        "/kind",
        "/values",
        "/ranking",
        "/policy",
        "/components",
        "/realization",
    ] {
        let mut changed = original.clone();
        changed
            .as_object_mut()
            .expect("root object")
            .remove(&pointer[1..]);
        refuses(&validator, &changed, pointer);
    }
    for (pointer, wrong) in [
        ("/kind", json!("exact")),
        (
            "/objective/profile",
            json!("filament.probability-objective/dtmc/v1"),
        ),
        ("/objective/optimization", json!("workload")),
        (
            "/objective/fairness",
            json!([{"kind":"weak","operation":"up"}]),
        ),
        ("/objective/timed/route", json!("digital")),
        ("/objective/timed/scale", json!("0")),
        ("/objective/timed/scale", json!("01")),
        ("/objective/timed/form", json!("deadline")),
        ("/objective/timed/semantics", json!("ordinary-limit/v1")),
        ("/objective/timed/reading", json!("liminf")),
        ("/objective/timed/projection", json!("raw-regions/v1")),
        ("/objective/timed/unit", json!("ms")),
        ("/values/0/value", json!("3/4")),
    ] {
        let mut changed = original.clone();
        *changed.pointer_mut(pointer).expect("fixture path") = wrong;
        refuses(&validator, &changed, pointer);
    }
    for pointer in ["/objective", "/objective/timed", "/components/0"] {
        let keys = original
            .pointer(pointer)
            .expect("object")
            .as_object()
            .expect("object")
            .keys();
        for key in keys {
            let mut changed = original.clone();
            changed
                .pointer_mut(pointer)
                .expect("object")
                .as_object_mut()
                .expect("object")
                .remove(key);
            refuses(&validator, &changed, &format!("missing {pointer}/{key}"));
        }
    }
    for pointer in [
        "",
        "/objective",
        "/objective/timed",
        "/components/0",
        "/values/0",
        "/components/0/policy/0",
    ] {
        let mut changed = original.clone();
        changed
            .pointer_mut(pointer)
            .expect("object")
            .as_object_mut()
            .expect("object")
            .insert("unknown".into(), json!(true));
        refuses(&validator, &changed, &format!("extra member at {pointer}"));
    }
    let mut minimum = original;
    minimum["objective"]["optimization"] = json!("minimum");
    refuses(&validator, &minimum, "minimum cannot use limsup");
}

#[trace("FR-725-AC-6")]
#[test]
fn recipe_objects_anchors_and_scopes_have_exact_member_sets() {
    let validator = definition("ProbabilityCertificate");
    let original = strict_certificate();
    for recipe in [
        json!({"kind":"fixed/v1","anchors":[]}),
        json!({"kind":"reset-epsilon/v1"}),
        json!({"kind":"reset-epsilon/v1","anchors":[]}),
        json!({"kind":"reset-epsilon/v2","anchors":original["realization"]["anchors"]}),
        json!({"kind":"fixed/v1","counter":0}),
        json!({"kind":"fixed/v1","epsilon":{"numerator":"1","denominator":"2"}}),
        json!({"kind":"fixed/v1","policy":[]}),
    ] {
        let mut changed = original.clone();
        changed["realization"] = recipe;
        refuses(&validator, &changed, "closed recipe grammar");
    }
    for member in ["scope", "state", "choice", "anchor"] {
        let mut changed = original.clone();
        changed["realization"]["anchors"][0]
            .as_object_mut()
            .expect("anchor")
            .remove(member);
        refuses(&validator, &changed, member);
    }
    for (member, wrong) in [
        ("scope", json!(["component"])),
        ("scope", json!(["quotient", "extra"])),
        ("scope", json!(["component", root_key()])),
        ("scope", json!(["other"])),
        ("state", root_key()),
        ("choice", json!(["post-state", key_text(&endpoint_key())])),
        ("choice", json!(["delay"])),
        ("anchor", json!("3/2")),
        ("anchor", json!({"numerator":"3","denominator":"0"})),
        ("anchor", json!({"numerator":"03","denominator":"2"})),
        (
            "anchor",
            json!({"numerator":"3","denominator":"2","unit":"ms"}),
        ),
    ] {
        let mut changed = original.clone();
        changed["realization"]["anchors"][0][member] = wrong;
        refuses(&validator, &changed, member);
    }
    let mut duplicate = original.clone();
    duplicate["realization"]["anchors"]
        .as_array_mut()
        .expect("anchors")
        .push(original["realization"]["anchors"][0].clone());
    refuses(&validator, &duplicate, "duplicate complete anchor");
    let mut extra = original.clone();
    extra["realization"]["anchors"][0]["counter"] = json!(0);
    refuses(&validator, &extra, "anchor counter override");
    extra = original;
    extra["components"][0]["realization"] = json!({"kind":"fixed/v1"});
    refuses(&validator, &extra, "nested component realization");
}

#[trace("FR-725-AC-6", "FR-725-AC-9")]
#[test]
fn raw_post_state_key_transport_is_origin_only_and_distinct_from_key_text() {
    let validator = definition("DelayLongRunPostState");
    let original = root_key();
    accepts(
        &validator,
        &json!(["post-state", original]),
        "raw on-origin target",
    );
    for wrong in [json!(key_text(&original)), json!([]), json!(["foreign"])] {
        refuses(
            &validator,
            &json!(["post-state", wrong]),
            "raw target required",
        );
    }
    for (index, value) in [
        (2, json!(["u", "c"])),
        (3, json!("active")),
        (3, json!("waiting")),
    ] {
        let mut changed = original.clone();
        changed[index] = value;
        refuses(
            &validator,
            &json!(["post-state", changed]),
            "on-each instance/activation is outside this family",
        );
    }
    let mut extra = original;
    extra.as_array_mut().expect("key").push(json!(0));
    refuses(
        &validator,
        &json!(["post-state", extra]),
        "no invented trailing key slot",
    );
}

#[trace("FR-725-AC-3", "FR-725-AC-5")]
#[test]
fn legacy_timed_forms_keep_their_existing_closed_family_boundary() {
    let validator = definition("ProbabilityCertificate");
    for form in [
        "reach",
        "deadline",
        "expected-elapsed",
        "time-window-measure",
    ] {
        let legacy = json!({
            "identity":fixed_certificate()["identity"], "kind":"exact", "values":[],
            "objective":{"profile":"filament.probability-objective/timed-product/v1",
                "targets":[], "optimization":"minimum", "fairness":[],
                "timed":{"route":"region","unit":["unit","ms"],"scale":"1","form":form}}
        });
        accepts(&validator, &legacy, form);
        let mut changed = legacy.clone();
        changed["realization"] = json!({"kind":"fixed/v1"});
        refuses(
            &validator,
            &changed,
            "old family cannot acquire realization",
        );
        for (member, value) in [
            ("components", json!([])),
            ("conditional", json!({"mode":"vacuous"})),
            ("kind", json!("long-run")),
            ("kind", json!("conditional")),
        ] {
            changed = legacy.clone();
            changed[member] = value;
            refuses(&validator, &changed, member);
        }
        for member in ["semantics", "reading", "projection"] {
            changed = legacy.clone();
            changed["objective"]["timed"][member] =
                fixed_certificate()["objective"]["timed"][member].clone();
            refuses(&validator, &changed, member);
        }
    }
}

#[trace("FR-725-AC-5", "FR-725-AC-6")]
#[test]
fn canonical_transport_preserves_object_rationals_and_raw_action_targets() {
    let validator = definition("ProbabilityCertificate");
    let certificate = strict_certificate();
    let bytes = jcs_canonicalize(&certificate).expect("certificate canonicalizes");
    let read = parsed(std::str::from_utf8(&bytes).expect("JSON UTF-8"));
    accepts(&validator, &read, "canonical transport readback");
    assert_eq!(
        jcs_canonicalize(&read).expect("readback canonicalizes"),
        bytes
    );
    let text = std::str::from_utf8(&bytes).expect("JSON UTF-8");
    assert!(text.contains(r#""gain":{"denominator":"4","numerator":"3"}"#));
    assert!(text.contains(r#""anchor":{"denominator":"2","numerator":"3"}"#));
    assert!(text.contains(r#""choice":["post-state",["filament.probability-product-key/v1""#));
}
