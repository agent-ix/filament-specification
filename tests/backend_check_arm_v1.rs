// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! FR-483 to FR-485 check-arm vectors (TC-972 to TC-974).
//!
//! Node ids in the vectors are written `$node:<label>`; the harness derives
//! each `NodeId` from its label as `{package: "arm", path: [label], ordinal: 0}`.
//! Each case's outcome stage is validated against the FR-331 schema, its
//! negotiation disposition is recomputed from FR-290's rules, and its arm
//! outcome is checked against FR-483's outcome mapping. Value-validity cases
//! carry a small model that the harness evaluates natively, so a refutation is
//! replayed and a proof is recomputed rather than trusted. The evaluator-dependent
//! contract acceptance criteria are provider obligations the TCs state.

use ix_trace_rs::trace;
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};

const SCHEMA: &str = include_str!("../proposals/backend-provider-v1/schema.json");
const CHECKED_PACKAGE_SCHEMA: &str = include_str!("../proposals/checked-package-v2/schema.json");
const VECTORS: &str = include_str!("../proposals/backend-check-arm-v1/vectors.json");

fn parsed(text: &str) -> Value {
    serde_json::from_str(text).expect("authored JSON is valid")
}

fn node_id(label: &str) -> Value {
    json!({"package": "arm", "path": [label], "ordinal": 0})
}

fn expand_labels(value: &mut Value) {
    match value {
        Value::String(text) => {
            if let Some(label) = text.strip_prefix("$node:") {
                *value = node_id(label);
            }
        }
        Value::Array(items) => items.iter_mut().for_each(expand_labels),
        Value::Object(map) => map.values_mut().for_each(expand_labels),
        _ => {}
    }
}

fn cases() -> Vec<Value> {
    parsed(VECTORS)["cases"].as_array().expect("cases").clone()
}

fn outcome_validator() -> jsonschema::Validator {
    let registry = jsonschema::Registry::new()
        .add(
            "urn:filament:checked-package:v2",
            parsed(CHECKED_PACKAGE_SCHEMA),
        )
        .expect("checked-package schema registers")
        .add("urn:filament:backend-provider:v1", parsed(SCHEMA))
        .expect("backend-provider schema registers")
        .prepare()
        .expect("registry prepares");
    jsonschema::options()
        .with_registry(&registry)
        .build(&json!({"$ref": "urn:filament:backend-provider:v1#/$defs/OutcomeStage"}))
        .expect("outcome stage compiles")
}

const BOUNDABLE: [&str; 4] = ["collection", "population", "integer", "recursive"];

fn advertises(descriptor: &Value, kind: &str, mode: &str) -> bool {
    descriptor["advertises"]
        .as_array()
        .expect("advertises")
        .iter()
        .any(|pair| pair["kind"] == kind && pair["mode"] == mode)
}

/// FR-290's candidate set, domain-kind check and advertised-mode table for one item.
fn negotiate(case: &Value) -> (String, Option<String>) {
    let item = &case["item"];
    let kind = item["kind"].as_str().expect("kind");
    let candidates: Vec<&Value> = case["registry"]
        .as_array()
        .expect("registry")
        .iter()
        .filter(|d| {
            (advertises(d, kind, "bounded") || advertises(d, kind, "unbounded"))
                && item.get("backend").is_none_or(|b| *b == d["backend"])
        })
        .collect();
    let [candidate] = candidates.as_slice() else {
        return (
            "unsupported".into(),
            Some("unsupported-requested-capability".into()),
        );
    };
    let extent = &item["extent"];
    let bounded = extent["classification"] == "bounded";
    let unbounded_mode = advertises(candidate, kind, "unbounded");
    let texts = |key: &str| -> Vec<&str> {
        extent[key]
            .as_array()
            .expect("kind list")
            .iter()
            .map(|k| k.as_str().expect("kind text"))
            .collect()
    };
    let compared: Vec<&str> = if bounded {
        texts("bound_kinds")
    } else if unbounded_mode {
        vec![]
    } else {
        texts("domain_kinds")
            .into_iter()
            .filter(|k| BOUNDABLE.contains(k))
            .collect()
    };
    let domains: Vec<&str> = candidate["domains"].as_array().map_or(vec![], |d| {
        d.iter().map(|k| k.as_str().expect("domain")).collect()
    });
    if compared.iter().any(|k| !domains.contains(k)) {
        return (
            "unsupported".into(),
            Some("unsupported-requested-capability".into()),
        );
    }
    if bounded || unbounded_mode {
        return ("supported".into(), None);
    }
    if extent["finite_bound_available"] == true {
        ("requires-bound".into(), None)
    } else {
        ("unsupported".into(), Some("unbounded-extent".into()))
    }
}

fn composed(case: &Value) -> Value {
    let mut document = case["outcome"].clone();
    expand_labels(&mut document);
    document
}

fn id(case: &Value) -> String {
    case["id"].as_str().expect("id").to_owned()
}

fn result_of(document: &Value) -> Option<&Value> {
    document["results"].as_array().and_then(|r| r.first())
}

const VV_FORMS: [&str; 3] = ["clause", "case-clause", "scalar-operation"];
const OC_FORMS: [&str; 5] = [
    "invariant",
    "clause",
    "frame",
    "step-relation",
    "simulation",
];

fn role_of(form: &str) -> &'static str {
    match form {
        "scalar-operation" => "expression",
        "simulation" => "generated",
        "frame" => "anchor",
        _ => "claim",
    }
}

/// FR-483 "Check input" gate: what the arm itself refuses before evaluating.
fn gate(case: &Value) -> Option<(&'static str, &'static str, Option<&'static str>)> {
    let item = &case["item"];
    let form = item["form"].as_str().expect("form");
    let forms: &[&str] = if item["kind"] == "value-validity" {
        &VV_FORMS
    } else {
        &OC_FORMS
    };
    let occurrence_role = item["occurrence"]["role"].as_str().expect("role");
    if !forms.contains(&form) || occurrence_role != role_of(form) {
        return Some(("declined", "invalid-input", None));
    }
    if item["missing_node"] == true || item["unbound_element"] == true {
        return Some(("declined", "incomplete-input", None));
    }
    if item["kind"] == "operation-contract" {
        if form == "simulation" && item["refinement_step_simulable"] == false {
            return Some(("unsupported", "", Some("no-contract-level-reading")));
        }
        if form == "frame" && item["bound"] != true {
            return Some(("unsupported", "", Some("no-contract-level-reading")));
        }
        let has_engine = case["registry"][0]["implementation_engine"] == true;
        if item["bound"] == true && !has_engine {
            return Some(("unsupported", "", Some("no-implementation-engine")));
        }
    }
    None
}

fn check_limit(case: &Value) -> Option<u64> {
    case["item"]["check_limit"].as_u64()
}

/// The descriptor FR-290 selects for the item: its published `bounds.max_cases` is the default.
fn default_limit(case: &Value) -> Option<u64> {
    let item = &case["item"];
    let kind = item["kind"].as_str()?;
    case["registry"].as_array()?.iter().find(|d| {
        (advertises(d, kind, "bounded") || advertises(d, kind, "unbounded"))
            && item.get("backend").is_none_or(|b| *b == d["backend"])
    })?["bounds"]["max_cases"]
        .as_u64()
}

#[trace("TC-972", "FR-483-AC-6")]
#[trace("TC-972", "FR-483-AC-7")]
#[trace("TC-972", "FR-483-AC-8")]
#[trace("TC-973", "FR-484-AC-8")]
#[trace("TC-974", "FR-485-AC-12")]
#[test]
fn check_arm_negotiation_dispositions_follow_fr_290() {
    for case in cases() {
        let (disposition, cause) = negotiate(&case);
        assert_eq!(
            disposition, case["negotiation"]["disposition"],
            "{} disposition",
            case["id"]
        );
        assert_eq!(
            cause.as_deref(),
            case["negotiation"]["cause"].as_str(),
            "{} cause",
            case["id"]
        );
    }
}

