// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Exact arithmetic qualification of TC-2115's finite long-run examples.
//! These checks establish the authored potentials and stationary fractions,
//! not source-model admission, compiler replay or a general scheduler theorem.

use ix_trace_rs::{implements, trace};
use num_integer::Integer;
use std::cmp::Ordering;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Q(i128, i128);

fn q(n: i128, d: i128) -> Q {
    assert!(d > 0);
    let common = n.gcd(&d);
    Q(n / common, d / common)
}

fn rational_json(value: &serde_json::Value) -> Q {
    q(
        value["numerator"].as_str().unwrap().parse().unwrap(),
        value["denominator"].as_str().unwrap().parse().unwrap(),
    )
}

/// Domain-specific qualification for the authored singleton fixtures, using
/// their source action lists rather than a caller-supplied terminal flag.
/// Returns the selected induced action only after coverage and membership.
#[implements("FR-412-AC-48")]
fn singleton_policy_action(
    model: &serde_json::Value,
    policy: &serde_json::Value,
) -> Result<Action, &'static str> {
    let rows = policy.as_array().unwrap();
    if rows.len() != 1 || rows[0]["state"] != model["state"] {
        return Err("malformed-policy");
    }
    let offered = model["actions"].as_array().unwrap();
    let choice = &rows[0]["choice"];
    if offered.is_empty() {
        if *choice != serde_json::json!(["terminal-stutter"]) {
            return Err("malformed-policy");
        }
        return Ok(action(0, &[(0, q(1, 1))]));
    }
    let selected = offered
        .iter()
        .find(|source| source["choice"] == *choice)
        .ok_or("malformed-policy")?;
    let successors = selected["successors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            let state = usize::try_from(row["state"].as_u64().unwrap()).unwrap();
            assert_eq!(state, 0, "authored fixture is a singleton");
            (state, rational_json(&row["probability"]))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        successors.iter().fold(q(0, 1), |sum, (_, p)| sum + *p),
        q(1, 1)
    );
    Ok(Action {
        weight: rational_json(&selected["weight"]),
        successors,
    })
}

#[trace("TC-2115", "FR-412-AC-48")]
#[test]
fn terminal_long_run_singleton_pair_and_enabledness_controls() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!(
        "../proposals/backend-provider-v1/terminal-long-run-vectors.json"
    ))
    .unwrap();
    let pair = &vectors["base"]["components"][0];
    let rho = rational_json(&pair["value"]);
    let gain = rational_json(&pair["gain"]);
    let bias = [rational_json(&pair["bias"][0]["value"])];
    assert_eq!(rho, q(1, 1));
    assert_eq!(gain, q(0, 1));
    assert_eq!(bias, [q(0, 1)]);
    assert_eq!(pair["bias"].as_array().unwrap().len(), 1);
    assert!(pair.get("zero_weight").is_none());
    let mut accepted = 0;
    let mut refused = 0;
    for case in vectors["cases"].as_array().unwrap() {
        let Some(expected) = case["finite_result"].as_str() else {
            continue; // Shape-invalid bodies are covered by the schema test.
        };
        let model = &vectors["models"][case["model"].as_str().unwrap()];
        assert_eq!(pair["bias"][0]["state"], model["state"]);
        let selected = singleton_policy_action(model, &case["policy"]);
        if expected != "accepted" {
            assert_eq!(selected.err(), Some(expected), "{}", case["id"]);
            refused += 1;
            continue;
        }
        let selected = selected.unwrap();
        let predicate = model["predicate"].as_bool().unwrap();
        let next = rhs(&selected, predicate, rho, &bias, false);
        assert_eq!(gain + bias[0], next, "terminal equality");
        match case["optimization"].as_str().unwrap() {
            "minimum" => assert!(gain + bias[0] <= next),
            "maximum" => assert!(gain + bias[0] >= next),
            _ => panic!("fixture must specify an extremum"),
        }
        assert_eq!(selected.weight, q(0, 1));
        // The sole reconstructed action is recurrent with zero weight, so
        // the all-zero main pair reads its unweighted stationary fraction.
        assert_eq!(zero_components(&[vec![selected.clone()]]), vec![vec![0]]);
        assert_eq!(
            deterministic_witness_value(&[vec![selected]], &[predicate], &[(0, 0)], 0),
            rho
        );
        accepted += 1;
    }
    assert_eq!((accepted, refused), (3, 3));
}

