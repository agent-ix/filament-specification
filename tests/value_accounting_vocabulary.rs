// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The published event vocabulary and the diagnostic causes that
//! distinguish stage limits from accounting charges.

use filament_specification::VALUE_ACCOUNTING_STOP_VECTORS;
use ix_trace_rs::trace;
use num_bigint::BigUint;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

const DEFINITION: &str = include_str!("../proposals/filament-v1/definitions/value-accounting.md");
const FR_461: &str = include_str!("../spec/functional/foundation/FR-461-name-the-limit-value-and-setting.md");
const TC_426: &str = include_str!("../spec/test-cases/TC-426-limit-outcomes-name-their-setting.md");

fn ceil_div(numerator: u128, denominator: u128) -> u128 {
    numerator / denominator + u128::from(numerator % denominator != 0)
}

fn multiply_capacity(n: u128, m: u128) -> (u128, u128, u128) {
    let a = n + m + 1;
    let x = n * m;
    let scratch = if n.min(m) < 64 {
        0
    } else {
        4 * (8 * n.max(m) + 512)
    };
    (a, x, 4 * a + scratch)
}

fn power_reference(
    base: &BigUint,
    exponent: u64,
) -> (u64, u128, u128, bool, u128, u128, u128, u128, Vec<String>) {
    if exponent == 0 {
        return (1, 0, 0, false, 0, 0, 0, 0, Vec::new());
    }
    if base == &BigUint::from(0u8) {
        return (1, 0, 0, false, 0, 0, 0, 0, Vec::new());
    }
    if base == &BigUint::from(1u8) {
        return (1, 0, 0, false, 0, 0, 0, 0, Vec::new());
    }

    let b = base.bits();
    let q = b - 1;
    let power_of_two = base.to_bytes_le().iter().map(|byte| byte.count_ones()).sum::<u32>() == 1;
    let integer_bits = if power_of_two {
        q.checked_mul(exponent).and_then(|bits| bits.checked_add(1)).expect("test exponent does not overflow")
    } else {
        let mut precision = 64u64;
        loop {
            let scale = BigUint::from(1u8) << precision as usize;
            let scaled_numerator = base << precision as usize;
            let shift = q as usize;
            let lower_base = &scaled_numerator >> shift;
            let remainder = &scaled_numerator - (&lower_base << shift);
            let upper_base = if remainder == BigUint::from(0u8) {
                lower_base.clone()
            } else {
                &lower_base + 1u8
            };
            let multiply_floor = |left: &BigUint, right: &BigUint| (left * right) >> precision as usize;
            let multiply_ceil = |left: &BigUint, right: &BigUint| {
                let product = left * right;
                let quotient = &product >> precision as usize;
                if (&quotient << precision as usize) == product {
                    quotient
                } else {
                    quotient + 1u8
                }
            };
            let mut result_lower = scale.clone();
            let mut result_upper = scale.clone();
            let mut factor_lower = lower_base;
            let mut factor_upper = upper_base;
            let mut remaining = exponent;
            while remaining != 0 {
                if remaining & 1 == 1 {
                    result_lower = multiply_floor(&result_lower, &factor_lower);
                    result_upper = multiply_ceil(&result_upper, &factor_upper);
                }
                remaining >>= 1;
                if remaining != 0 {
                    factor_lower = multiply_floor(&factor_lower, &factor_lower);
                    factor_upper = multiply_ceil(&factor_upper, &factor_upper);
                }
            }
            if result_lower.bits() == result_upper.bits() {
                let h = result_lower.bits();
                break q * exponent + h - precision;
            }
            precision = precision.checked_mul(2).expect("test precision does not overflow");
        }
    };

    let mut updates = 0u128;
    let mut total_capacity = 0u128;
    let mut steps = Vec::new();
    let mut k = 1u128;
    let top = 63 - exponent.leading_zeros() as usize;
    for bit in (0..top).rev() {
        let n = ceil_div(k * b as u128, 32).max(1);
        steps.push((n, n));
        let (a, x, c) = multiply_capacity(n, n);
        updates += 2 * a + x;
        total_capacity += c;
        k *= 2;
        if (exponent >> bit) & 1 == 1 {
            let n = ceil_div(k * b as u128, 32).max(1);
            let m = ceil_div(b as u128, 32).max(1);
            steps.push((n, m));
            let (a, x, c) = multiply_capacity(n, m);
            updates += 2 * a + x;
            total_capacity += c;
            k += 1;
        }
    }
    let bulk = updates > 256 || total_capacity > 512;
    let mut capacity_grant_events = 0u128;
    let mut compute_grant_events = 0u128;
    let mut grant_event_order = Vec::new();
    let work = if bulk {
        steps.iter().map(|(n, m)| {
            let (a, x, c) = multiply_capacity(*n, *m);
            capacity_grant_events += 1;
            compute_grant_events += 2 * ceil_div(a, 256) + ceil_div(x, 256);
            grant_event_order.push("bulk.capacity-grant".to_owned());
            for _ in 0..ceil_div(a, 256) {
                grant_event_order.push("bulk.compute-grant:initialization".to_owned());
            }
            for _ in 0..ceil_div(x, 256) {
                grant_event_order.push("bulk.compute-grant:cross-product".to_owned());
            }
            for _ in 0..ceil_div(a, 256) {
                grant_event_order.push("bulk.compute-grant:finish".to_owned());
            }
            ceil_div(c, 512) + ceil_div(a, 256) + ceil_div(x, 256) + ceil_div(a, 256)
        }).sum()
    } else {
        0
    };
    let grant_events = capacity_grant_events + compute_grant_events;
    (
        integer_bits,
        updates,
        total_capacity,
        bulk,
        work,
        grant_events,
        capacity_grant_events,
        compute_grant_events,
        grant_event_order,
    )
}