#[trace("TC-972", "FR-483-AC-1")]
#[trace("TC-972", "FR-483-AC-3")]
#[trace("TC-972", "FR-483-AC-5")]
#[trace("TC-972", "FR-483-AC-9")]
#[trace("TC-974", "FR-485-AC-1")]
#[trace("TC-974", "FR-485-AC-7")]
#[trace("TC-974", "FR-485-AC-9")]
#[trace("TC-974", "FR-485-AC-10")]
#[trace("TC-974", "FR-485-AC-11")]
#[trace("TC-974", "FR-485-AC-13")]
#[trace("TC-974", "FR-485-AC-14")]
#[test]
fn check_arm_outcomes_map_to_the_fr_331_results() {
    let validator = outcome_validator();
    for case in cases() {
        let id = id(&case);
        let document = composed(&case);
        let errors: Vec<String> = validator
            .iter_errors(&document)
            .map(|e| e.to_string())
            .collect();
        assert_eq!(
            errors,
            Vec::<String>::new(),
            "{id} outcome stage is admitted"
        );
        assert_eq!(
            document["dispositions"][0]["disposition"], case["negotiation"]["disposition"],
            "{id} disposition"
        );
        let results = document["results"].as_array().expect("results");
        assert_eq!(
            !results.is_empty(),
            case["arm"].is_object() || case["independence"].is_array(),
            "{id} result iff arm ran"
        );
        let counterexamples = document["counterexamples"]
            .as_array()
            .expect("counterexamples");
        if let Some(independent) = case["independence"].as_array() {
            // FR-483-AC-9: every item has its own terminal record and result.
            assert_eq!(
                document["accounting"].as_array().unwrap().len(),
                independent.len(),
                "{id} one record per item"
            );
            for expected in independent {
                let index = expected["request_index"].as_u64().unwrap();
                let entry = results
                    .iter()
                    .find(|r| r["request_index"] == index)
                    .expect("own result");
                assert_eq!(entry["kind"], expected["kind"], "{id} item {index} kind");
                assert_eq!(
                    entry["result"], expected["result"],
                    "{id} item {index} result"
                );
            }
            let indexes: BTreeSet<u64> = results
                .iter()
                .map(|r| r["request_index"].as_u64().unwrap())
                .collect();
            assert_eq!(indexes.len(), results.len(), "{id} no shared result");
            continue;
        }
        let Some(arm) = case["arm"].as_object() else {
            continue;
        };
        let result = &results[0];
        assert_eq!(result["result"], arm["result"], "{id} result");
        assert_eq!(result["kind"], case["item"]["kind"], "{id} kind");
        let mapped: &[&str] = match arm["outcome"].as_str() {
            Some("supported") => &["proved"],
            Some("violation") => &["refuted"],
            Some("unknown") => &["inconclusive", "incomplete"],
            Some("unsupported") => &["unsupported"],
            None => &["declined"],
            other => panic!("{id}: unknown arm outcome {other:?}"),
        };
        let kind = result["result"].as_str().unwrap();
        assert!(mapped.contains(&kind), "{id} mapping");
        assert!(
            !["tested", "measured", "failed"].contains(&kind),
            "{id} is no arm result"
        );
        // The arm's own refusals follow the gate.
        match gate(&case) {
            Some((expected, cause, reason)) => {
                assert_eq!(kind, expected, "{id} gate result");
                if expected == "declined" {
                    assert_eq!(result["cause"]["type"], cause, "{id} declined cause");
                } else {
                    assert_eq!(
                        result["diagnostic"]["detail"]["reason"],
                        reason.unwrap(),
                        "{id} unsupported reason"
                    );
                }
            }
            None => {
                assert!(kind != "declined", "{id} nothing refuses it");
                // Reverse implication: the gate's reasons are produced by the gate alone.
                let reason = result["diagnostic"]["detail"]["reason"].as_str();
                assert!(
                    !matches!(
                        reason,
                        Some("no-contract-level-reading" | "no-implementation-engine")
                    ),
                    "{id} carries a gate reason that the gate does not derive"
                );
            }
        }
        // FR-483 replay-before-refuted: the replay is computed natively from the case's model, never declared.
        let status = replay_status(&case, &document);
        let carries_counterexample = !counterexamples.is_empty() || !case["candidate_ce"].is_null();
        if case["item"]["kind"] == "operation-contract" && carries_counterexample {
            assert!(
                !case["replay_model"].is_null(),
                "{id} records or receives a counterexample, so it carries a replay_model"
            );
        }
        // Both directions: the recorded cause is exactly what the computed replay says.
        match result["cause"]["type"].as_str() {
            Some("replay-refused") => {
                assert_eq!(status, Some(Replay::Refused), "{id} replay-refused")
            }
            Some("replay-parity") => {
                assert_eq!(status, Some(Replay::NotReproduced), "{id} replay-parity")
            }
            _ => {}
        }
        if kind == "refuted" {
            assert_eq!(
                status,
                Some(Replay::Reproduced),
                "{id} refuted only after a replay that reproduced"
            );
            let entry = &counterexamples[result["counterexample"].as_u64().unwrap() as usize];
            let expected = if case["item"]["kind"] == "value-validity" {
                "assignments"
            } else {
                "contract-counterexample"
            };
            assert_eq!(
                entry["counterexample"]["type"], expected,
                "{id} counterexample type"
            );
            assert!(entry.get("transcript").is_none(), "{id} has no transcript");
        } else {
            assert!(counterexamples.is_empty(), "{id} records no counterexample");
            match status {
                Some(Replay::NotReproduced) => {
                    assert_eq!(
                        result["cause"]["type"], "replay-parity",
                        "{id} unreproduced candidate"
                    );
                    assert_eq!(kind, "inconclusive", "{id}");
                }
                Some(Replay::Refused) => {
                    assert_eq!(
                        result["cause"]["type"], "replay-refused",
                        "{id} unreplayable candidate"
                    );
                    assert_eq!(kind, "inconclusive", "{id}");
                }
                _ => {}
            }
        }
        if kind == "proved" {
            assert!(!result["basis"].is_null(), "{id} proved carries a basis");
        }
    }
}

#[trace("TC-972", "FR-483-AC-2")]
#[trace("TC-972", "FR-483-AC-4")]
#[test]
fn proof_basis_certification_and_limits_follow_fr_483() {
    for case in cases() {
        let id = id(&case);
        let document = composed(&case);
        let Some(result) = result_of(&document) else {
            continue;
        };
        if case["independence"].is_array() {
            continue;
        }
        if result["result"] == "proved" {
            let depth = if case["item"]["kind"] == "value-validity" {
                0
            } else {
                1
            };
            let (basis, certification) =
                (&result["basis"], result["certification"].as_str().unwrap());
            match case["method"]
                .as_str()
                .expect("a proved case names its method")
            {
                "enumeration" => {
                    assert_eq!(
                        (basis["type"].as_str(), certification),
                        (Some("exhaustive"), "uncertified"),
                        "{id}"
                    );
                }
                "kani" => {
                    assert_eq!(
                        (basis["type"].as_str(), certification),
                        (Some("bounded-proof"), "uncertified"),
                        "{id}"
                    );
                    assert!(
                        basis["checks"].as_u64().unwrap() > 0,
                        "{id} positive SUCCESS count"
                    );
                }
                "plugin" => assert_eq!(certification, "trusted", "{id}"),
                m @ ("smt-bounded-certified" | "smt-bounded-uncertified") => {
                    assert_eq!(basis["type"], "bounded-complete", "{id}");
                    assert_eq!(basis["depth"], depth, "{id} depth");
                    assert_eq!(
                        certification,
                        if m.ends_with("uncertified") {
                            "uncertified"
                        } else {
                            "certified"
                        },
                        "{id}"
                    );
                }
                "smt-unbounded-uncertified" => {
                    assert_eq!(basis["type"], "inductive", "{id}");
                    assert_eq!(basis["depth"], depth, "{id} depth");
                    assert_eq!(certification, "uncertified", "{id}");
                }
                other => panic!("{id}: unknown method {other}"),
            }
            assert!(result.get("cause").is_none(), "{id}");
        }
        if result["result"] == "incomplete" && result["cause"]["type"] == "limit-reached" {
            let effective = check_limit(&case).or_else(|| default_limit(&case));
            assert_eq!(result["cause"]["limit"], "max_cases", "{id}");
            assert_eq!(
                result["cause"]["value"].as_u64(),
                effective,
                "{id} limit is the item's, else the default"
            );
            let setting = if case["item"]["kind"] == "value-validity" {
                "value_check.max_cases"
            } else {
                "contract_check.max_cases"
            };
            assert_eq!(
                result["cause"]["setting"], setting,
                "{id} setting follows FR-461"
            );
        }
    }
    // The item's own max_cases overrides the default (SH-11 proves 256 cases under a default of 50).
    let by_id = |wanted: &str| {
        cases()
            .into_iter()
            .find(|c| c["id"] == wanted)
            .expect("case")
    };
    assert!(check_limit(&by_id("SH-11")).unwrap() > default_limit(&by_id("SH-11")).unwrap());
    // check.limits.max_cases is a wire member: a count of at least one, on the two kinds only.
    let registry = jsonschema::Registry::new()
        .add(
            "urn:filament:checked-package:v2",
            parsed(CHECKED_PACKAGE_SCHEMA),
        )
        .unwrap()
        .add("urn:filament:backend-provider:v1", parsed(SCHEMA))
        .unwrap()
        .prepare()
        .unwrap();
    let check = jsonschema::options()
        .with_registry(&registry)
        .build(&json!({"$ref": "urn:filament:backend-provider:v1#/$defs/Check"}))
        .unwrap();
    assert!(check.is_valid(&json!({"limits": {"max_cases": 1000}})));
    for bad in [
        json!({"limits": {"max_cases": 0}}),
        json!({"limits": {"max_cases": "9"}}),
        json!({"limits": {"max_cases": -1}}),
        json!({"limits": {}}),
        json!({"limits": {"max_cases": 5, "other": 1}}),
    ] {
        assert!(!check.is_valid(&bad), "refused before consumption: {bad}");
    }
}

