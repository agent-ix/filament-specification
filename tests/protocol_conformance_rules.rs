// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Publication checks for normative protocol conformance rules. These inspect
//! the standard's authored contract; they do not qualify a compiler adapter.

use ix_trace_rs::trace;

const ROLES: &str = include_str!(
    "../spec/functional/protocol/FR-428-check-replicated-roles-and-per-trigger-activation.md"
);
const ROLE_CASES: &str = include_str!("../spec/test-cases/TC-382-replicated-role-lifetimes.md");
const CORPUS: &str = include_str!("../spec/objects/interfaces/FR-336-conformance-corpus.md");

#[test]
#[trace("FR-428-AC-11")]
fn missing_population_example_uses_an_identifier() {
    for (document, id) in [(ROLES, "FR-428-AC-11"), (ROLE_CASES, "RR-11")] {
        let row = document
            .lines()
            .find(|line| line.starts_with(&format!("| {id} |")))
            .expect("the population case is published");
        assert!(
            row.contains("`from missing`"),
            "{id}: use a non-keyword name"
        );
        assert!(row.contains("`missing_declaration`/`missing-name`"));
        assert!(!row.contains("`absent`"));
        assert!(row.contains("from workers"));
        assert!(row.contains("from jobs"));
        assert!(row.contains("`ill_typed`/`type-mismatch`"));
    }
}

#[test]
#[trace("FR-336-AC-19", "FR-336-AC-20")]
fn protocol_comparison_excludes_only_valid_exploration_counts() {
    let (_, section) = CORPUS
        .split_once("## Protocol model-check comparison\n")
        .expect("the standard publishes a comparison rule");
    let section = section.split("\n## ").next().expect("comparison section");
    for member in ["states", "transitions", "automaton_states"] {
        assert!(
            section.contains(&format!("| `/items/*/exploration/{member}` |")),
            "the count exclusion names {member} exactly"
        );
    }
    for retained in [
        "validate both complete outcomes",
        "canonical unsigned decimal strings",
        "`U64String`",
        "18446744073709551615",
        "before applying the comparison projection",
        "all other members",
        "state keys",
        "capacity bindings",
        "limits and reached limits",
        "declaration",
        "ordinal 0",
    ] {
        assert!(
            section.contains(retained),
            "the contract retains {retained}"
        );
    }
    assert!(section.contains("FR-425"));
    assert!(section.contains("FR-433"));
    assert!(section.contains("FR-368"));
}

#[test]
#[trace("FR-336-AC-19", "FR-336-AC-20")]
fn comparison_criteria_belong_to_the_acceptance_table() {
    let (_, acceptance) = CORPUS
        .split_once("## Acceptance Criteria\n")
        .expect("acceptance section");
    let mut lines = acceptance.lines().skip_while(|line| line.is_empty());
    assert_eq!(lines.next(), Some("| ID | Criteria | Verification |"));
    let rows: Vec<_> = lines.take_while(|line| line.starts_with('|')).collect();
    for criterion in ["FR-336-AC-19", "FR-336-AC-20"] {
        assert!(
            rows.iter()
                .any(|line| line.starts_with(&format!("| {criterion} |"))),
            "{criterion} must be a row in the canonical table"
        );
    }
}