impl std::ops::Add for Q {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        q(self.0 * other.1 + other.0 * self.1, self.1 * other.1)
    }
}

impl std::ops::Sub for Q {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        self + q(-other.0, other.1)
    }
}

impl std::ops::Mul for Q {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        q(self.0 * other.0, self.1 * other.1)
    }
}

impl PartialOrd for Q {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some((self.0 * other.1).cmp(&(other.0 * self.1)))
    }
}

#[derive(Clone)]
struct Action {
    weight: Q,
    successors: Vec<(usize, Q)>,
}

fn action(weight: i128, successors: &[(usize, Q)]) -> Action {
    assert_eq!(
        successors.iter().fold(q(0, 1), |sum, (_, p)| sum + *p),
        q(1, 1)
    );
    Action {
        weight: q(weight, 1),
        successors: successors.to_vec(),
    }
}

fn rhs(action: &Action, predicate: bool, rho: Q, bias: &[Q], weighted: bool) -> Q {
    rhs_at(action, predicate, rho, weighted, |state| bias[state])
}

fn rhs_at(
    action: &Action,
    predicate: bool,
    rho: Q,
    weighted: bool,
    bias: impl Fn(usize) -> Q,
) -> Q {
    let weight = if weighted { action.weight } else { q(1, 1) };
    action.successors.iter().fold(
        weight * (q(i128::from(predicate), 1) - rho),
        |sum, (next, probability)| sum + *probability * bias(*next),
    )
}

/// Exhaust all subsets of these small authored examples, retaining exactly
/// maximal strongly connected sets with a zero staying action at every state.
/// This finite qualification calculation does not process source models.
#[implements("FR-412-AC-33", "FR-412-AC-46", "FR-412-AC-47")]
fn zero_components(graph: &[Vec<Action>]) -> Vec<Vec<usize>> {
    let size = graph.len();
    assert!(size <= 5);
    let mut components = Vec::new();
    for mask in 1_u32..(1 << size) {
        let member = |state: usize| mask & (1 << state) != 0;
        let states = (0..size).filter(|state| member(*state)).collect::<Vec<_>>();
        let mut reach = vec![vec![false; size]; size];
        let mut closed = true;
        for &state in &states {
            reach[state][state] = true;
            let mut staying = false;
            for action in &graph[state] {
                if action.weight != q(0, 1)
                    || !action.successors.iter().all(|(next, _)| member(*next))
                {
                    continue;
                }
                staying = true;
                for &(next, probability) in &action.successors {
                    if probability > q(0, 1) {
                        reach[state][next] = true;
                    }
                }
            }
            closed &= staying;
        }
        for via in 0..size {
            for from in 0..size {
                for to in 0..size {
                    reach[from][to] |= reach[from][via] && reach[via][to];
                }
            }
        }
        if closed
            && states
                .iter()
                .all(|from| states.iter().all(|to| reach[*from][*to]))
        {
            components.push(states);
        }
    }
    let all = components.clone();
    components.retain(|states| {
        !all.iter().any(|other| {
            states.len() < other.len() && states.iter().all(|state| other.contains(state))
        })
    });
    components.sort();
    components
}

/// Derive selected-policy bottom classes before testing positive attainment.
#[implements("FR-412-AC-33", "FR-412-AC-47")]
fn positive_recurrence(graph: &[Vec<Action>], policy: &[usize]) -> bool {
    let size = graph.len();
    let mut reach = vec![vec![false; size]; size];
    for state in 0..size {
        reach[state][state] = true;
        for &(next, probability) in &graph[state][policy[state]].successors {
            if probability > q(0, 1) {
                reach[state][next] = true;
            }
        }
    }
    for via in 0..size {
        for from in 0..size {
            for to in 0..size {
                reach[from][to] |= reach[from][via] && reach[via][to];
            }
        }
    }
    (0..size).any(|root| {
        let class = (0..size)
            .filter(|state| reach[root][*state] && reach[*state][root])
            .collect::<Vec<_>>();
        class.iter().all(|state| {
            graph[*state][policy[*state]]
                .successors
                .iter()
                .all(|(next, probability)| *probability == q(0, 1) || class.contains(next))
        }) && class
            .iter()
            .any(|state| graph[*state][policy[*state]].weight > q(0, 1))
    })
}