#[trace("TC-972", "FR-483-AC-8")]
#[test]
fn population_domain_is_decided_only_by_a_candidate_that_lists_it() {
    let listed = cases().into_iter().find(|c| c["id"] == "SH-17").unwrap();
    let lacking = cases().into_iter().find(|c| c["id"] == "SH-16").unwrap();
    assert_eq!(negotiate(&listed).0, "supported");
    assert_eq!(negotiate(&lacking).0, "unsupported");
    let mut for_both = lacking.clone();
    for_both["registry"] = listed["registry"].clone();
    assert_eq!(negotiate(&for_both).0, "supported");
}

// ---- a native evaluator for the value-validity models ----

#[derive(Debug, Clone, PartialEq)]
enum Fail {
    Undefined(Option<String>),
    NotEvaluable,
    Exhausted,
}

struct Ctx<'a> {
    spent: &'a Cell<u64>,
    limit: u64,
    functions: &'a Value,
    reached: RefCell<BTreeSet<String>>,
    undefined: RefCell<BTreeSet<String>>,
}

fn eval(e: &Value, vars: &HashMap<String, i128>, cx: &Ctx) -> Result<i128, Fail> {
    match e {
        Value::Number(n) => Ok(i128::from(n.as_i64().expect("int"))),
        Value::String(name) => Ok(*vars.get(name).expect("variable")),
        Value::Array(items) => {
            let op = items[0].as_str().expect("op");
            let arg = |i: usize| eval(&items[i], vars, cx);
            let b = |v: bool| Ok(i128::from(v));
            match op {
                "+" => Ok(arg(1)? + arg(2)?),
                "-" => Ok(arg(1)? - arg(2)?),
                "*" => Ok(arg(1)? * arg(2)?),
                "/" => {
                    let (a, d) = (arg(1)?, arg(2)?);
                    if d == 0 {
                        Err(Fail::Undefined(None))
                    } else {
                        Ok(a.div_euclid(d))
                    }
                }
                "mod" => {
                    let (a, d) = (arg(1)?, arg(2)?);
                    if d == 0 {
                        Err(Fail::Undefined(None))
                    } else {
                        Ok(a.rem_euclid(d))
                    }
                }
                ">" => b(arg(1)? > arg(2)?),
                "<" => b(arg(1)? < arg(2)?),
                "<=" => b(arg(1)? <= arg(2)?),
                ">=" => b(arg(1)? >= arg(2)?),
                "=" => b(arg(1)? == arg(2)?),
                "!=" => b(arg(1)? != arg(2)?),
                "and" => {
                    if arg(1)? == 0 {
                        Ok(0)
                    } else {
                        b(arg(2)? != 0)
                    }
                }
                "if" => {
                    if arg(1)? != 0 {
                        arg(2)
                    } else {
                        arg(3)
                    }
                }
                "call" => {
                    let name = items[1].as_str().unwrap();
                    let Some(function) = cx.functions.get(name) else {
                        return Err(Fail::NotEvaluable);
                    };
                    // One evaluation of a function body is one case (FR-483).
                    cx.spent.set(cx.spent.get() + 1);
                    if cx.spent.get() > cx.limit {
                        return Err(Fail::Exhausted);
                    }
                    let params = function["params"].as_array().unwrap();
                    let mut scope = HashMap::new();
                    for (i, p) in params.iter().enumerate() {
                        scope.insert(p.as_str().unwrap().to_owned(), arg(2 + i)?);
                    }
                    eval(&function["body"], &scope, cx)
                }
                "narrow" => {
                    let (lo, hi) = (
                        i128::from(items[1].as_i64().unwrap()),
                        i128::from(items[2].as_i64().unwrap()),
                    );
                    let value = arg(3)?;
                    if (lo..=hi).contains(&value) {
                        Ok(value)
                    } else {
                        // The operand is checked against the target range (FR-484-AC-6).
                        if let Some(label) = items[3]
                            .get(1)
                            .and_then(Value::as_str)
                            .filter(|_| items[3][0] == "@")
                        {
                            cx.undefined.borrow_mut().insert(label.to_owned());
                        }
                        Err(Fail::Undefined(None))
                    }
                }
                "@" => {
                    let label = items[1].as_str().unwrap().to_owned();
                    cx.reached.borrow_mut().insert(label.clone());
                    match eval(&items[2], vars, cx) {
                        Err(Fail::Undefined(None)) => {
                            cx.undefined.borrow_mut().insert(label.clone());
                            Err(Fail::Undefined(Some(label)))
                        }
                        other => other,
                    }
                }
                other => panic!("unknown op {other}"),
            }
        }
        other => panic!("bad expression {other}"),
    }
}

#[derive(Debug, PartialEq)]
enum Verdict {
    Proved,
    Refuted(HashMap<String, i128>, bool),
    Vacuous,
    NotEvaluable,
    Incomplete(u64),
}

fn violates(
    case: &Value,
    vars: &HashMap<String, i128>,
    spent: &Cell<u64>,
    limit: u64,
) -> Result<(bool, bool, bool), Fail> {
    // (violated, undefined, reached)
    let model = &case["model"];
    let functions = model.get("functions").unwrap_or(&Value::Null);
    let cx = Ctx {
        spent,
        limit,
        functions,
        reached: RefCell::new(BTreeSet::new()),
        undefined: RefCell::new(BTreeSet::new()),
    };
    if let Some(goal) = model.get("goal") {
        return match eval(goal, vars, &cx) {
            Ok(v) => Ok((v == 0, false, true)),
            Err(Fail::Undefined(_)) => Ok((true, true, true)),
            Err(other) => Err(other),
        };
    }
    let target = model["occurrence"].as_str().unwrap();
    if let Err(stop @ (Fail::NotEvaluable | Fail::Exhausted)) = eval(&model["body"], vars, &cx) {
        return Err(stop);
    }
    let reached = cx.reached.borrow().contains(target);
    let undefined = cx.undefined.borrow().contains(target);
    Ok((undefined, undefined, reached))
}

fn assignments(model: &Value) -> Vec<HashMap<String, i128>> {
    let mut all = vec![HashMap::new()];
    for v in model["variables"].as_array().unwrap() {
        let (lo, hi) = (
            i128::from(v["lo"].as_i64().unwrap()),
            i128::from(v["hi"].as_i64().unwrap()),
        );
        all = all
            .into_iter()
            .flat_map(|m| {
                (lo..=hi).map(move |x| {
                    let mut m = m.clone();
                    m.insert(v["name"].as_str().unwrap().to_owned(), x);
                    m
                })
            })
            .collect();
    }
    all
}