#[trace("TC-233", "FR-272-AC-10")]
#[test]
fn tc_233_stage_limits_keep_distinct_output_and_storage_causes() {
    const REQUIREMENT: &str =
        include_str!("../spec/objects/foundation/FR-272-typed-diagnostic-cause.md");
    let expected = [
        "diagnostic-count-exceeded",
        "edge-count-exceeded",
        "input-bytes-exceeded",
        "logical-storage-exceeded",
        "node-count-exceeded",
        "occurrence-count-exceeded",
        "output-bytes-exceeded",
        "rational-bits-exceeded",
        "token-count-exceeded",
        "work-budget-exceeded",
    ];
    let criterion = REQUIREMENT
        .lines()
        .find(|line| line.starts_with("| FR-272-AC-10 |"))
        .expect("stage-limit criterion");
    let mut listed: Vec<_> = criterion
        .split_once("list exactly ")
        .unwrap()
        .1
        .split_once(" and name ")
        .unwrap()
        .0
        .split('`')
        .skip(1)
        .step_by(2)
        .collect();
    listed.sort_unstable();
    assert_eq!(listed, expected);

    // The definition starts its payload after a semicolon, FR-272 in a
    // separate column. Mentions in examples cannot supply a missing cause.
    for text in [filament_specification::NATIVE_DIAGNOSTICS, REQUIREMENT] {
        let row = |code: &str| {
            let prefix = format!("| `{code}` |");
            let mut rows = text.lines().filter_map(|line| line.strip_prefix(&prefix));
            let row = rows.next().unwrap_or_else(|| panic!("missing {code}"));
            assert!(rows.next().is_none(), "duplicate {code}");
            row.split_once([';', '|']).expect("cause and payload")
        };
        let (causes, payload) = row("stage_limit_exceeded");
        let mut actual: Vec<_> = causes.split('`').skip(1).step_by(2).collect();
        actual.sort_unstable();
        assert_eq!(actual, expected);
        assert_eq!(row("duplicate_selection").0.trim(), "`duplicate-identity`");
        for field in ["kind", "bound", "actual", "setting"] {
            assert!(payload.contains(&format!("`{field}`:")), "missing {field}");
        }
        for (cause, setting) in [
            ("output-bytes-exceeded", "emit.output_bytes"),
            ("logical-storage-exceeded", "emit.use_location_storage"),
            ("logical-storage-exceeded", "i2.native_join_storage"),
            ("work-budget-exceeded", "emit.use_location_work_units"),
        ] {
            assert!(
                payload.contains(&format!("`{cause}` for `{setting}`")),
                "{setting}"
            );
        }
    }
}

#[trace("TC-233", "FR-272-AC-19")]
#[test]
fn tc_233_charge_stage_triples_keep_their_own_limits_type_and_contract() {
    let vectors: Value = serde_json::from_slice(
        filament_specification::published_file(
            "proposals/filament-v1/definitions/value-accounting-stage-vectors.json",
        )
        .expect("published charge-stage vector"),
    )
    .expect("charge-stage JSON");
    let rows = vectors.as_array().expect("charge-stage rows");
    assert_eq!(rows.len(), 3, "every limits type has exactly one row");
    let actual: BTreeSet<_> = rows
        .iter()
        .map(|row| {
            assert_eq!(row.as_object().expect("stage row").len(), 3);
            (
                row["limits_type"].as_str().expect("limits type"),
                row["stage"].as_str().expect("charge stage"),
                row["accounting_contract"]
                    .as_str()
                    .expect("accounting contract"),
            )
        })
        .collect();
    let expected = BTreeSet::from([
        (
            "ScalarLimits",
            "value-evaluation",
            "filament.value.accounting/v2",
        ),
        (
            "ModelNormalizationLimits",
            "model-normalization",
            "ModelNormalizationLimits",
        ),
        (
            "PopulationAdmissionLimits",
            "population-admission",
            "PopulationAdmissionLimits",
        ),
    ]);
    assert_eq!(
        actual, expected,
        "missing, duplicated or swapped associations refuse qualification"
    );

    let requirement = include_str!("../spec/objects/foundation/FR-272-typed-diagnostic-cause.md");
    for text in [filament_specification::NATIVE_DIAGNOSTICS, requirement] {
        let row = text
            .lines()
            .find(|line| line.starts_with("| `resource_exhausted` |"))
            .expect("the resource-exhausted row");
        for (limits, stage, _) in &actual {
            assert!(
                row.contains(&format!("`{stage}` for every `{limits}` counter")),
                "{limits}: the row associates its own stage"
            );
        }
        assert!(row.contains(
            "`ScalarLimits` counter with accounting contract `filament.value.accounting/v2`"
        ));
        assert!(row.contains("independent of the diagnostic's FR-273 producer stage"));
        let cancelled = text
            .lines()
            .find(|line| line.starts_with("| `cancelled` |"))
            .expect("the cancellation row");
        assert!(cancelled.contains("as for `resource_exhausted`"));
    }
    let definition = DEFINITION.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(definition.contains("label of every `ScalarLimits` charge SHALL be `value-evaluation`, and its accounting contract SHALL be `filament.value.accounting/v2`"));
    for (limits, stage, _) in &actual {
        if *limits != "ScalarLimits" {
            assert!(definition.contains(&format!(
                "label of every `{limits}` charge SHALL be `{stage}`"
            )));
        }
    }
    assert!(definition.contains("independent of the diagnostic's observing producer stage"));
    let criterion = requirement
        .lines()
        .find(|line| line.starts_with("| FR-272-AC-19 |"))
        .expect("charge-stage criterion");
    for (limits, stage, _) in actual {
        assert!(criterion.contains(&format!("`{stage}` for every `{limits}` counter")));
    }
}

#[trace("TC-2131")]
#[test]
fn tc_2131_continuation_envelope_is_preflight_and_has_no_new_debit() {
    let nfr = include_str!("../spec/non-functional/NFR-130-bound-saved-execution-continuations.md");
    let tc = include_str!("../spec/test-cases/TC-2131-bound-saved-execution-continuations.md");
    let normalize = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let nfr = normalize(nfr);
    let tc = normalize(tc);
    for required in [
        "32 bytes per admitted live occurrence",
        "256 bytes per live frame",
        "out-of-line backing",
        "before plan selection",
        "128 are reserved",
    ] {
        assert!(nfr.contains(required), "NFR-130 declares {required}");
    }
    for required in [
        "32 bytes per admitted live occurrence",
        "256 bytes per live frame",
        "out-of-line backing",
        "before plan selection",
        "its admitted occurrence/span/bulk capacity",
        "No new debit or public byte-limit stop",
    ] {
        assert!(tc.contains(required), "TC-2131 exercises {required}");
    }
    assert!(
        nfr.contains("type: constrains") && tc.contains("type: verifies"),
        "the requirement constrains the test; the test verifies the requirement"
    );
}