#[implements("FR-412-AC-33", "FR-412-AC-47")]
fn zero_witness(graph: &[Vec<Action>], witness: &[(usize, usize)]) -> bool {
    let states = witness.iter().map(|(state, _)| *state).collect::<Vec<_>>();
    zero_components(graph).contains(&states)
        && witness.iter().all(|(state, index)| {
            graph[*state].get(*index).is_some_and(|action| {
                action.weight == q(0, 1)
                    && action
                        .successors
                        .iter()
                        .all(|(next, _)| states.contains(next))
            })
        })
}

fn weighted_potential(
    graph: &[Vec<Action>],
    predicate: &[bool],
    rho: Q,
    bias: &[Q],
    policy: &[usize],
    minimum: bool,
) {
    for (state, actions) in graph.iter().enumerate() {
        for (index, action) in actions.iter().enumerate() {
            let next = rhs(action, predicate[state], rho, bias, true);
            assert!(
                if minimum {
                    bias[state] <= next
                } else {
                    bias[state] >= next
                },
                "weighted inequality at {state}: {:?} versus {next:?}",
                bias[state]
            );
            if index == policy[state] {
                assert_eq!(bias[state], next, "weighted equality at {state}");
            }
        }
    }
}

#[implements("FR-412-AC-33", "FR-412-AC-46", "FR-412-AC-47")]
fn zero_potential(
    graph: &[Vec<Action>],
    predicate: &[bool],
    components: &[Vec<usize>],
    rho: Q,
    bias: &[(usize, Q)],
    witness: &[(usize, usize)],
    minimum: bool,
) -> Result<(), &'static str> {
    assert_eq!(zero_components(graph), components);
    let mut expected = components.iter().flatten().copied().collect::<Vec<_>>();
    expected.sort_unstable();
    if bias.iter().map(|(state, _)| *state).collect::<Vec<_>>() != expected {
        return Err("components");
    }
    if !zero_witness(graph, witness) {
        return Err("policy");
    }
    let bias = bias.iter().copied().collect::<BTreeMap<_, _>>();
    let witness_states = witness.iter().map(|(state, _)| *state).collect::<Vec<_>>();
    assert_eq!(
        components
            .iter()
            .filter(|states| **states == witness_states)
            .count(),
        1
    );
    for component in components {
        for &state in component {
            for (index, action) in graph[state].iter().enumerate() {
                let staying = action.weight == q(0, 1)
                    && action
                        .successors
                        .iter()
                        .all(|(next, _)| component.contains(next));
                if !staying {
                    continue;
                }
                let next = rhs_at(action, predicate[state], rho, false, |next| bias[&next]);
                let own = bias[&state];
                assert!(
                    if minimum { own <= next } else { own >= next },
                    "zero inequality at {state}: {:?} versus {next:?}",
                    own
                );
                if witness.contains(&(state, index)) {
                    assert_eq!(own, next, "zero equality at {state}");
                }
            }
        }
    }
    for &(state, index) in witness {
        let action = &graph[state][index];
        assert_eq!(action.weight, q(0, 1));
        assert!(
            action
                .successors
                .iter()
                .all(|(next, _)| witness_states.contains(next))
        );
    }
    Ok(())
}

fn two_loop() -> Vec<Vec<Action>> {
    vec![
        vec![action(0, &[(0, q(1, 1))]), action(1, &[(1, q(1, 1))])],
        vec![action(0, &[(1, q(1, 1))]), action(1, &[(0, q(1, 1))])],
    ]
}

/// The existing witness scheduler fixes a deterministic induced chain. Read
/// its actual recurrent cycle, using the unweighted suffix when weight is 0.
#[implements("FR-412-AC-33")]
fn deterministic_witness_value(
    graph: &[Vec<Action>],
    predicate: &[bool],
    policy: &[(usize, usize)],
    initial: usize,
) -> Q {
    assert!(policy.windows(2).all(|pair| pair[0].0 < pair[1].0));
    let policy = policy.iter().copied().collect::<BTreeMap<_, _>>();
    let mut seen = BTreeMap::new();
    let mut path = Vec::new();
    let mut state = initial;
    let start = loop {
        if let Some(position) = seen.get(&state) {
            break *position;
        }
        seen.insert(state, path.len());
        path.push(state);
        let action = &graph[state][policy[&state]];
        assert_eq!(action.successors.len(), 1);
        assert_eq!(action.successors[0].1, q(1, 1));
        state = action.successors[0].0;
    };
    assert_eq!(
        policy.keys().collect::<Vec<_>>(),
        seen.keys().collect::<Vec<_>>(),
        "witness rows cover exactly the reachable induced chain"
    );
    let recurrent = &path[start..];
    let denominator = recurrent.iter().fold(q(0, 1), |sum, state| {
        sum + graph[*state][policy[state]].weight
    });
    let (numerator, denominator) = if denominator == q(0, 1) {
        (
            recurrent.iter().fold(q(0, 1), |sum, state| {
                sum + q(i128::from(predicate[*state]), 1)
            }),
            q(recurrent.len() as i128, 1),
        )
    } else {
        (
            recurrent.iter().fold(q(0, 1), |sum, state| {
                sum + graph[*state][policy[state]].weight * q(i128::from(predicate[*state]), 1)
            }),
            denominator,
        )
    };
    q(numerator.0 * denominator.1, numerator.1 * denominator.0)
}