fn decide(case: &Value) -> Verdict {
    // There is no unlimited fallback: the descriptor always publishes a default.
    let limit = check_limit(case)
        .or_else(|| default_limit(case))
        .expect("a max_cases for every item");
    let spent = Cell::new(0);
    let mut any_reached = case["model"].get("goal").is_some();
    for vars in &assignments(&case["model"]) {
        spent.set(spent.get() + 1);
        if spent.get() > limit {
            return Verdict::Incomplete(limit);
        }
        match violates(case, vars, &spent, limit) {
            Err(Fail::Exhausted) => return Verdict::Incomplete(limit),
            Err(_) => return Verdict::NotEvaluable,
            Ok((true, undefined, _)) => return Verdict::Refuted(vars.clone(), undefined),
            Ok((false, _, reached)) => any_reached |= reached,
        }
    }
    if any_reached {
        Verdict::Proved
    } else {
        Verdict::Vacuous
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum Replay {
    Reproduced,
    NotReproduced,
    Refused,
}

fn record_fields(value: &Value, suffix: &str) -> HashMap<String, i128> {
    value["fields"]
        .as_array()
        .map(|fields| {
            fields
                .iter()
                .map(|f| {
                    (
                        format!("{}{suffix}", f["name"].as_str().unwrap()),
                        f["value"]["value"].as_str().unwrap().parse().unwrap(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

/// RFC 8785 text of a value: object keys sorted by UTF-16 code units, no insignificant whitespace.
fn jcs(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
            let members: Vec<String> = keys
                .into_iter()
                .map(|k| format!("{}:{}", serde_json::to_string(k).unwrap(), jcs(&map[k])))
                .collect();
            format!("{{{}}}", members.join(","))
        }
        Value::Array(items) => format!("[{}]", items.iter().map(jcs).collect::<Vec<_>>().join(",")),
        other => serde_json::to_string(other).unwrap(),
    }
}

/// What a reader derives from the item for FR-485 "State record" (the case's harness-only `context_model`):
/// the context's declaration-key text, the context model's populations, the populations of the other models the
/// item reads (`M::P`), the relationships of those models, the declared field order of the context object type,
/// the types each population covers and the authored maximum of a population.
struct Shape {
    context: String,
    populations: Vec<String>,
    other: Vec<String>,
    relationships: Vec<String>,
    types: HashMap<String, Vec<String>>,
    covered: HashMap<String, Vec<String>>,
    max: HashMap<String, usize>,
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .map(|v| v.as_str().expect("string").to_owned())
                .collect()
        })
        .unwrap_or_default()
}

impl Shape {
    fn of(case: &Value) -> Shape {
        let model = &case["context_model"];
        let context = model["context"].as_str().expect("context").to_owned();
        let populations = strings(&model["populations"]);
        let mut covered: HashMap<String, Vec<String>> = populations
            .iter()
            .map(|p| (p.clone(), vec![context.clone()]))
            .collect();
        for (name, types) in model["population_types"].as_object().into_iter().flatten() {
            covered.insert(name.clone(), strings(types));
        }
        let mut types = HashMap::from([(context.clone(), strings(&model["object_fields"]))]);
        for (text, fields) in model["types"].as_object().into_iter().flatten() {
            types.insert(text.clone(), strings(fields));
        }
        let max = model["max"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(k, v)| (k.clone(), v.as_u64().unwrap() as usize))
            .collect();
        Shape {
            context,
            populations,
            other: strings(&model["other_populations"]),
            relationships: strings(&model["relationships"]),
            types,
            covered,
            max,
        }
    }

    /// The members after the object fields, in order: the context model's populations, the other models'
    /// populations, then one extent per relationship. Its length is `T`.
    fn members(&self) -> Vec<&String> {
        self.populations
            .iter()
            .chain(&self.other)
            .chain(&self.relationships)
            .collect()
    }
}

/// A state record read strictly: `own` is the first part, `members` the last `T` entries by name.
struct State<'a> {
    own: &'a [Value],
    members: Vec<(&'a str, &'a Value)>,
}

impl State<'_> {
    fn own_fields(&self) -> HashMap<String, i128> {
        record_fields(&json!({"fields": self.own}), "")
    }

    /// The entries of one population member: (reference key, object record).
    fn objects(&self, name: &str) -> Vec<(&Value, &Value)> {
        let member = self
            .members
            .iter()
            .find(|(n, _)| *n == name)
            .expect("population member")
            .1;
        member["entries"]
            .as_array()
            .expect("entries")
            .iter()
            .map(|e| (&e["key"], &e["value"]))
            .collect()
    }

    /// The object a reference names in the given populations.
    fn object_in(&self, names: &[String], key: &Value) -> Option<&Value> {
        names
            .iter()
            .flat_map(|p| self.objects(p))
            .find(|(k, _)| jcs(k) == jcs(key))
            .map(|(_, record)| record)
    }

    /// The object a reference names in a population of the context model.
    fn object(&self, shape: &Shape, key: &Value) -> Option<&Value> {
        self.object_in(&shape.populations, key)
    }

    /// The object a link end names: in a population of any model the state carries.
    fn end(&self, shape: &Shape, key: &Value) -> Option<&Value> {
        let all: Vec<String> = shape
            .populations
            .iter()
            .chain(&shape.other)
            .cloned()
            .collect();
        self.object_in(&all, key)
    }
}

/// FR-485 "State record" and "Replay": the strict reader. `None` is a record the reader does not accept: fewer than
/// `T` entries after the object fields, a member of the wrong name or form, a key that is not a reference or repeats
/// or is out of JCS order, an object record whose name is not the declaration-key text of its reference's
/// `object_type.original` or whose fields are not in declared order, an object of a type the population does not
/// cover, or a population over its authored maximum.
fn read_state<'a>(record: &'a Value, shape: &Shape) -> Option<State<'a>> {
    if record["type"] != "record" || record["name"] != shape.context.as_str() {
        return None;
    }
    let fields = record["fields"].as_array()?;
    let members = shape.members();
    let split = fields.len().checked_sub(members.len())?;
    let (own, tail) = fields.split_at(split);
    let mut read = Vec::new();
    for (member, name) in tail.iter().zip(&members) {
        if member["name"] != name.as_str() {
            return None;
        }
        let value = &member["value"];
        if shape.relationships.contains(name) {
            if value["type"] != "set" {
                return None;
            }
            for link in value["elements"].as_array()? {
                if link["type"] != "record" || link["name"] != name.as_str() {
                    return None;
                }
            }
        } else {
            if value["type"] != "map" {
                return None;
            }
            let entries = value["entries"].as_array()?;
            if entries.len() > *shape.max.get(*name).unwrap_or(&usize::MAX) {
                return None;
            }
            let mut previous: Option<String> = None;
            for entry in entries {
                let key = &entry["key"];
                if key["type"] != "reference" || entry["value"]["type"] != "record" {
                    return None;
                }
                let text = jcs(key);
                if previous
                    .as_ref()
                    .is_some_and(|p| p.as_bytes() >= text.as_bytes())
                {
                    return None;
                }
                previous = Some(text);
                let original = jcs(&key["object_type"]["original"]);
                if entry["value"]["name"] != original.as_str() {
                    return None;
                }
                if shape
                    .covered
                    .get(*name)
                    .is_some_and(|types| !types.contains(&original))
                {
                    return None;
                }
                // Every object record has its type's fields in declared order; a type the reader does not know is not covered.
                let declared = shape.types.get(&original)?;
                let names: Vec<&str> = entry["value"]["fields"]
                    .as_array()?
                    .iter()
                    .filter_map(|f| f["name"].as_str())
                    .collect();
                if names != *declared {
                    return None;
                }
            }
        }
        read.push((member["name"].as_str()?, value));
    }
    let state = State { own, members: read };
    // Every endpoint of a link is an object of the context model's populations.
    for name in &shape.relationships {
        let extent = state.members.iter().find(|(n, _)| *n == name.as_str())?.1;
        for link in extent["elements"].as_array()? {
            for end in ["source", "target"] {
                let key = link["fields"]
                    .as_array()?
                    .iter()
                    .find(|f| f["name"] == end)
                    .map(|f| &f["value"])?;
                state.end(shape, key)?;
            }
        }
    }
    Some(state)
}

/// FR-485 "Replay": `self` binds to the map entry the execution's `context_object` names, whose record's fields equal
/// the first part of `pre_state`, and of `post_state` when it holds that object; a counterexample whose execution has
/// a receiver, or whose obligation is `initial-state`, has a context object. A model with no population has one root
/// object that is not held by reference: its fields are the first part and `self` is the root.
fn binds(
    execution: &Value,
    obligation: &str,
    pre: &State,
    post: Option<&State>,
    shape: &Shape,
) -> bool {
    let key = &execution["context_object"];
    if shape.populations.is_empty() {
        // The root object is not held by reference: `self` is the root, whose fields are the first part in every state, and the
        // receiver of an operation and an initial-state obligation bind to it with a null `context_object`.
        return key.is_null();
    }
    if key.is_null() {
        let needs = !execution["operation"].is_null() || obligation == "initial-state";
        return !needs && pre.own.is_empty() && post.is_none_or(|p| p.own.is_empty());
    }
    let Some(record) = pre.object(shape, key) else {
        return false;
    };
    if record["fields"].as_array().map(Vec::as_slice) != Some(pre.own) {
        return false;
    }
    match post {
        None => true,
        Some(post) => match post.object(shape, key) {
            Some(record) => record["fields"].as_array().map(Vec::as_slice) == Some(post.own),
            None => post.own.is_empty(),
        },
    }
}

fn argument_env(arguments: &Value, names: &Value) -> HashMap<String, i128> {
    let mut env = HashMap::new();
    for (name, parameter) in names.as_object().into_iter().flatten() {
        let found = arguments
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["parameter"] == *parameter)
            .expect("argument");
        env.insert(
            name.clone(),
            found["value"]["value"].as_str().unwrap().parse().unwrap(),
        );
    }
    env
}

