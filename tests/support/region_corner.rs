// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! FR-725 General transport qualification. These schema checks do not prove
//! native key authentication, lawful cells, original race laws, numerical
//! values, activation history, progress, fairness or limiting sharpness.

use filament_verification_contracts::jcs_canonicalize;
use ix_trace_rs::trace;
use serde_json::{Value, json};

use super::{certificate_member_names, certificate_member_names_for, definition, encode, parsed};

fn schedule() -> Value {
    json!([
        {"package":"general", "path":["Cell", "step"], "ordinal":0},
        {"type":"reference", "universe":"u", "id":"c"}, []
    ])
}

fn ready_key() -> Value {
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
                [],
                null,
                "running",
                []
            ]
        ],
        ["delay-long-run", "region-ready", true],
        null,
        null
    ])
}

fn key_text(key: &Value) -> String {
    encode(&jcs_canonicalize(key).expect("fixture key canonicalizes"))
}

fn fairness_record() -> Value {
    json!({"fairness_kind":"strong", "granularity":"whole", "target":{
        "kind":"operation", "declaration":{"package":"general", "path":["Cell"], "ordinal":0},
        "name":"step"
    }})
}

fn certificate() -> Value {
    let key = ready_key();
    let state = key_text(&key);
    json!({
        "identity":{"node_id":{"package":"general", "path":["claim"], "ordinal":0},
            "model":null, "ordinal":0},
        "objective":{
            "profile":"filament.probability-objective/timed-product/v1",
            "optimization":"maximum", "fairness":[], "predicate_states":[state],
            "timed":{"route":"region", "unit":["unit","ms"], "scale":"1",
                "form":"delay-weighted-long-run", "semantics":"directional-limits/v1",
                "reading":"limsup", "projection":"region-corner-envelope/v1"}
        },
        "kind":"long-run", "values":[{"state":state, "value":{"numerator":"1","denominator":"1"}}],
        "ranking":[], "policy":[],
        "components":[{"value":{"numerator":"1","denominator":"1"},
            "gain":{"numerator":"1","denominator":"1"},
            "bias":[{"state":state,"value":{"numerator":"0","denominator":"1"}}],
            "policy":[{"state":state,"choice":["post-state",key]}]}],
        "realization":{"kind":"corner-limit/v1"}
    })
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

#[trace("FR-725-AC-13")]
#[test]
fn general_projection_is_a_disjoint_closed_family_with_original_optimization() {
    let validator = definition("ProbabilityCertificate");
    for (optimization, reading) in [
        ("minimum", "liminf"),
        ("maximum", "limsup"),
        ("workload-minimum", "liminf"),
        ("workload-maximum", "limsup"),
        ("workload", "liminf"),
        ("workload", "limsup"),
    ] {
        let mut value = certificate();
        value["objective"]["optimization"] = json!(optimization);
        value["objective"]["timed"]["reading"] = json!(reading);
        value["objective"]["fairness"] = json!([fairness_record()]);
        accepts(&validator, &value, optimization);
        refuses(
            &definition("LegacyProbabilityCertificate"),
            &value,
            "no legacy fallback",
        );
        refuses(
            &definition("DelayLongRunCertificate"),
            &value,
            "no reset fallback",
        );
        let canonical = jcs_canonicalize(&value).expect("certificate canonicalizes");
        let read = parsed(std::str::from_utf8(&canonical).expect("JSON UTF-8"));
        accepts(&validator, &read, "canonical transport");
        assert_eq!(
            jcs_canonicalize(&read).expect("readback canonicalizes"),
            canonical
        );
        if optimization != "workload" {
            value["objective"]["timed"]["reading"] = json!(if reading == "liminf" {
                "limsup"
            } else {
                "liminf"
            });
            refuses(
                &validator,
                &value,
                "direction must match original optimization",
            );
        }
    }
}

#[trace("FR-725-AC-13")]
#[test]
fn general_discriminator_recipe_and_members_cannot_borrow_reset_or_legacy_shapes() {
    let validator = definition("ProbabilityCertificate");
    let original = certificate();
    for pointer in [
        "",
        "/objective",
        "/objective/timed",
        "/components/0",
        "/realization",
    ] {
        let members = original
            .pointer(pointer)
            .expect("fixture object")
            .as_object()
            .expect("object");
        for member in members.keys() {
            let mut changed = original.clone();
            changed
                .pointer_mut(pointer)
                .expect("object")
                .as_object_mut()
                .expect("object")
                .remove(member);
            refuses(
                &validator,
                &changed,
                &format!("required {pointer}/{member}"),
            );
        }
        for member in ["epsilon", "counter", "clock_mask", "controller", "unknown"] {
            let mut changed = original.clone();
            changed
                .pointer_mut(pointer)
                .expect("object")
                .as_object_mut()
                .expect("object")
                .insert(member.into(), json!(0));
            refuses(&validator, &changed, &format!("closed {pointer}/{member}"));
        }
    }
    for (pointer, wrong) in [
        ("/kind", json!("exact")),
        ("/objective/optimization", json!("other")),
        ("/objective/timed/form", json!("reach")),
        ("/objective/timed/route", json!("digital")),
        (
            "/objective/timed/projection",
            json!("region-corner-envelope/v2"),
        ),
        ("/objective/timed/scale", json!("01")),
        ("/objective/timed/unit", json!("ms")),
        ("/objective/timed/semantics", json!("ordinary-limit/v1")),
        ("/realization", json!({"kind":"fixed/v1"})),
        (
            "/realization",
            json!({"kind":"reset-epsilon/v1","anchors":[]}),
        ),
    ] {
        let mut changed = original.clone();
        *changed.pointer_mut(pointer).expect("fixture path") = wrong;
        refuses(&validator, &changed, pointer);
    }
    for projection in ["reset-position/v1", "observed-reset-position/v1"] {
        let mut changed = original.clone();
        changed["objective"]["timed"]["projection"] = json!(projection);
        refuses(
            &validator,
            &changed,
            "corner recipe forbidden under either reset tag",
        );
    }
}

#[trace("FR-725-AC-13")]
#[test]
fn probability_fairness_reuses_closed_structural_shared_value() {
    let validator = definition("ProbabilityFairnessRecord");
    let original = fairness_record();
    accepts(&validator, &original, "shared probability fairness");
    refuses(
        &definition("Fairness"),
        &original,
        "probability record is not temporal fairness",
    );
    refuses(
        &validator,
        &json!({"kind":"strong","operation":"step","granularity":"whole"}),
        "temporal record",
    );
    for (pointer, wrong) in [
        ("/fairness_kind", json!("justice")),
        ("/granularity", json!("some")),
        ("/target/kind", json!("protocol")),
        ("/target/declaration", json!("Cell")),
        ("/target/name", json!("not an Identifier")),
    ] {
        let mut changed = original.clone();
        *changed.pointer_mut(pointer).expect("fixture path") = wrong;
        refuses(&validator, &changed, pointer);
    }
    for pointer in ["", "/target"] {
        let object = original
            .pointer(pointer)
            .expect("fixture object")
            .as_object()
            .expect("object");
        for member in object.keys() {
            let mut changed = original.clone();
            changed
                .pointer_mut(pointer)
                .expect("object")
                .as_object_mut()
                .expect("object")
                .remove(member);
            refuses(&validator, &changed, "all shared fields required");
        }
        let mut changed = original.clone();
        changed
            .pointer_mut(pointer)
            .expect("object")
            .as_object_mut()
            .expect("object")
            .insert("unknown".into(), json!(true));
        refuses(&validator, &changed, "shared value closed");
    }
}

#[trace("FR-725-AC-14")]
#[test]
fn seven_general_stage_containers_are_closed_and_keep_reference_transport_distinct() {
    let validator = definition("RegionCornerPostState");
    let ready = ready_key();
    let ready_text = key_text(&ready);
    let given = json!([[schedule(), "1"]]);
    let mut fire = ready.clone();
    fire[5] = json!([
        "delay-long-run",
        "region-fire",
        true,
        ready_text,
        given,
        [schedule()]
    ]);
    let fire_text = key_text(&fire);
    for control in [
        json!(["delay-long-run", "region-ready", true]),
        json!(["delay-long-run", "region-free", true, ready_text]),
        json!(["delay-long-run", "region-given", true, ready_text, given]),
        fire[5].clone(),
        json!(["delay-long-run", "region-wait", true, fire_text]),
        json!([
            "delay-long-run",
            "region-tied",
            true,
            fire_text,
            [schedule()]
        ]),
        json!([
            "delay-long-run",
            "region-operation",
            true,
            ready_text,
            schedule()
        ]),
    ] {
        let mut key = ready.clone();
        key[5] = control.clone();
        let action = json!(["post-state", key]);
        accepts(&validator, &action, "raw complete General target");
        let mut short = control.clone();
        short.as_array_mut().expect("control").pop();
        let mut long = control;
        long.as_array_mut().expect("control").push(Value::Null);
        for wrong in [short, long, json!(["delay-long-run", "region-other", true])] {
            let mut changed = key.clone();
            changed[5] = wrong;
            refuses(
                &validator,
                &json!(["post-state", changed]),
                "closed control arity/tag",
            );
        }
    }
    refuses(
        &validator,
        &json!(["post-state", ready_text]),
        "PostState requires RAW array",
    );
    let mut extra = ready.clone();
    extra.as_array_mut().expect("key").push(Value::Null);
    refuses(&validator, &json!(["post-state", extra]), "no new key slot");
    let control_validator = definition("RegionCornerControl");
    for wrong in [
        json!(["delay-long-run", "region-free", true, ready]),
        json!([
            "delay-long-run",
            "region-given",
            true,
            ready_text,
            [[schedule(), "01"]]
        ]),
        json!(["delay-long-run", "region-fire", true, ready_text, given, []]),
        json!([
            "delay-long-run",
            "region-tied",
            true,
            fire_text,
            [schedule(), schedule()]
        ]),
        json!([
            "delay-long-run",
            "region-operation",
            true,
            ready_text,
            ["identity", schedule()]
        ]),
    ] {
        refuses(
            &control_validator,
            &wrong,
            "closed control payload transport",
        );
    }
}

#[trace("FR-725-AC-14")]
#[test]
fn general_policy_transport_reuses_existing_actions_and_original_activation_slots() {
    let validator = definition("RegionCornerAction");
    for action in [
        json!(["identity", schedule()]),
        json!(["delay"]),
        json!(["enter-idle-delay"]),
        json!(["enter-idle-tail"]),
        json!(["idle-delay"]),
        json!(["idle-observe"]),
        json!(["terminal-stutter"]),
    ] {
        accepts(&validator, &action, "existing action body");
    }
    for action in [
        json!(["anonymous"]),
        json!(["unit-delay"]),
        json!(["delay", 0]),
    ] {
        refuses(&validator, &action, "no invented action");
    }
    for activation in ["waiting", "active"] {
        let mut key = ready_key();
        key[2] = json!({"type":"reference","universe":"u","id":"c"});
        key[3] = json!(activation);
        key[5][2] = json!(activation == "active");
        let action = json!(["post-state", key]);
        accepts(&validator, &action, "original on-each transport slots");
        refuses(
            &definition("DelayLongRunPostState"),
            &action,
            "reset remains origin-only",
        );
    }
}

fn exact_part() -> Value {
    json!({"identity":certificate()["identity"], "objective":{"optimization":"workload"},
        "kind":"exact", "values":[]})
}

#[trace("FR-725-AC-15")]
#[test]
fn general_conditioning_keeps_existing_role_members_and_no_outer_recipe() {
    let validator = definition("ProbabilityCertificate");
    for conditional in [
        json!({"mode":"ratio","numerator":certificate(),"denominator":exact_part()}),
        json!({"mode":"optimum","post":certificate(),"reset":exact_part()}),
        json!({"mode":"vacuous"}),
    ] {
        let mut value = certificate();
        value["kind"] = json!("conditional");
        value["values"] = json!([]);
        for member in ["ranking", "policy", "components", "realization"] {
            value.as_object_mut().expect("certificate").remove(member);
        }
        value["conditional"] = conditional.clone();
        accepts(&validator, &value, "existing conditioned transport roles");
        for member in conditional.as_object().expect("conditional").keys() {
            let mut changed = value.clone();
            changed["conditional"]
                .as_object_mut()
                .expect("conditional")
                .remove(member);
            refuses(&validator, &changed, "every role member required");
        }
        let mut changed = value.clone();
        changed["realization"] = json!({"kind":"corner-limit/v1"});
        refuses(&validator, &changed, "outer conditional has no realization");
        changed = value;
        changed["conditional"]["controller"] = json!([]);
        refuses(
            &validator,
            &changed,
            "existing conditioning grammar is closed",
        );
    }
}

#[trace("FR-331-AC-46")]
#[test]
fn general_certificate_owned_member_delta_is_empty_and_shared_fairness_is_excluded() {
    let previous = certificate_member_names_for(&[
        "LegacyProbabilityCertificate",
        "DelayLongRunCertificate",
        "ZoneCertificate",
    ]);
    let complete = certificate_member_names();
    let delta = complete.difference(&previous).collect::<Vec<_>>();
    assert!(
        delta.is_empty(),
        "General certificate-owned member delta: {delta:?}"
    );
    assert_eq!(complete, previous, "no removed owned property either");
    for shared_member in ["fairness_kind", "granularity", "declaration", "name"] {
        assert!(
            !complete.contains(shared_member),
            "shared-value property {shared_member} is not owned"
        );
    }
}