#[trace("TC-2115", "FR-412-AC-33")]
#[test]
fn two_loop_refutations_use_the_actual_induced_scheduler() {
    let graph = two_loop();
    // From A the minimum stays at A; the maximum takes A->B then stays at B.
    let minimum = deterministic_witness_value(&graph, &[false, true], &[(0, 0)], 0);
    let maximum = deterministic_witness_value(&graph, &[false, true], &[(0, 1), (1, 0)], 0);
    assert_eq!(minimum, q(0, 1));
    assert_eq!(maximum, q(1, 1));
    assert!(minimum < q(1, 2));
    assert!(maximum > q(1, 2));
    let proof_policy = deterministic_witness_value(&graph, &[false, true], &[(0, 1), (1, 1)], 0);
    assert_eq!(
        proof_policy,
        q(1, 2),
        "the positive-attaining proof policy refutes neither inclusive bound"
    );
}

/// V1 and the complementary maximum retain distinct weighted and zero values.
#[trace("TC-2115", "FR-412-AC-33")]
#[test]
fn two_loop_exact_potentials_and_combination() {
    let graph = two_loop();
    for minimum in [true, false] {
        weighted_potential(
            &graph,
            &[false, true],
            q(1, 2),
            &[q(0, 1), q(1, 2)],
            &[1, 1],
            minimum,
        );
        assert!(positive_recurrence(&graph, &[1, 1]));
        let (rho, witness) = if minimum {
            (q(0, 1), vec![(0, 0)])
        } else {
            (q(1, 1), vec![(1, 0)])
        };
        zero_potential(
            &graph,
            &[false, true],
            &[vec![0], vec![1]],
            rho,
            &[(0, q(0, 1)), (1, q(0, 1))],
            &witness,
            minimum,
        )
        .unwrap();
        assert_eq!(
            if minimum {
                q(1, 2).partial_cmp(&rho)
            } else {
                rho.partial_cmp(&q(1, 2))
            },
            Some(Ordering::Greater)
        );
    }
}

/// V2's first zero self-loop violates the minimum inequality independently of h.
#[trace("TC-2115", "FR-412-AC-33")]
#[test]
fn two_loop_forged_half_fails_at_a() {
    let graph = two_loop();
    for own in [q(-5, 3), q(0, 1), q(7, 2)] {
        let next = rhs(&graph[0][0], false, q(1, 2), &[own, q(0, 1)], false);
        assert_eq!(next - own, q(-1, 2));
        assert!(own > next);
    }
    // Wrong witness B at rho_0=0 fails its equality although the bounds hold.
    assert_eq!(
        rhs(&graph[1][0], true, q(0, 1), &[q(0, 1), q(0, 1)], false),
        q(1, 1)
    );
    assert!(
        !positive_recurrence(&graph, &[0, 0]),
        "self-loop policy cannot attain a weighted value"
    );
}

fn split_zero() -> Vec<Vec<Action>> {
    vec![
        vec![action(0, &[(0, q(1, 2)), (1, q(1, 2))])],
        vec![action(0, &[(0, q(1, 1))]), action(1, &[(2, q(1, 1))])],
        vec![action(0, &[(2, q(1, 1))]), action(1, &[(0, q(1, 1))])],
    ]
}