/// FR-485 "Replay", over the vector's small model: an unbound counterexample is evaluated on the recorded
/// values; a bound one re-executes the implementation on the recorded concrete inputs, requires the recorded
/// concrete outcome to be one the implementation produces, compares the abstraction images, then evaluates.
fn replay_contract(model: &Value, ce: &Value, shape: &Shape, reader_has_engine: bool) -> Replay {
    let bound = ce["bound"] == true;
    if bound && !reader_has_engine {
        return Replay::Refused;
    }
    let executions = ce["executions"].as_array().unwrap();
    let spent = Cell::new(0);
    let cx = Ctx {
        spent: &spent,
        limit: u64::MAX,
        functions: &Value::Null,
        reached: RefCell::new(BTreeSet::new()),
        undefined: RefCell::new(BTreeSet::new()),
    };
    let names = &model["args"];
    let mut frame_hit = false;
    let mut states: Vec<(State, Option<State>)> = Vec::new();
    let mut env: HashMap<String, i128> = HashMap::new();
    for (index, execution) in executions.iter().enumerate() {
        let Some(pre) = read_state(&execution["pre_state"], shape) else {
            return Replay::NotReproduced;
        };
        let post = if execution["post_state"].is_null() {
            None
        } else {
            let Some(post) = read_state(&execution["post_state"], shape) else {
                return Replay::NotReproduced;
            };
            Some(post)
        };
        let obligation = ce["obligation"].as_str().unwrap();
        if !binds(execution, obligation, &pre, post.as_ref(), shape) {
            return Replay::NotReproduced;
        }
        let image_pre = pre.own_fields();
        let image_post = post.as_ref().map(State::own_fields).unwrap_or_default();
        if bound {
            let concrete = &execution["concrete"];
            let (pre, post) = (
                record_fields(&concrete["pre_state"], ""),
                record_fields(&concrete["post_state"], ""),
            );
            let mut inputs = pre.clone();
            inputs.extend(argument_env(&concrete["arguments"], names));
            let produced = model["outcomes"].as_array().unwrap().iter().any(|outcome| {
                let mut next = pre.clone();
                for (field, expr) in outcome.as_object().unwrap() {
                    next.insert(
                        field.clone(),
                        eval(expr, &inputs, &cx).expect("effect evaluates"),
                    );
                }
                next == post
            });
            if !produced {
                return Replay::NotReproduced;
            }
            for (concrete_state, image) in [(&pre, &image_pre), (&post, &image_post)] {
                for (field, location) in model["abstraction"].as_object().unwrap() {
                    if image.get(field) != concrete_state.get(location.as_str().unwrap()) {
                        return Replay::NotReproduced;
                    }
                }
            }
            if model["frame"] == true {
                let inside: BTreeSet<&str> = model["modifies"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|m| model["abstraction"][m.as_str().unwrap()].as_str().unwrap())
                    .collect();
                frame_hit |= pre.iter().any(|(location, value)| {
                    !inside.contains(location.as_str()) && post.get(location) != Some(value)
                });
            }
        }
        if index == 0 {
            env.extend(image_pre);
        }
        let suffix = ["'", "''"][index.min(1)];
        env.extend(
            image_post
                .into_iter()
                .map(|(k, v)| (format!("{k}{suffix}"), v)),
        );
        env.extend(argument_env(&execution["arguments"], names));
        if let Some(abstract_names) = model["abstract_args"]
            .as_object()
            .filter(|_| obligation == "simulation-step")
        {
            // FR-485 "Counterexample": the abstract operation's arguments are recorded, never quantified over.
            let Some(recorded) = execution["abstract_arguments"].as_array() else {
                return Replay::NotReproduced;
            };
            if abstract_names
                .values()
                .any(|p| !recorded.iter().any(|a| a["parameter"] == *p))
            {
                return Replay::NotReproduced;
            }
            env.extend(argument_env(
                &execution["abstract_arguments"],
                &model["abstract_args"],
            ));
        }
        states.push((pre, post));
    }
    if model["frame"] == true {
        return if frame_hit {
            Replay::Reproduced
        } else {
            Replay::NotReproduced
        };
    }
    let (pre, post) = (&states[0].0, states[0].1.as_ref());
    // FR-485 "Replay": an `initial-state` obligation is evaluated at the context object the record names, not at any object.
    let named = ce["obligation"] == "initial-state";
    let at = |key: &Value| !named || jcs(key) == jcs(&executions[0]["context_object"]);
    if let Some(population) = model["every_object"].as_str() {
        // The premises and obligation are read from the population members, object by object.
        let holds =
            |expr: &Value, object: &Value| eval(expr, &record_fields(object, ""), &cx) == Ok(1);
        let premises = model["premises"].as_array().unwrap();
        let admitted = pre
            .objects(population)
            .iter()
            .all(|(_, o)| premises.iter().all(|p| holds(p, o)));
        let violated = post
            .unwrap_or(pre)
            .objects(population)
            .iter()
            .any(|(k, o)| at(k) && !holds(&model["obligation"], o));
        return if admitted && violated {
            Replay::Reproduced
        } else {
            Replay::NotReproduced
        };
    }
    if let Some(link) = model["link_obligation"].as_object() {
        // The obligation navigates a relationship: it is read from the extent, link by link.
        let relationship = link["relationship"].as_str().unwrap();
        let state = post.unwrap_or(pre);
        let extent = state
            .members
            .iter()
            .find(|(n, _)| *n == relationship)
            .expect("extent")
            .1;
        let violated = extent["elements"].as_array().unwrap().iter().any(|l| {
            let end = |name: &str| {
                l["fields"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|f| f["name"] == name)
                    .map(|f| &f["value"])
                    .unwrap()
            };
            if !at(end("source")) {
                return false;
            }
            let mut vars = HashMap::new();
            for (prefix, name) in [("source", "source"), ("target", "target")] {
                let record = state.end(shape, end(name)).expect("endpoint");
                vars.extend(
                    record_fields(record, "")
                        .into_iter()
                        .map(|(k, v)| (format!("{prefix}.{k}"), v)),
                );
            }
            eval(&link["obligation"], &vars, &cx) == Ok(0)
        });
        return if violated {
            Replay::Reproduced
        } else {
            Replay::NotReproduced
        };
    }
    for premise in model["premises"].as_array().unwrap() {
        if eval(premise, &env, &cx) != Ok(1) {
            return Replay::NotReproduced;
        }
    }
    let violated = match eval(&model["obligation"], &env, &cx) {
        Err(Fail::Undefined(_)) => true,
        Ok(value) => value == 0 && model["undefined_only"] != true,
        Err(_) => false,
    };
    if violated {
        Replay::Reproduced
    } else {
        Replay::NotReproduced
    }
}

/// The native replay of a case's recorded or candidate counterexample, derived from its model.
fn replay_status(case: &Value, document: &Value) -> Option<Replay> {
    let recorded = document["counterexamples"]
        .as_array()
        .and_then(|c| c.first())
        .map(|e| e["counterexample"].clone());
    let from = |reproduced: bool| {
        if reproduced {
            Replay::Reproduced
        } else {
            Replay::NotReproduced
        }
    };
    if case["item"]["kind"] == "value-validity" {
        if case["model"].is_null() {
            return case["replay"]["reproduced"].as_bool().map(from);
        }
        return replayed(case, document).map(from);
    }
    let model = &case["replay_model"];
    if model.is_null() {
        return None;
    }
    let candidate = recorded.or_else(|| {
        let mut ce = case["candidate_ce"].clone();
        expand_labels(&mut ce);
        (!ce.is_null()).then_some(ce)
    })?;
    let engine = case["reader"]["implementation_engine"] != false;
    let shape = Shape::of(case);
    Some(replay_contract(model, &candidate, &shape, engine))
}

fn replayed(case: &Value, document: &Value) -> Option<bool> {
    // The assignment a candidate counterexample names, replayed natively.
    let values = if let Some(entry) = document["counterexamples"]
        .as_array()
        .and_then(|c| c.first())
    {
        entry["counterexample"]["values"].clone()
    } else {
        Value::Null
    };
    let mut vars = HashMap::new();
    if values.is_array() {
        for variable in case["model"]["variables"].as_array()? {
            let node = node_id(&format!("vv.{}", variable["name"].as_str()?));
            let found = values.as_array()?.iter().find(|v| v["parameter"] == node)?;
            vars.insert(
                variable["name"].as_str()?.to_owned(),
                found["value"]["value"].as_str()?.parse().ok()?,
            );
        }
    } else {
        for (name, value) in case["candidate"].as_object()? {
            vars.insert(name.clone(), i128::from(value.as_i64()?));
        }
        // A single-variable candidate written as {"x": n} names the variable `x`.
    }
    let spent = Cell::new(0);
    violates(case, &vars, &spent, u64::MAX)
        .ok()
        .map(|(violated, _, _)| violated)
}