#[trace(
    "TC-278",
    "FR-461-AC-18",
    "FR-461-AC-19",
    "FR-323-AC-56",
    "FR-323-AC-57",
    "TC-426"
)]
#[test]
fn v2_accounting_vectors_preserve_counter_identity_and_stop_boundaries() {
    let definition = filament_specification::published_file(
        "proposals/filament-v1/definitions/value-accounting.md",
    )
    .expect("published v2 accounting definition");
    let definition = std::str::from_utf8(definition).expect("UTF-8 definition");
    let normalized_definition = definition.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(definition.contains("Definition identity: `filament.value.accounting/v2`."));
    assert!(definition.contains("Consumers do not select or infer a policy"));
    let call_row = definition
        .lines()
        .find(|line| line.starts_with("| `evaluation.call` |"))
        .expect("evaluation.call event row");
    assert!(
        call_row.contains("Before binding arguments at each reached checked pure-function call."),
        "evaluation.call is granted before argument binding"
    );
    assert!(!call_row.contains("After binding"));

    let vectors: Value = serde_json::from_slice(
        filament_specification::published_file(
            "proposals/filament-v1/definitions/value-accounting-stop-vectors.json",
        )
        .expect("published v2 accounting vectors"),
    )
    .expect("v2 stop-vector JSON");
    assert_eq!(
        vectors["version"],
        "filament.value.accounting-stop-vectors/v3"
    );
    assert_eq!(vectors["definition"], "filament.value.accounting/v2");
    let power = &vectors["integer_power"];
    assert!(definition.contains("power_product_bits(x,e)"));
    for formula in [
        "for `e>0`, it returns one bit for `x=0` and `x=1`",
        "For `x=2^q`, it returns checked `q*e+1`",
        "precision `P=64`",
        "initialize `L=floor(m*2^P)` and `U=ceil(m*2^P)`",
        "double P and refine the bounds",
        "returns `SizeOverflow` before work or allocation",
        "ceil(k*b/32)",
        "`A=n+m+1`, `X=n*m`",
        "`C=4A+T` bytes",
        "`T=0` when `min(n,m)<64`",
        "`T=4*(8*max(n,m)+512)` bytes",
        "updates are at most 256 and capacity is at most 512 bytes",
        "count this capacity grant once",
        "`ceil(C/512)` W",
        "`ceil(A/256)` W",
        "`ceil(X/256)` W",
        "do not separately charge `ceil(sum(C)/512)`",
        "bounded integer domain",
        "before retention",
    ] {
        assert!(normalized_definition.contains(formula), "power formula includes {formula}");
    }
    // Capacity is charged once per multiplication step, never again in aggregate.
    assert_eq!(normalized_definition.matches("ceil(sum(C)/512)").count(), 1);
    assert!(normalized_definition.contains("do not separately charge `ceil(sum(C)/512)`"));
    assert_eq!(power["status"], "ratified");
    assert_eq!(power["ratified_by"], "STD-794 (FSpec PR #1126)");
    assert!(power["contract"]
        .as_str()
        .unwrap()
        .contains("ratified in STD-794"));
    assert!(!power.to_string().contains("provisional"));
    assert_eq!(power["post_value"]["optional_S"]["counter"], "value_occurrences");
    assert_eq!(power["post_value"]["optional_S"]["attempted"], "3");
    assert_eq!(power["post_value"]["result_retention_R"], "1");
    assert_eq!(power["post_value"]["result_retention_W"], "0");
    assert_eq!(
        vectors["independence"],
        "Hand-derived from the normative event schedule; expected prefixes are not generated by an implementation under test."
    );
    let expected_counters = [
        "integer_bits",
        "decimal_digits",
        "scale_expansion",
        "text_input_bytes",
        "text_scalars",
        "normalized_scalars",
        "unit_edges",
        "value_occurrences",
        "work_units",
        "result_units",
        "projection_bytes",
    ];
    let order = normalized_definition
        .split_once("In field order:")
        .expect("ScalarLimits field order")
        .1
        .split_once("There is no field-level default:")
        .expect("end of ScalarLimits field-order statement")
        .0;
    let observed_order: Vec<_> = order.split('`').skip(1).step_by(2).collect();
    assert_eq!(observed_order, expected_counters);
    assert!(normalized_definition.contains(
        "A simultaneous multi-counter grant checks counters in the field order above and reports the first unavailable counter."
    ));

    let power_section = normalized_definition
        .split_once("### Integer power")
        .expect("integer-power accounting rule")
        .1
        .split_once("### Composite preparation (provisional)")
        .expect("end of integer-power rule")
        .0;
    assert!(!power_section.contains("provisional"));
    assert!(power_section.contains(
        "This is the normative integer-power schedule, ratified in STD-794 (FSpec PR #1126)."
    ));
    assert!(power_section.contains(
        "The operation is ordinary only when updates are at most 256 and capacity is at most 512 bytes."
    ));
    assert!(power_section.contains(
        "For each multiplication step, its `MultiplyCapacity` phase is exactly one `bulk.capacity-grant`, costing `ceil(C/512)` W; count this capacity grant once."
    ));
    assert!(power_section.contains(
        "The operation's total W is the sum of these per-step capacity and compute phases; do not separately charge `ceil(sum(C)/512)`."
    ));
    assert!(power_section.contains(
        "A result-domain membership check applies only when the caller supplies a bounded integer domain and the computed value must be checked against it. That optional check runs after the value exists and before retention; it raises S to three value occurrences."
    ));
    assert_eq!(power_section.matches("updates are at most 256").count(), 1);
    assert_eq!(power_section.matches("The operation's total W is").count(), 1);
    assert_eq!(power_section.matches("ceil(sum(C)/512)").count(), 1);
    let limits = vectors["limits"].as_object().expect("complete v2 limits");
    assert_eq!(limits.len(), expected_counters.len());
    for counter in expected_counters {
        assert_eq!(limits[counter], "18446744073709551615", "{counter}");
    }
    let rows = vectors["vectors"].as_array().expect("v2 vector rows");
    let ids: BTreeSet<_> = rows
        .iter()
        .map(|row| row["id"].as_str().expect("vector id"))
        .collect();
    assert_eq!(
        ids,
        BTreeSet::from([
            "V2-OLD-FORMAT-UNKNOWN",
            "V2-CANCEL-PENDING",
            "V2-EXACT-FIT",
            "V2-OVERFLOW",
            "V2-SIMULTANEOUS-DENIAL",
            "V2-ZERO",
        ])
    );
    for row in rows {
        if row["id"] != "V2-OLD-FORMAT-UNKNOWN" {
            assert_eq!(row["identity"], "filament.value.accounting/v2");
        }
        match row["id"].as_str().expect("vector id") {
            "V2-ZERO" | "V2-OVERFLOW" | "V2-SIMULTANEOUS-DENIAL" | "V2-CANCEL-PENDING" => {
                let stop = row["expected"]["stop"]
                    .as_object()
                    .expect("closed stop object");
                assert_eq!(stop["accounting_identity"], "filament.value.accounting/v2");
                let event = stop["event"].as_object().expect("event descriptor");
                assert_eq!(event.len(), 4, "event has kind, ordinals and one location");
                assert!(event.contains_key("location") ^ event.contains_key("route_position"));
                assert!(event["ordinal"].as_str().is_some());
                assert!(event["kind_ordinal"].as_str().is_some());
                let snapshot = stop["paid_snapshot"].as_object().expect("paid snapshot");
                assert_eq!(snapshot.len(), expected_counters.len());
                for counter in expected_counters {
                    assert!(snapshot[counter].as_str().is_some(), "{counter}");
                }
                match stop["cause"].as_str().expect("stop cause") {
                    "limit-denied" => {
                        for member in [
                            "counter",
                            "configured_bound",
                            "setting",
                            "consumed",
                            "next_charge",
                            "attempted",
                        ] {
                            assert!(stop.contains_key(member), "budget stop carries {member}");
                        }
                        assert!(!stop.contains_key("limit"));
                    }
                    "cancelled" => {
                        assert_eq!(stop["limit"], stop["consumed"]);
                        for member in [
                            "counter",
                            "configured_bound",
                            "setting",
                            "next_charge",
                            "attempted",
                        ] {
                            assert!(!stop.contains_key(member), "cancellation omits {member}");
                        }
                    }
                    cause => panic!("unexpected vector stop cause {cause}"),
                }
            }
            "V2-EXACT-FIT" | "V2-OLD-FORMAT-UNKNOWN" => {}
            other => panic!("unexpected v2 vector {other}"),
        }
    }
    let old_format = rows
        .iter()
        .find(|row| row["id"] == "V2-OLD-FORMAT-UNKNOWN")
        .expect("old format vector");
    assert_eq!(old_format["format"], "filament.native-runtime/v1");
    assert_eq!(
        old_format["expected"]["format"],
        "filament.native-runtime/v1"
    );
    let paid_prefix = rows
        .iter()
        .find(|row| row["id"] == "V2-OVERFLOW")
        .expect("paid-prefix denial vector");
    assert_eq!(
        paid_prefix["events"][0],
        json!({"event":"evaluation.call", "location":"/body/call", "delta":{"work_units":"1"}})
    );
    assert_eq!(
        paid_prefix["events"][1],
        json!({"event":"evaluation.collection-visit", "location":"/body/fold/0", "delta":{"work_units":"1"}})
    );
    assert_eq!(paid_prefix["expected"]["stop"]["consumed"], "1");
    assert_eq!(
        paid_prefix["expected"]["stop"]["paid_snapshot"]["work_units"],
        "1"
    );
    assert_eq!(
        paid_prefix["expected"]["stop"]["event"]["ordinal"],
        "1"
    );
    assert_eq!(
        paid_prefix["expected"]["stop"]["event"]["kind"],
        "evaluation.collection-visit"
    );
    assert_eq!(
        paid_prefix["expected"]["stop"]["event"],
        json!({"kind":"evaluation.collection-visit", "ordinal":"1", "kind_ordinal":"0", "location":"/body/fold/0"})
    );
    assert_eq!(
        paid_prefix["expected"]["stop"]["paid_snapshot"],
        json!({
            "integer_bits":"0", "decimal_digits":"0", "scale_expansion":"0",
            "text_input_bytes":"0", "text_scalars":"0", "normalized_scalars":"0",
            "unit_edges":"0", "value_occurrences":"0", "work_units":"1",
            "result_units":"0", "projection_bytes":"0"
        })
    );
    let simultaneous = rows
        .iter()
        .find(|row| row["id"] == "V2-SIMULTANEOUS-DENIAL")
        .expect("simultaneous denial vector");
    assert_eq!(
        simultaneous["expected"]["precedence"],
        "ScalarLimits field order"
    );
    assert_eq!(simultaneous["expected"]["stop"]["counter"], "integer_bits");
    assert_eq!(
        simultaneous["expected"]["stop"]["event"]["kind"],
        "evaluation.span"
    );
    assert_eq!(simultaneous["expected"]["stop"]["consumed"], "0");
    assert_eq!(simultaneous["expected"]["stop"]["next_charge"], "2");
    assert_eq!(
        simultaneous["events"][0],
        json!({"event":"evaluation.span", "location":"/body/integer-multiply", "delta":{"integer_bits":"2", "work_units":"1"}})
    );
    assert_eq!(
        simultaneous["expected"]["stop"]["paid_snapshot"]["work_units"],
        "0"
    );
    let cancelled = rows
        .iter()
        .find(|row| row["id"] == "V2-CANCEL-PENDING")
        .expect("cancellation vector");
    assert_eq!(
        cancelled["expected"]["stop"]["event"]["kind"],
        "evaluation.collection-visit"
    );
    assert_eq!(
        cancelled["expected"]["stop"]["paid_snapshot"]["work_units"],
        "1"
    );
    assert_eq!(cancelled["cancel_after_grant"], "evaluation.call");
    assert_eq!(cancelled["expected"]["stop"]["event"]["ordinal"], "1");
    assert_eq!(cancelled["expected"]["stop"]["event"]["kind_ordinal"], "0");
    assert_eq!(
        cancelled["expected"]["stop"]["event"],
        json!({"kind":"evaluation.collection-visit", "ordinal":"1", "kind_ordinal":"0", "location":"/body/fold/0"})
    );
    assert!(
        !cancelled["expected"]["stop"]
            .as_object()
            .expect("stop object")
            .contains_key("synthetic_debit"),
        "cancellation adds no synthetic debit member"
    );

    let power = vectors["integer_power"]
        .as_object()
        .expect("ratified integer-power cases");
    assert_eq!(power["status"], "ratified");
    assert_eq!(power["ratified_by"], "STD-794 (FSpec PR #1126)");
    assert!(
        power["independence"]
            .as_str()
            .unwrap()
            .contains("hand-derived")
    );
    assert_eq!(
        power["pre_kernel"]["S"],
        json!([
            "integer_bits=power_product_bits(x,e)",
            "value_occurrences=2"
        ])
    );
    assert_eq!(power["pre_kernel"]["work_units"], "0");
    assert!(normalized_definition.contains(
        "The initial S grant is the existing `evaluation.span` at the integer-power body root"
    ));
    assert_eq!(
        power["pre_kernel"]["size_denial_precedes_work_and_allocation"],
        true
    );
    assert_eq!(power["post_value"]["optional_S"]["counter"], "value_occurrences");
    assert_eq!(power["post_value"]["optional_S"]["trigger"], "only when a supplied bounded integer result domain requires membership validation");
    assert_eq!(power["post_value"]["result_retention_R"], "1");
    assert_eq!(power["post_value"]["result_retention_W"], "0");
    assert_eq!(
        power["events"],
        json!([
            "evaluation.span",
            "bulk.capacity-grant",
            "bulk.compute-grant",
            "result-retention"
        ])
    );
    let power_event_table = definition
        .split("## Closed event kinds and order")
        .nth(1)
        .expect("closed event table")
        .split("## ")
        .next()
        .expect("event table body");
    for event in power["events"].as_array().expect("power event kinds") {
        let kind = event.as_str().expect("power event kind");
        assert!(
            power_event_table.contains(&format!("| `{kind}` |")),
            "{kind}"
        );
    }
    let descriptor_phases = normalized_definition
        .split_once("Bulk `phase` is one of")
        .expect("closed bulk descriptor phase list")
        .1
        .split_once("Location's internal encoding")
        .expect("end of closed bulk descriptor phase list")
        .0;
    assert!(descriptor_phases.contains("`CompositeCapacity`"));
    assert!(descriptor_phases.contains("`CompositePrepare`"));
    let composite_schedule = normalized_definition
        .split_once("### Composite preparation (provisional)")
        .expect("provisional composite accounting section")
        .1
        .split_once("## Value-dependent envelopes")
        .expect("end of provisional composite accounting section")
        .0;
    for formula in [
        "provisional pending STD-794 review in this FSpec PR",
        "sole `filament.value.accounting/v2` identity",
        "uses only the existing `evaluation.collection-visit`, `bulk.capacity-grant` and `bulk.compute-grant` event kinds",
        "B=32*n+64",
        "ceil(B/512)",
        "force exactly one `CompositeCapacity` block",
        "C=n+m",
        "`value_occurrences` size gate for the combined census before inspection",
        "ceil(C/256)",
        "comparison_work_bound",
        "U=3*m*S + (3*n + max(m-1,0))*T",
        "ceil(U/256)",
        "before identity/text-byte comparisons or callbacks",
        "First size-gate the combined `value_occurrences` and `unit_edges` census",
        "pregrant its ordered `ceil(census/256)` `CompositePrepare` blocks",
        "Then size-gate scalar bit bounds, charge one `evaluation.collection-visit` per nested `ValueType` node before inspecting it, and pregrant the identity-comparison `U` blocks before identity/text-byte comparisons",
        "32 bytes per task",
        "task_count=2*stored_occurrences",
        "CompositeCapacity` first, then `indicator(C>256)*ceil(C/256)` `CompositePrepare` blocks, then `indicator(U>256)*ceil(U/256)` `CompositePrepare` blocks",
    ] {
        assert!(
            composite_schedule.contains(formula),
            "composite schedule includes {formula}"
        );
    }
    assert!(FR_461.contains("| FR-461-AC-20 |"));
    assert!(FR_461.contains("Test (TC-426 LS-17)"));
    assert!(TC_426.contains("| LS-17 |"));
    assert!(TC_426.contains("FR-461-AC-20"));
    let power_cases = power["cases"].as_array().expect("power cases");
    let power_by_id: BTreeMap<_, _> = power_cases
        .iter()
        .map(|case| (case["id"].as_str().expect("power case id"), case))
        .collect();
    assert_eq!(
        power_by_id.keys().copied().collect::<BTreeSet<_>>(),
        BTreeSet::from([
            "IP-BASE32-E18-ORDINARY",
            "IP-BASE32-E19-BULK",
            "IP-BASE32-E45-LARGE-SIZE",
            "IP-BASE32-E128-PHASES",
            "IP-BASE192-E4-ORDINARY-BOUNDARY",
            "IP-BASE32-E2-BOUNDED-DOMAIN-2-OF-3",
            "IP-BASE0-E5-ZERO-RESULT",
            "IP-BASE30-E19-BULK-BOUNDARY",
            "IP-BASE32-E45-SIZE-DENIAL-BEFORE-WORK",
            "IP-EXPONENT-WIDER-THAN-U64-SIZE-OVERFLOW",
            "IP-BASE32-E128-CANCEL-AT-ENTRY",
        ])
    );
    assert_eq!(power_by_id.len(), 11);
    let case = |id: &str| power_by_id[id];
    let expected = |id: &str| case(id)["expected"].clone();
    for row in power_cases {
        let id = row["id"].as_str().expect("power vector id");
        let exponent_text = row["exponent"].as_str().expect("power exponent");
        let Ok(exponent) = exponent_text.parse::<u64>() else {
            assert_eq!(expected(id)["status"], "SizeOverflow");
            continue;
        };
        let base = row["base"]
            .as_str()
            .expect("power base")
            .parse::<BigUint>()
            .expect("decimal integer base");
        let (
            bits,
            updates,
            _capacity,
            bulk,
            work,
            grant_events,
            capacity_grant_events,
            compute_grant_events,
            grant_event_order,
        ) = power_reference(&base, exponent);
        let result = expected(id);
        if result.get("updates").is_some() {
            assert_eq!(result["updates"], updates.to_string(), "{id} updates");
        }
        if result.get("bulk").is_some() {
            assert_eq!(result["bulk"], bulk, "{id} bulk threshold");
        }
        if result.get("work_units").is_some() {
            assert_eq!(result["work_units"], work.to_string(), "{id} phase grants");
        }
        if result.get("integer_bits").is_some() {
            assert_eq!(result["integer_bits"], bits.to_string(), "{id} result bits");
        }
        if result.get("stop").is_some() && id == "IP-BASE32-E45-SIZE-DENIAL-BEFORE-WORK" {
            assert_eq!(result["stop"]["attempted"], bits.to_string(), "{id} S request");
            assert_eq!(result["stop"]["paid_snapshot"]["work_units"], "0");
        }
        if id == "IP-BASE32-E2-BOUNDED-DOMAIN-2-OF-3" {
            let domain = &row["bounded_result_domain"];
            let value = base.pow(exponent as u32);
            assert!(value >= domain["minimum"].as_str().unwrap().parse().unwrap());
            assert!(value <= domain["maximum"].as_str().unwrap().parse().unwrap());
            assert_eq!(bits, 64);
            assert_eq!(row["events"][0]["event"], "evaluation.span");
            assert_eq!(row["events"][0]["delta"]["integer_bits"], bits.to_string());
            assert_eq!(row["events"][0]["delta"]["value_occurrences"], "2");
            assert_eq!(row["events"][0]["delta"].get("work_units"), None);
            assert_eq!(row["events"][1]["event"], "evaluation.span");
            assert_eq!(row["events"][1]["location"], "/body/integer-power/result-domain");
            assert_eq!(row["events"][1]["delta"]["value_occurrences"], "1");
            assert_eq!(result["optional_S"]["attempted"], "3");
            assert_eq!(result["stop"]["accounting_identity"], "filament.value.accounting/v2");
            assert_eq!(result["stop"]["cause"], "limit-denied");
            assert_eq!(result["stop"]["counter"], "value_occurrences");
            assert_eq!(result["stop"]["configured_bound"], "2");
            assert_eq!(result["stop"]["consumed"], "2");
            assert_eq!(result["stop"]["next_charge"], "1");
            assert_eq!(result["stop"]["attempted"], "3");
            assert_eq!(result["stop"]["event"]["ordinal"], "0");
            assert_eq!(result["stop"]["event"]["kind_ordinal"], "1");
            assert_eq!(result["stop"]["paid_snapshot"]["value_occurrences"], "2");
            assert_eq!(result["stop"]["paid_snapshot"]["integer_bits"], "64");
            assert_eq!(result["stop"]["paid_snapshot"], json!({
                "integer_bits":"64", "decimal_digits":"0", "scale_expansion":"0",
                "text_input_bytes":"0", "text_scalars":"0", "normalized_scalars":"0",
                "unit_edges":"0", "value_occurrences":"2", "work_units":"0",
                "result_units":"0", "projection_bytes":"0"
            }));
            let stop_members: BTreeSet<_> = result["stop"]
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect();
            assert_eq!(stop_members, BTreeSet::from([
                "accounting_identity", "cause", "counter", "configured_bound", "setting",
                "consumed", "next_charge", "attempted", "event", "paid_snapshot"
            ]));
        }
        if id == "IP-BASE32-E128-PHASES" {
            assert!(bulk);
            assert_eq!(work, 55);
            assert_eq!(grant_events, 46);
            assert_eq!(capacity_grant_events, 7);
            assert_eq!(compute_grant_events, 39);
            let (a, x, c) = multiply_capacity(64, 64);
            assert_eq!((a, x, c), (129, 4096, 4612));
            assert_eq!(
                ceil_div(c, 512) + ceil_div(a, 256) + ceil_div(x, 256) + ceil_div(a, 256),
                28
            );
        }
        if id == "IP-BASE32-E45-SIZE-DENIAL-BEFORE-WORK" {
            let stop = &result["stop"];
            // The first S request uses the existing scalar-span event.
            let first_grant = row["events"].as_array().unwrap().first().unwrap();
            assert_eq!(first_grant["event"], "evaluation.span");
            assert_eq!(first_grant["delta"]["integer_bits"], "1440");
            let stop_members: BTreeSet<_> = stop.as_object().unwrap().keys().map(String::as_str).collect();
            assert_eq!(stop_members, BTreeSet::from([
                "accounting_identity", "cause", "counter", "configured_bound", "setting",
                "consumed", "next_charge", "attempted", "event", "paid_snapshot"
            ]));
            assert_eq!(stop["accounting_identity"], "filament.value.accounting/v2");
            assert_eq!(stop["cause"], "limit-denied");
            assert_eq!(stop["counter"], "integer_bits");
            assert_eq!(stop["configured_bound"], "1439");
            assert_eq!(stop["setting"], "accounting.integer_bits");
            assert_eq!(stop["consumed"], "0");
            assert_eq!(stop["next_charge"], "1440");
            assert_eq!(stop["attempted"], "1440");
            assert_eq!(stop["event"], json!({"kind":"evaluation.span", "ordinal":"0", "kind_ordinal":"0", "location":"/body/integer-power"}));
            assert_eq!(stop["paid_snapshot"], json!({
                "integer_bits":"0", "decimal_digits":"0", "scale_expansion":"0",
                "text_input_bytes":"0", "text_scalars":"0", "normalized_scalars":"0",
                "unit_edges":"0", "value_occurrences":"0", "work_units":"0",
                "result_units":"0", "projection_bytes":"0"
            }));
            assert!(!result["allocation_started"].as_bool().unwrap());
            let stop_members: BTreeSet<_> = stop
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect();
            assert_eq!(stop_members, BTreeSet::from([
                "accounting_identity", "cause", "counter", "configured_bound", "setting",
                "consumed", "next_charge", "attempted", "event", "paid_snapshot"
            ]));
        }
        if id == "IP-BASE32-E128-CANCEL-AT-ENTRY" {
            let stop = &result["stop"];
            assert_eq!(row["granted_event_prefix"]["event_count"], grant_events.to_string());
            assert_eq!(row["granted_event_prefix"]["capacity_grant_events"], capacity_grant_events.to_string());
            assert_eq!(row["granted_event_prefix"]["compute_grant_events"], compute_grant_events.to_string());
            assert_eq!(row["granted_event_prefix"]["work_units"], work.to_string());
            assert_eq!(
                row["granted_event_prefix"]["capacity_grant_work_units"],
                (work - compute_grant_events).to_string()
            );
            assert_eq!(row["granted_event_prefix"]["event_order"], "one capacity grant per multiplication, followed by initialization, cross-product, and finish compute-grant blocks");
            assert_eq!(
                &grant_event_order[..4],
                [
                    "bulk.capacity-grant",
                    "bulk.compute-grant:initialization",
                    "bulk.compute-grant:cross-product",
                    "bulk.compute-grant:finish"
                ]
            );
            assert_eq!(grant_event_order.len() as u128, grant_events);
            assert_eq!(stop["accounting_identity"], "filament.value.accounting/v2");
            assert_eq!(stop["cause"], "cancelled");
            assert_eq!(stop["limit"], "55");
            assert_eq!(stop["consumed"], "55");
            // Global ordinals advance by committed W credits, even when a
            // capacity event grants multiple credits in one event record.
            assert_eq!(stop["event"]["ordinal"], (work + 1).to_string());
            assert_eq!(stop["event"], json!({"kind":"evaluation.span", "ordinal":(work + 1).to_string(), "kind_ordinal":"1", "location":"/body/integer-power/kernel"}));
            assert_eq!(stop["paid_snapshot"], json!({
                "integer_bits":bits.to_string(), "decimal_digits":"0", "scale_expansion":"0",
                "text_input_bytes":"0", "text_scalars":"0", "normalized_scalars":"0",
                "unit_edges":"0", "value_occurrences":"2", "work_units":"55",
                "result_units":"0", "projection_bytes":"0"
            }));
            assert_eq!(stop["limit"], stop["consumed"]);
            let stop_members: BTreeSet<_> = stop
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect();
            assert_eq!(stop_members, BTreeSet::from([
                "accounting_identity", "cause", "limit", "consumed", "event", "paid_snapshot"
            ]));
        }
    }
    assert_eq!(case("IP-BASE32-E18-ORDINARY")["base"], "4294967295");
    assert_eq!(case("IP-BASE32-E18-ORDINARY")["exponent"], "18");
    assert_eq!(expected("IP-BASE32-E18-ORDINARY")["updates"], "202");
    assert_eq!(expected("IP-BASE32-E18-ORDINARY")["bulk"], false);
    assert_eq!(expected("IP-BASE32-E18-ORDINARY")["work_units"], "0");
    assert_eq!(case("IP-BASE32-E19-BULK")["exponent"], "19");
    assert_eq!(expected("IP-BASE32-E19-BULK")["updates"], "260");
    assert_eq!(expected("IP-BASE32-E19-BULK")["bulk"], true);
    assert_eq!(expected("IP-BASE32-E19-BULK")["work_units"], "24");
    assert_eq!(expected("IP-BASE32-E45-LARGE-SIZE")["integer_bits"], "1440");
    assert_eq!(expected("IP-BASE32-E45-LARGE-SIZE")["bulk"], true);
    assert_eq!(expected("IP-BASE32-E45-LARGE-SIZE")["work_units"], "33");
    let e128 = expected("IP-BASE32-E128-PHASES");
    assert_eq!(case("IP-BASE32-E128-PHASES")["exponent"], "128");
    assert_eq!(e128["work_units"], "55");
    assert_eq!(
        e128["work_units_basis"],
        "sum of per-step phase grants; each MultiplyCapacity is its single bulk.capacity-grant and is not charged again"
    );
    assert_eq!(e128["multiply_64x64"]["capacity_bytes"], "4612");
    assert_eq!(e128["multiply_64x64"]["capacity_blocks"], "10");
    assert_eq!(e128["multiply_64x64"]["total_phase_work_units"], "28");
    assert_eq!(
        e128["multiply_64x64"]["phase_work_units"],
        json!({"MultiplyCapacity":"10", "MultiplyInitialization":"1", "MultiplyCrossProduct":"16", "MultiplyFinish":"1"})
    );
    assert_eq!(
        expected("IP-BASE192-E4-ORDINARY-BOUNDARY")["updates"],
        "256"
    );
    assert_eq!(
        case("IP-BASE192-E4-ORDINARY-BOUNDARY")["base"],
        "6277101735386680763835789423207666416102355444464034512895"
    );
    assert_eq!(expected("IP-BASE192-E4-ORDINARY-BOUNDARY")["bulk"], false);
    assert_eq!(expected("IP-BASE30-E19-BULK-BOUNDARY")["updates"], "257");
    assert_eq!(expected("IP-BASE30-E19-BULK-BOUNDARY")["bulk"], true);
    assert_eq!(expected("IP-BASE30-E19-BULK-BOUNDARY")["work_units"], "24");
    let denial = expected("IP-BASE32-E45-SIZE-DENIAL-BEFORE-WORK");
    assert_eq!(
        case("IP-BASE32-E45-SIZE-DENIAL-BEFORE-WORK")["exponent"],
        "45"
    );
    assert_eq!(denial["stop"]["attempted"], "1440");
    assert_eq!(denial["work_units_committed"], "0");
    assert_eq!(denial["allocation_started"], false);
    assert_eq!(
        case("IP-EXPONENT-WIDER-THAN-U64-SIZE-OVERFLOW")["exponent"],
        "18446744073709551616"
    );
    assert_eq!(
        expected("IP-EXPONENT-WIDER-THAN-U64-SIZE-OVERFLOW")["status"],
        "SizeOverflow"
    );
    let power_cancel = expected("IP-BASE32-E128-CANCEL-AT-ENTRY");
    assert_eq!(power_cancel["bulk_work_units_already_paid"], "55");
    assert_eq!(power_cancel["paid_work_units_retained"], "55");
    assert_eq!(power_cancel["synthetic_debit"], "0");
    let cancel_stop = power_cancel["stop"].as_object().expect("closed cancellation stop");
    assert_eq!(cancel_stop.keys().map(String::as_str).collect::<BTreeSet<_>>(),
        BTreeSet::from(["accounting_identity", "cause", "limit", "consumed", "event", "paid_snapshot"]));
    assert_eq!(cancel_stop["event"]["kind"], "evaluation.span");
    assert_eq!(e128["cancellation"]["poll_interval_max_primitives"], "256");
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .expect("array")
        .iter()
        .map(|v| v.as_str().expect("string").to_owned())
        .collect()
}