/// V3's stationary fraction and potentials, plus the complementary maximum.
#[trace("TC-2115", "FR-412-AC-46")]
#[test]
fn split_zero_exact_stationarity_potentials_and_claims() {
    let graph = split_zero();
    let pi = [q(2, 3), q(1, 3)];
    assert_eq!(pi[0] * q(1, 2) + pi[1], pi[0]);
    assert_eq!(pi[0] * q(1, 2), pi[1]);
    assert_eq!(pi[0] + pi[1], q(1, 1));
    weighted_potential(
        &graph,
        &[false, true, true],
        q(1, 1),
        &[q(0, 1); 3],
        &[0, 1, 1],
        true,
    );
    weighted_potential(
        &graph,
        &[false, true, true],
        q(1, 1),
        &[q(0, 1); 3],
        &[0, 1, 1],
        false,
    );
    assert!(positive_recurrence(&graph, &[0, 1, 1]));
    zero_potential(
        &graph,
        &[false, true, true],
        &[vec![0, 1], vec![2]],
        q(1, 3),
        &[(0, q(0, 1)), (1, q(2, 3)), (2, q(0, 1))],
        &[(0, 0), (1, 0)],
        true,
    )
    .unwrap();
    zero_potential(
        &graph,
        &[false, true, true],
        &[vec![0, 1], vec![2]],
        q(1, 1),
        &[(0, q(0, 1)), (1, q(0, 1)), (2, q(0, 1))],
        &[(2, 0)],
        false,
    )
    .unwrap();
    assert!(pi[1] >= q(1, 4));
    assert!(pi[1] < q(1, 2));
    assert!(q(1, 1) > q(3, 4));
}

/// V4 fails at A; multiplying the two zero inequalities by pi proves no bias works.
#[trace("TC-2115", "FR-412-AC-46")]
#[test]
fn split_zero_forged_half_fails_and_stationary_sum_is_negative() {
    let graph = split_zero();
    let next = rhs(
        &graph[0][0],
        false,
        q(1, 2),
        &[q(0, 1), q(1, 2), q(0, 1)],
        false,
    );
    assert_eq!(next, q(-1, 4));
    assert_eq!(
        q(2, 3) * (q(0, 1) - q(1, 2)) + q(1, 3) * (q(1, 1) - q(1, 2)),
        q(-1, 6)
    );
}

/// V6's full three-state map: positive routing through C never widens the
/// auxiliary domain or its witness actions. Both primary pairs attain their
/// own weighted optimum; the combined extrema are 0 and 1.
#[trace("TC-2115", "FR-412-AC-33", "FR-412-AC-47")]
#[test]
fn three_state_complete_potentials_membership_and_witness() {
    let projection = vec![
        vec![action(0, &[(0, q(1, 1))]), action(1, &[(2, q(1, 1))])],
        vec![action(0, &[(1, q(1, 1))]), action(1, &[(2, q(1, 1))])],
        vec![action(1, &[(0, q(1, 1))]), action(1, &[(1, q(1, 1))])],
    ];
    let components = zero_components(&projection);
    assert_eq!(components, [vec![0], vec![1]]);
    let covered = components.iter().flatten().copied().collect::<Vec<_>>();
    assert_eq!(covered, [0, 1]);
    for adverse in [
        vec![(0, q(0, 1)), (1, q(0, 1)), (2, q(0, 1))],
        vec![(0, q(0, 1))],
        vec![(0, q(0, 1)), (0, q(0, 1)), (1, q(0, 1))],
        vec![(1, q(0, 1)), (0, q(0, 1))],
    ] {
        assert_eq!(
            zero_potential(
                &projection,
                &[false, true],
                &components,
                q(0, 1),
                &adverse,
                &[(0, 0)],
                true
            ),
            Err("components")
        );
    }
    assert_eq!(
        zero_potential(
            &projection,
            &[false, true],
            &components,
            q(0, 1),
            &[(0, q(0, 1)), (1, q(0, 1))],
            &[(0, 0), (0, 0)],
            true
        ),
        Err("policy")
    );
    weighted_potential(
        &projection,
        &[false, true, false],
        q(0, 1),
        &[q(0, 1), q(1, 1), q(0, 1)],
        &[1, 1, 0],
        true,
    );
    weighted_potential(
        &projection,
        &[false, true, false],
        q(1, 2),
        &[q(-1, 2), q(1, 2), q(0, 1)],
        &[1, 1, 1],
        false,
    );
    assert!(positive_recurrence(&projection, &[1, 1, 0]));
    assert!(positive_recurrence(&projection, &[1, 1, 1]));
    zero_potential(
        &projection,
        &[false, true],
        &components,
        q(0, 1),
        &[(0, q(0, 1)), (1, q(0, 1))],
        &[(0, 0)],
        true,
    )
    .unwrap();
    zero_potential(
        &projection,
        &[false, true],
        &components,
        q(1, 1),
        &[(0, q(0, 1)), (1, q(0, 1))],
        &[(1, 0)],
        false,
    )
    .unwrap();
    assert!(
        !zero_witness(&projection, &[(0, 1)]),
        "positive exit is not a witness action"
    );
    assert!(
        !zero_witness(&projection, &[(1, 1)]),
        "positive exit is not a witness action"
    );
    assert!(
        !zero_witness(&projection, &[(0, 0), (1, 0)]),
        "one witness subcomponent only"
    );
    assert!(q(0, 1) < q(1, 4));
    assert!(q(1, 1) > q(3, 4));
}