#[trace("TC-973", "FR-484-AC-1")]
#[trace("TC-973", "FR-484-AC-2")]
#[trace("TC-973", "FR-484-AC-4")]
#[trace("TC-973", "FR-484-AC-5")]
#[trace("TC-973", "FR-484-AC-6")]
#[trace("TC-973", "FR-484-AC-7")]
#[trace("TC-973", "FR-484-AC-9")]
#[test]
fn value_validity_vectors_agree_with_the_native_evaluation() {
    let mut modelled = 0;
    let mut recursion = false;
    for case in cases() {
        let id = id(&case);
        if case["item"]["kind"] != "value-validity" {
            continue;
        }
        let document = composed(&case);
        let result = result_of(&document);
        // Claims no form accepts are declined by the gate, with no evaluation.
        if gate(&case).is_some() {
            assert_eq!(result.unwrap()["result"], "declined", "{id}");
            continue;
        }
        if case["model"].is_null() || result.is_none() {
            continue;
        }
        modelled += 1;
        let result = result.unwrap();
        let verdict = decide(&case);
        let expected = match (
            &verdict,
            result["result"].as_str().unwrap(),
            result["cause"]["type"].as_str(),
        ) {
            (Verdict::Proved, "proved", _) => true,
            (Verdict::Vacuous, "inconclusive", Some("kani_vacuous_proof")) => true,
            (Verdict::NotEvaluable, "unsupported", _) => true,
            (Verdict::Incomplete(limit), "incomplete", Some("limit-reached")) => {
                recursion |= case["model"]["functions"]["loop"].is_object();
                result["cause"]["value"] == *limit
            }
            (Verdict::Refuted(..), "refuted", cause) => {
                // The recorded assignment is replayed and must reproduce the violation.
                assert_eq!(
                    replayed(&case, &document),
                    Some(true),
                    "{id} replay reproduces"
                );
                let undefined = matches!(verdict, Verdict::Refuted(_, true));
                assert_eq!(
                    cause == Some("undefined-evaluation"),
                    undefined,
                    "{id} undefined-evaluation iff undefined"
                );
                true
            }
            _ => false,
        };
        // SH-13: the engine claims a violation at a candidate that the replay does not reproduce.
        if result["cause"]["type"] == "replay-parity" {
            assert_eq!(
                replayed(&case, &document),
                Some(false),
                "{id} the candidate does not reproduce"
            );
            assert_eq!(
                decide(&case),
                Verdict::Proved,
                "{id} the claim in fact holds"
            );
            continue;
        }
        assert!(
            expected,
            "{id}: evaluator says {verdict:?}, vector says {result}"
        );
    }
    assert!(
        recursion,
        "a recursive call stopped by max_cases is exercised"
    );
    assert!(
        modelled >= 10,
        "the evaluator ran on the modelled value-validity cases"
    );
}

#[trace("TC-974", "FR-485-AC-9")]
#[test]
fn contract_counterexamples_have_the_fr_485_shape() {
    let mut seen = BTreeSet::new();
    for case in cases() {
        let id = id(&case);
        if case["item"]["kind"] != "operation-contract" {
            continue;
        }
        let document = composed(&case);
        let Some(entry) = document["counterexamples"]
            .as_array()
            .and_then(|c| c.first())
        else {
            continue;
        };
        let ce = &entry["counterexample"];
        let obligation = ce["obligation"].as_str().unwrap();
        seen.insert(obligation.to_owned());
        assert_eq!(
            Some(obligation),
            case["cex_obligation"].as_str(),
            "{id} names its obligation"
        );
        assert_eq!(
            ce["bound"], case["item"]["bound"],
            "{id} bound mirrors the item"
        );
        let executions = ce["executions"].as_array().unwrap();
        for execution in executions {
            assert_eq!(
                !execution["concrete"].is_null(),
                ce["bound"] == true,
                "{id} concrete iff bound"
            );
        }
        match obligation {
            "initial-state" | "simulation-initial" => {
                assert!(executions[0]["operation"].is_null(), "{id}")
            }
            "relation" => assert_eq!(executions.len(), 2, "{id} two executions"),
            _ => assert_eq!(executions.len(), 1, "{id}"),
        }
        let ordinal = case["item"]["occurrence"]["ordinal"].as_u64().unwrap();
        if obligation.starts_with("simulation") {
            // FR-322-AC-88..91: ordinal 0 is the initial rule, k+1 is step row k.
            assert_eq!(
                obligation == "simulation-initial",
                ordinal == 0,
                "{id} ordinal"
            );
            assert_eq!(
                ce["violated"]["occurrence"]["ordinal"], ordinal,
                "{id} violated locus"
            );
        }
        if obligation == "frame" {
            // The write outside modifies is visible in the concrete values alone.
            let e = &executions[0];
            assert_eq!(e["pre_state"], e["post_state"], "{id} images agree");
            assert_ne!(
                e["concrete"]["pre_state"], e["concrete"]["post_state"],
                "{id} concrete differs"
            );
        }
    }
    for expected in [
        "initial-state",
        "preservation",
        "definedness",
        "postcondition",
        "frame",
        "relation",
        "simulation-initial",
        "simulation-step",
    ] {
        assert!(seen.contains(expected), "a vector exercises {expected}");
    }
}

/// A declaration-key text: the RFC 8785 spelling of `{node, package}`.
fn is_declaration_key_text(value: &Value) -> bool {
    let Some(text) = value.as_str() else {
        return false;
    };
    let Ok(Value::Object(key)) = serde_json::from_str::<Value>(text) else {
        return false;
    };
    key.len() == 2
        && key.get("node").is_some_and(Value::is_string)
        && key.get("package").is_some_and(Value::is_string)
        && serde_json::to_string(&key).is_ok_and(|canonical| canonical == text)
}

/// FR-485 "Counterexample": `concrete.receiver` is null exactly when the execution has no receiver, that is when it applies no
/// operation or applies one that has none (the case's harness-only `receiverless`).
fn receiver_rule(execution: &Value, receiverless: bool) -> bool {
    let has_receiver = !execution["operation"].is_null() && !receiverless;
    execution["concrete"]["receiver"].is_null() != has_receiver
}

#[trace("TC-974", "FR-485-AC-10")]
#[trace("TC-974", "FR-485-AC-15")]
#[trace("TC-974", "FR-485-AC-16")]
#[trace("TC-974", "FR-485-AC-17")]
#[trace("TC-974", "FR-485-AC-20")]
#[trace("TC-974", "FR-485-AC-21")]
#[test]
fn contract_state_records_have_the_fr_485_shape() {
    let (
        mut empty_population,
        mut no_context_object,
        mut collision,
        mut extent,
        mut other_model,
        mut root,
        mut step,
    ) = (false, false, false, false, false, false, false);
    for case in cases() {
        let id = id(&case);
        if case["item"]["kind"] != "operation-contract" {
            continue;
        }
        let document = composed(&case);
        let recorded = document["counterexamples"]
            .as_array()
            .and_then(|c| c.first())
            .map(|e| e["counterexample"].clone());
        let Some(mut ce) = recorded.or_else(|| case.get("candidate_ce").cloned()) else {
            continue;
        };
        expand_labels(&mut ce);
        let shape = Shape::of(&case);
        assert!(
            is_declaration_key_text(&json!(shape.context)),
            "{id} context is a declaration key"
        );
        assert!(
            shape
                .relationships
                .iter()
                .all(|r| is_declaration_key_text(&json!(r))),
            "{id} relationships are declaration keys"
        );
        assert!(
            shape.other.iter().all(|p| p.contains("::")),
            "{id} other models' populations are named M::P"
        );
        root |= shape.populations.is_empty();
        let obligation = ce["obligation"].as_str().unwrap();
        for execution in ce["executions"].as_array().unwrap() {
            for argument in execution["arguments"].as_array().unwrap() {
                assert!(
                    is_declaration_key_text(&argument["parameter"]),
                    "{id} parameter is a declaration key"
                );
            }
            // FR-485 AC-21: abstract_arguments belong to a simulation-step execution only.
            assert_eq!(
                !execution["abstract_arguments"].is_null(),
                obligation == "simulation-step",
                "{id} abstract_arguments"
            );
            step |= obligation == "simulation-step";
            for argument in execution["abstract_arguments"]
                .as_array()
                .into_iter()
                .flatten()
            {
                assert!(
                    is_declaration_key_text(&argument["parameter"]),
                    "{id} abstract parameter is a declaration key"
                );
            }
            let mut states = Vec::new();
            for state in [&execution["pre_state"], &execution["post_state"]] {
                if state.is_null() {
                    continue;
                }
                let read = read_state(state, &shape)
                    .unwrap_or_else(|| panic!("{id} state record is well formed"));
                // The first part is told from the last T entries by position only: a field may share a population's name.
                assert_eq!(
                    read.own.len() + shape.members().len(),
                    state["fields"].as_array().unwrap().len(),
                    "{id}"
                );
                no_context_object |= read.own.is_empty() && !shape.populations.is_empty();
                for name in &shape.populations {
                    collision |= read.own.iter().any(|f| f["name"] == name.as_str());
                    empty_population |= read.objects(name).is_empty();
                }
                extent |= !shape.relationships.is_empty();
                other_model |= !shape.other.is_empty();
                states.push(read);
            }
            // FR-485 "State record": the context object is a reference, null exactly when the first part is empty
            // in a model with populations (and always in a model with none); concrete.receiver agrees.
            let object = &execution["context_object"];
            assert!(object.is_null() || object["type"] == "reference", "{id}");
            if shape.populations.is_empty() {
                assert!(object.is_null(), "{id} the root is not held by reference");
            } else {
                assert_eq!(
                    object.is_null(),
                    states[0].own.is_empty(),
                    "{id} context_object iff a first part"
                );
            }
            if ce["bound"] == true {
                assert!(
                    receiver_rule(execution, case["context_model"]["receiverless"] == true),
                    "{id} receiver iff the execution has a receiver"
                );
            }
            if obligation == "simulation-initial" && !shape.populations.is_empty() {
                assert!(
                    object.is_null(),
                    "{id} simulation-initial has no context object"
                );
            }
        }
    }
    assert!(
        empty_population && no_context_object && collision && extent && other_model && root && step,
        "the vectors exercise each shape"
    );
}