#[test]
#[trace("TC-426", "FR-461-AC-9", "FR-461-AC-10")]
fn stop_vectors_use_only_events_in_the_single_schedule() {
    let vectors: Value = serde_json::from_str(VALUE_ACCOUNTING_STOP_VECTORS).expect("JSON");
    assert_eq!(vectors["definition"], "filament.value.accounting/v2");
    let section = DEFINITION
        .split("## Closed event kinds and order")
        .nth(1)
        .expect("event schedule")
        .split("\n## ")
        .next()
        .expect("event schedule body");
    let declared: BTreeSet<String> = section
        .lines()
        .filter(|line| line.starts_with("| `"))
        .filter_map(|line| line.split('|').nth(1))
        .map(|cell| cell.trim().trim_matches('`').to_owned())
        .collect();
    let vector_events: BTreeSet<String> = vectors["vectors"]
        .as_array()
        .expect("vectors")
        .iter()
        .flat_map(|vector| vector["events"].as_array().into_iter().flatten())
        .map(|event| event["event"].as_str().expect("event").to_owned())
        .collect();
    assert!(!declared.is_empty());
    assert!(!vector_events.is_empty());
    assert!(vector_events.is_subset(&declared));
}

// ---- `limit_kind` vocabulary (FR-461-AC-11) ----