/// V5: the loose weighted inequalities and policy equalities admit 9/10;
/// independently deriving its bottom classes exposes missing attainment.
#[trace("TC-2115", "FR-412-AC-47")]
#[test]
fn positive_cycle_true_third_and_forged_nine_tenths_attainment() {
    // U is P, V and W are not P. U:u1->V (1), U:u0->W (0),
    // V:v->U (2), W:w->U (0), all deterministic.
    let graph = vec![
        vec![action(1, &[(1, q(1, 1))]), action(0, &[(2, q(1, 1))])],
        vec![action(2, &[(0, q(1, 1))])],
        vec![action(0, &[(0, q(1, 1))])],
    ];
    let predicate = [true, false, false];
    assert_eq!(zero_components(&graph), [vec![0, 2]]);
    assert_eq!(
        zero_potential(
            &graph,
            &predicate,
            &[vec![0, 2]],
            q(1, 2),
            &[(0, q(0, 1)), (2, q(-1, 2))],
            &[(2, 0), (0, 1)],
            true
        ),
        Err("policy")
    );
    // Each deterministic two-state cycle has stationary masses (1/2, 1/2).
    // Positive numerator is 1/2 and denominator 3/2, hence ratio 1/3;
    // the zero U-W cycle has unweighted P fraction 1/2.
    assert_eq!(q(1, 3) * (q(1, 2) * q(1, 1) + q(1, 2) * q(2, 1)), q(1, 2));
    for minimum in [true, false] {
        weighted_potential(
            &graph,
            &predicate,
            q(1, 3),
            &[q(0, 1), q(-2, 3), q(0, 1)],
            &[0, 0, 0],
            minimum,
        );
        assert!(positive_recurrence(&graph, &[0, 0, 0]));
        zero_potential(
            &graph,
            &predicate,
            &[vec![0, 2]],
            q(1, 2),
            &[(0, q(0, 1)), (2, q(-1, 2))],
            &[(0, 1), (2, 0)],
            minimum,
        )
        .unwrap();
    }
    assert!(q(1, 3) < q(1, 2));
    weighted_potential(
        &graph,
        &predicate,
        q(9, 10),
        &[q(0, 1), q(-9, 5), q(0, 1)],
        &[1, 0, 0],
        false,
    );
    assert!(
        !positive_recurrence(&graph, &[1, 0, 0]),
        "V's positive transient action cannot establish recurrent attainment"
    );
}

/// AC-47's zero-only transient source S is not in the sole zero component Y.
#[trace("TC-2115", "FR-412-AC-47")]
#[test]
fn sole_zero_component_excludes_zero_weight_transient_source() {
    // S:notP -> X:notP (0), X->Y:P (1), Y->S (1) or Y-self (0).
    let graph = vec![
        vec![action(0, &[(1, q(1, 1))])],
        vec![action(1, &[(2, q(1, 1))])],
        vec![action(1, &[(0, q(1, 1))]), action(0, &[(2, q(1, 1))])],
    ];
    let components = zero_components(&graph);
    assert_eq!(components, [vec![2]]);
    for minimum in [true, false] {
        zero_potential(
            &graph,
            &[false, false, true],
            &components,
            q(1, 1),
            &[(2, q(0, 1))],
            &[(2, 1)],
            minimum,
        )
        .unwrap();
        assert_eq!(
            zero_potential(
                &graph,
                &[false, false, true],
                &components,
                q(1, 1),
                &[(0, q(0, 1)), (2, q(0, 1))],
                &[(2, 1)],
                minimum
            ),
            Err("components")
        );
    }
}