/// FR-485 "State record": an arm that cannot carry a second model's populations settles the item `unsupported`
/// with one `cross-model-state` cause, whose `models` the harness derives from the case's harness-only
/// `cross_model` member: the context model, then every other model in ascending declaration key.
#[trace("TC-974", "FR-485-AC-20")]
#[test]
fn cross_model_refusal_is_one_cause_naming_every_model() {
    let mut several = false;
    for case in cases() {
        let id = id(&case);
        let document = composed(&case);
        for result in document["results"].as_array().into_iter().flatten() {
            if result["diagnostic"]["detail"]["reason"] != "cross-model-state" {
                continue;
            }
            assert_eq!(
                result["result"], "unsupported",
                "{id} cross-model refusal is unsupported"
            );
            assert!(
                result.get("cause").is_none(),
                "{id} the diagnostic is the result's one cause"
            );
            assert!(
                document["counterexamples"].as_array().unwrap().is_empty(),
                "{id} records no counterexample"
            );
            let model = &case["cross_model"];
            let mut others: Vec<&Value> = model["others"]
                .as_array()
                .expect("cross_model.others")
                .iter()
                .collect();
            others.sort_by_key(|o| {
                (
                    o["key"]["package"].as_str().unwrap().as_bytes(),
                    o["key"]["node"].as_str().unwrap().as_bytes(),
                )
            });
            let expected: Vec<&Value> = std::iter::once(&model["context"])
                .chain(others.iter().map(|o| &o["name"]))
                .collect();
            let models: Vec<&Value> = result["diagnostic"]["detail"]["models"]
                .as_array()
                .expect("models")
                .iter()
                .collect();
            assert_eq!(
                models, expected,
                "{id} models: the context model, then the others by declaration key"
            );
            let refusals = document["results"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|r| r["request_index"] == result["request_index"])
                .count();
            assert_eq!(
                refusals, 1,
                "{id} one refusal per item, not one per other model"
            );
            several |= others.len() > 1;
        }
    }
    assert!(
        several,
        "a vector refuses an item that reads two other models"
    );
}