use filament_specification::VALUE_ACCOUNTING_LIMIT_KIND_VECTORS;

/// The `ScalarLimits` counters in the definition's field order.
fn limit_kind_vocabulary(definition: &str) -> Vec<String> {
    let list = definition
        .split_once("In field order:")
        .expect("field order")
        .1
        .split_once(". ")
        .expect("field list terminates")
        .0;
    let mut found = Vec::new();
    for (index, part) in list.split('`').enumerate() {
        if index % 2 == 1 {
            assert!(
                !part.is_empty()
                    && !part.starts_with('_')
                    && !part.ends_with('_')
                    && part.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'),
                "{part:?} is not a counter field name"
            );
            assert!(
                !found.contains(&part.to_owned()),
                "{part:?} is listed twice"
            );
            found.push(part.to_owned());
        }
    }
    assert!(!found.is_empty(), "the field list names counters");
    found
}

/// Every value the definition gives a `limit_kind`, as `limit_kind: <name>`
/// in a code span or as the first-field wording of another limit object's
/// field list.
fn other_limit_kind_values(definition: &str) -> BTreeSet<String> {
    let mut values = BTreeSet::new();
    for chunk in definition.split("limit_kind: ").skip(1) {
        let name: String = chunk
            .chars()
            .take_while(|c| c.is_ascii_lowercase() || *c == '_')
            .collect();
        if !name.is_empty() {
            values.insert(name);
        }
    }
    values
}

fn compare_limit_kinds(published: &[String], definition: &str) -> Result<(), String> {
    if published == limit_kind_vocabulary(definition) {
        Ok(())
    } else {
        Err("published list and Limit object differ".to_owned())
    }
}

#[test]
#[trace("TC-426", "FR-461-AC-11")]
fn published_limit_kind_list_equals_the_limit_object() {
    let vectors: Value = serde_json::from_str(VALUE_ACCOUNTING_LIMIT_KIND_VECTORS).expect("JSON");
    let published = strings(&vectors["limit_kinds"]);
    assert_eq!(compare_limit_kinds(&published, DEFINITION), Ok(()));
    // The count is derived from the definition, never written down.
    let derived = limit_kind_vocabulary(DEFINITION);
    assert!(!derived.is_empty());
    assert_eq!(published.len(), derived.len());
    let unique: BTreeSet<_> = derived.iter().collect();
    assert_eq!(unique.len(), derived.len(), "a counter is named once");
    // Every cumulative or size counter the amount table charges is a kind.
    let kinds: BTreeSet<_> = derived.iter().cloned().collect();
    for required in [
        "work_units",
        "result_units",
        "integer_bits",
        "value_occurrences",
    ] {
        assert!(kinds.contains(required), "{required} is declared");
    }
    assert!(
        vectors.get("count").is_none() && vectors.get("digest").is_none(),
        "no frozen count or digest"
    );
}