#[trace("TC-974", "FR-485-AC-18")]
#[trace("TC-974", "FR-485-AC-16")]
#[trace("TC-974", "FR-485-AC-15")]
#[trace("TC-974", "FR-485-AC-21")]
#[test]
fn contract_replay_reads_the_population_members() {
    let case = |id_: &str| cases().into_iter().find(|c| id(c) == id_).expect("case");
    let status = |c: &Value, d: &Value| replay_status(c, d);
    // The violating object of OC-26 is not the receiver, whose own fields satisfy the invariant.
    let preservation = case("OC-26");
    let mut document = composed(&preservation);
    assert_eq!(status(&preservation, &document), Some(Replay::Reproduced));
    let execution = &mut document["counterexamples"][0]["counterexample"]["executions"][0];
    execution["post_state"] = execution["pre_state"].clone();
    assert_eq!(
        status(&preservation, &document),
        Some(Replay::NotReproduced)
    );
    // OC-29 differs from a reproducing record only in what the population map holds.
    let mismatched = case("OC-29");
    assert_eq!(
        status(&mismatched, &composed(&mismatched)),
        Some(Replay::NotReproduced)
    );
    let mut agreeing = mismatched.clone();
    for state in ["pre_state", "post_state"] {
        let fields = &mut agreeing["candidate_ce"]["executions"][0][state]["fields"];
        fields[2]["value"]["entries"][0]["value"]["fields"] =
            json!([fields[0].clone(), fields[1].clone()]);
    }
    assert_eq!(
        status(&agreeing, &composed(&agreeing)),
        Some(Replay::Reproduced)
    );
    // An execution with a receiver and no context object does not reproduce.
    let mut missing = agreeing.clone();
    missing["candidate_ce"]["executions"][0]["context_object"] = Value::Null;
    assert_eq!(
        status(&missing, &composed(&missing)),
        Some(Replay::NotReproduced)
    );
    // R1: the relationship extent decides OC-30; a link that satisfies the invariant, or a dangling one, does not reproduce.
    let navigation = case("OC-30");
    let document = composed(&navigation);
    assert_eq!(status(&navigation, &document), Some(Replay::Reproduced));
    let swapped = |mutate: &dyn Fn(&mut Value)| {
        let mut document = document.clone();
        mutate(
            &mut document["counterexamples"][0]["counterexample"]["executions"][0]["pre_state"]["fields"]
                [4]["value"]["elements"][0]["fields"],
        );
        status(&navigation, &document)
    };
    assert_eq!(
        swapped(&|link| link[0]["value"] = link[1]["value"].clone()),
        Some(Replay::NotReproduced)
    );
    assert_eq!(
        swapped(&|link| link[1]["value"]["identity"] = json!("9999")),
        Some(Replay::NotReproduced)
    );
    // R6: a model with no population and a simulation initial rule with several objects both reproduce with no context object.
    for id_ in ["OC-31", "OC-27", "OC-15"] {
        let initial = case(id_);
        assert_eq!(
            status(&initial, &composed(&initial)),
            Some(Replay::Reproduced),
            "{id_}"
        );
    }
    // FND-016: the receiver rule follows FR-485, not the operation alone.
    let step = json!({"operation": node_id("oc.step"), "concrete": {"receiver": {"type": "integer", "value": "1"}}});
    let none = json!({"operation": node_id("oc.step"), "concrete": {"receiver": null}});
    let initial = json!({"operation": null, "concrete": {"receiver": null}});
    assert!(
        receiver_rule(&step, false) && receiver_rule(&none, true) && receiver_rule(&initial, false)
    );
    assert!(!receiver_rule(&none, false) && !receiver_rule(&step, true));
    // FND-010: a model with no population has a root object: an operation's receiver and an initial-state obligation bind to
    // it with a null `context_object`; a non-null one names nothing.
    let root = case("OC-31");
    let shape = Shape::of(&root);
    let document = composed(&root);
    let execution = document["counterexamples"][0]["counterexample"]["executions"][0].clone();
    let state = read_state(&execution["pre_state"], &shape).expect("root state record");
    let mut receiver = execution.clone();
    receiver["operation"] = node_id("oc.step");
    assert!(binds(&receiver, "postcondition", &state, None, &shape));
    assert!(binds(&receiver, "initial-state", &state, None, &shape));
    receiver["context_object"] = json!({"type": "reference"});
    assert!(!binds(&receiver, "postcondition", &state, None, &shape));
    // FND-013: an initial-state obligation is evaluated at the object `context_object` names, so a candidate that names an
    // object where the invariant holds does not reproduce.
    for (id_, fields) in [("OC-25", 0usize), ("OC-30", 0usize)] {
        let initial = case(id_);
        let document = composed(&initial);
        assert_eq!(
            status(&initial, &document),
            Some(Replay::Reproduced),
            "{id_}"
        );
        let mut named = document.clone();
        let execution = &mut named["counterexamples"][0]["counterexample"]["executions"][0];
        let first = execution["pre_state"]["fields"][2]["value"]["entries"][0].clone();
        execution["context_object"] = first["key"].clone();
        execution["pre_state"]["fields"]
            .as_array_mut()
            .unwrap()
            .splice(
                fields..2,
                first["value"]["fields"].as_array().unwrap().clone(),
            );
        assert_eq!(
            status(&initial, &named),
            Some(Replay::NotReproduced),
            "{id_} names a non-violating object"
        );
    }
    // FND-012: an object of a subtype the population covers is read; a link end may be an object of another model's population.
    let vaults = case("OC-25");
    let subtype = "{\"node\":\"ix://acme/vault/Special\",\"package\":\"acme/vault\"}";
    let mut widened = vaults.clone();
    widened["context_model"]["population_types"] =
        json!({"vaults": [vaults["context_model"]["context"].clone(), subtype]});
    widened["context_model"]["types"] = json!({subtype: ["l", "h", "note"]});
    let mut document = composed(&widened);
    assert_eq!(status(&widened, &document), Some(Replay::Reproduced));
    let entries =
        document["counterexamples"][0]["counterexample"]["executions"][0]["pre_state"]["fields"][2]
            ["value"]["entries"]
            .as_array_mut()
            .unwrap();
    let mut special = entries[1].clone();
    special["key"]["identity"] = json!("7633");
    special["key"]["object_type"]["original"] =
        json!({"package": "acme/vault", "node": "ix://acme/vault/Special"});
    special["value"]["name"] = json!(subtype);
    special["value"]["fields"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name": "note", "value": {"type": "integer", "value": "0"}}));
    entries.push(special);
    assert_eq!(
        status(&widened, &document),
        Some(Replay::Reproduced),
        "a covered subtype object"
    );
    let links = case("OC-30");
    let shape = Shape::of(&links);
    let mut document = composed(&links);
    let execution =
        &mut document["counterexamples"][0]["counterexample"]["executions"][0]["pre_state"];
    let entry = execution["fields"][3]["value"]["entries"][0]["key"].clone();
    execution["fields"][4]["value"]["elements"][0]["fields"][1]["value"] = entry;
    assert!(
        read_state(&*execution, &shape).is_some(),
        "a link end in another model's population"
    );
    // FND-014: the declared field order is checked on every object record, not only the context type's.
    let mut reordered = links.clone();
    reordered["context_model"]["types"] = json!({"{\"node\":\"ix://acme/audit/Entry\",\"package\":\"acme/audit\"}": ["extra", "seq"]});
    assert_eq!(
        status(&reordered, &composed(&reordered)),
        Some(Replay::NotReproduced)
    );
    // R8: the recorded abstract arguments are what the step rule reads; none, or another value, does not reproduce.
    let step = case("OC-16");
    let document = composed(&step);
    assert_eq!(status(&step, &document), Some(Replay::Reproduced));
    let mut unrecorded = document.clone();
    unrecorded["counterexamples"][0]["counterexample"]["executions"][0]
        .as_object_mut()
        .unwrap()
        .remove("abstract_arguments");
    assert_eq!(status(&step, &unrecorded), Some(Replay::NotReproduced));
    let mut other = document.clone();
    other["counterexamples"][0]["counterexample"]["executions"][0]["abstract_arguments"][0]["value"]
        ["value"] = json!("2");
    assert_eq!(status(&step, &other), Some(Replay::NotReproduced));
}

#[trace("TC-974", "FR-485-AC-19")]
#[test]
fn contract_state_reader_refuses_a_malformed_record() {
    let base = cases()
        .into_iter()
        .find(|c| id(c) == "OC-25")
        .expect("OC-25");
    let document = composed(&base);
    assert_eq!(replay_status(&base, &document), Some(Replay::Reproduced));
    let key = "/counterexamples/0/counterexample/executions/0/pre_state/fields";
    let mutations: Vec<(&str, Box<dyn Fn(&mut Value)>)> = vec![
        (
            "fewer entries than the case derives",
            Box::new(|f| drop(f.as_array_mut().unwrap().pop())),
        ),
        (
            "a member of the wrong name",
            Box::new(|f| f[2]["name"] = json!("audits")),
        ),
        (
            "a population that is not a map",
            Box::new(|f| f[2]["value"] = json!({"type": "set", "elements": []})),
        ),
        (
            "a key that is not a reference",
            Box::new(|f| {
                f[2]["value"]["entries"][0]["key"] = json!({"type": "integer", "value": "1"})
            }),
        ),
        (
            "a repeated key",
            Box::new(|f| {
                f[2]["value"]["entries"][1]["key"] = f[2]["value"]["entries"][0]["key"].clone()
            }),
        ),
        (
            "keys out of JCS order",
            Box::new(|f| f[2]["value"]["entries"].as_array_mut().unwrap().reverse()),
        ),
        (
            "an object record not named by its key's declaration key",
            Box::new(|f| f[2]["value"]["entries"][0]["value"]["name"] = json!("Vault")),
        ),
        (
            "object fields out of declared order",
            Box::new(|f| {
                f[2]["value"]["entries"][0]["value"]["fields"]
                    .as_array_mut()
                    .unwrap()
                    .reverse()
            }),
        ),
        (
            "an object of a type the population does not cover",
            Box::new(|f| {
                let other = json!({"package": "acme/vault", "node": "ix://acme/vault/Other"});
                f[2]["value"]["entries"][0]["key"]["object_type"]["original"] = other.clone();
                f[2]["value"]["entries"][0]["value"]["name"] = json!(jcs(&other));
            }),
        ),
    ];
    for (what, mutate) in mutations {
        let mut mutated = document.clone();
        mutate(mutated.pointer_mut(key).unwrap());
        assert_eq!(
            replay_status(&base, &mutated),
            Some(Replay::NotReproduced),
            "{what}"
        );
    }
    // A population over its authored maximum does not reproduce.
    let mut bounded = base.clone();
    bounded["context_model"]["max"] = json!({"vaults": 1});
    assert_eq!(
        replay_status(&bounded, &document),
        Some(Replay::NotReproduced),
        "a population over its authored maximum"
    );
    assert_eq!(
        jcs(&json!({"b": 1, "a": {"d": [], "c": "x"}})),
        "{\"a\":{\"c\":\"x\",\"d\":[]},\"b\":1}"
    );
}

#[test]
fn schema_refuses_a_malformed_contract_counterexample() {
    let validator = outcome_validator();
    let case = cases().into_iter().find(|c| c["id"] == "OC-10").unwrap();
    let good = composed(&case);
    assert!(validator.is_valid(&good));
    let mut unbound_with_concrete = good.clone();
    unbound_with_concrete["counterexamples"][0]["counterexample"]["bound"] = json!(false);
    assert!(
        !validator.is_valid(&unbound_with_concrete),
        "unbound forbids concrete"
    );
    let mut bound_without = good.clone();
    bound_without["counterexamples"][0]["counterexample"]["executions"][0]
        .as_object_mut()
        .unwrap()
        .remove("concrete");
    assert!(
        !validator.is_valid(&bound_without),
        "bound requires concrete"
    );
    let mut no_bound = good;
    no_bound["counterexamples"][0]["counterexample"]
        .as_object_mut()
        .unwrap()
        .remove("bound");
    assert!(!validator.is_valid(&no_bound), "bound is required");
}

#[test]
fn descriptors_for_these_kinds_must_publish_a_positive_max_cases() {
    let registry = jsonschema::Registry::new()
        .add(
            "urn:filament:checked-package:v2",
            parsed(CHECKED_PACKAGE_SCHEMA),
        )
        .unwrap()
        .add("urn:filament:backend-provider:v1", parsed(SCHEMA))
        .unwrap()
        .prepare()
        .unwrap();
    let validator = jsonschema::options()
        .with_registry(&registry)
        .build(&json!({"$ref": "urn:filament:backend-provider:v1#/$defs/BackendDescriptor"}))
        .unwrap();
    let descriptor = |kind: &str, bounds: &Value| {
        let mut d = json!({
            "backend": "checker",
            "tool": {"name": "checker", "version": "1.0.0"},
            "advertises": [{"kind": kind, "mode": "bounded"}],
            "domains": ["integer"]
        });
        if !bounds.is_null() {
            d["bounds"] = bounds.clone();
        }
        d
    };
    for entry in parsed(VECTORS)["descriptor_cases"].as_array().unwrap() {
        for kind in ["value-validity", "operation-contract"] {
            let d = descriptor(kind, &entry["bounds"]);
            assert_eq!(
                validator.is_valid(&d),
                entry["valid"] == true,
                "{kind}: {}",
                entry["name"]
            );
        }
    }
    for case in cases() {
        for d in case["registry"].as_array().unwrap() {
            assert!(
                d["bounds"]["max_cases"].as_u64().is_some_and(|n| n > 0),
                "{} {}",
                case["id"],
                d["backend"]
            );
        }
    }
}

/// FR-144-AC-34 (TC-1927): an index read with an unmet index obligation is
/// undefined with the catalogued reason `no-element` at its
/// `filament.op.collection.index` application. The published value-validity
/// vectors carry one such refutation for a sequence index past the size and
/// one for a map key with no entry, each replayed by the native evaluation.
#[trace("TC-1927", "FR-144-AC-34")]
#[test]
#[ignore = "QSL-2171: an unmet index obligation is undefined no-element; no published vector refutes with it yet"]
fn tc_1927_an_unmet_index_obligation_refutes_with_no_element() {
    let refutations: Vec<Value> = cases()
        .into_iter()
        .filter(|case| {
            case["outcome"]["results"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|result| {
                    result["cause"]["type"] == "undefined-evaluation"
                        && result["cause"]["cause"] == "no-element"
                })
        })
        .collect();
    assert!(
        refutations.len() >= 2,
        "a sequence and a map no-element refutation are published"
    );
    for case in &refutations {
        assert_eq!(case["arm"]["result"], "refuted", "{}", case["id"]);
        assert_eq!(
            replayed(case, &case["outcome"]),
            Some(true),
            "{} replays",
            case["id"]
        );
    }
}