#[test]
#[trace("TC-426")]
fn scalar_and_stage_limits_define_units_aggregation_defaults_and_settings() {
    let definition = DEFINITION
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    for text in [
        "the `scalarlimits` object has exactly eleven required fields",
        "native call boundary resolves an omitted caller limit to `u64::max`",
        "a replay wire object must carry all eleven limits",
        "first eight size counters are per-account high-water maxima",
        "`work_units` is the cumulative sum of committed w grants",
        "`result_units` and `projection_bytes` are cumulative retained-resource totals",
        "without wrapping, narrowing, allocation or semantic work",
        "`accounting.<field>` is the only public setting name",
        "`populationadmissionlimits` has the required `population_members`,",
        "its stage label is `population-admission`, and settings are",
        "`modelnormalizationlimits` has the required `declaration_records`,",
        "its stage label is `model-normalization`, and settings are",
    ] {
        assert!(
            definition.contains(text),
            "single accounting contract states: {text}"
        );
    }
}

/// The spellings of `undeclared` the definition contradicts: a declared
/// `ScalarLimits` counter, a `limit_kind` value any limit object of the
/// definition names, or any backticked word of it.
fn undeclared_violations(definition: &str, undeclared: &[String]) -> Vec<String> {
    let declared: BTreeSet<_> = limit_kind_vocabulary(definition).into_iter().collect();
    let elsewhere = other_limit_kind_values(definition);
    let backticked: BTreeSet<_> = definition
        .split('`')
        .enumerate()
        .filter(|(i, _)| i % 2 == 1)
        .map(|(_, w)| w.to_owned())
        .collect();
    undeclared
        .iter()
        .filter(|s| declared.contains(*s) || elsewhere.contains(*s) || backticked.contains(*s))
        .cloned()
        .collect()
}

#[test]
#[trace("TC-426", "FR-461-AC-11")]
fn undeclared_limit_kinds_are_not_in_the_vocabulary() {
    let vectors: Value = serde_json::from_str(VALUE_ACCOUNTING_LIMIT_KIND_VECTORS).expect("JSON");
    let undeclared = strings(&vectors["undeclared"]);
    assert!(!undeclared.is_empty());
    assert!(
        other_limit_kind_values(DEFINITION).is_empty(),
        "the single value-accounting definition declares no second limit vocabulary"
    );
    assert_eq!(
        undeclared_violations(DEFINITION, &undeclared),
        Vec::<String>::new()
    );
}

#[test]
#[trace("TC-426", "FR-461-AC-11")]
fn a_real_counter_in_undeclared_is_detected() {
    let polluted: Vec<String> = ["unit_work", "work_units"].map(str::to_owned).to_vec();
    assert_eq!(
        undeclared_violations(DEFINITION, &polluted),
        ["work_units"].map(str::to_owned)
    );
}

#[test]
#[trace("TC-426", "FR-461-AC-11")]
fn a_one_sided_limit_kind_change_is_detected() {
    let vectors: Value = serde_json::from_str(VALUE_ACCOUNTING_LIMIT_KIND_VECTORS).expect("JSON");
    let published = strings(&vectors["limit_kinds"]);
    assert!(compare_limit_kinds(&published[1..], DEFINITION).is_err());
    let mut added = published.clone();
    added.push("unit_work".to_owned());
    assert!(compare_limit_kinds(&added, DEFINITION).is_err());
    let mut swapped = published.clone();
    swapped.swap(0, 1);
    assert!(compare_limit_kinds(&swapped, DEFINITION).is_err());
    let victim = format!("`{}`", published[3]);
    let edited = DEFINITION.replacen(&victim, "`edited_away`", 1);
    assert_ne!(edited, DEFINITION);
    assert!(compare_limit_kinds(&published, &edited).is_err());
}
