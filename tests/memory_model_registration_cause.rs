// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! FR-272's dedicated cause for defective backend memory-model declarations.

use ix_trace_rs::trace;

const FR272: &str = include_str!("../spec/objects/foundation/FR-272-typed-diagnostic-cause.md");

/// Both authored cause rows independently name the defective memory-model
/// member and its distinguishing payload, rather than a dynamics defect.
#[trace("FR-272-AC-34")]
#[test]
fn memory_model_registration_defects_have_their_own_catalogued_cause() {
    for (name, document) in [
        ("FR-272", FR272),
        (
            "native diagnostics",
            filament_specification::NATIVE_DIAGNOSTICS,
        ),
    ] {
        let rows = document
            .lines()
            .filter(|line| line.starts_with("| `invalid_capability` |"))
            .collect::<Vec<_>>();
        assert_eq!(rows.len(), 1, "{name} has one invalid_capability row");
        let row = rows[0];
        let variants = row
            .split('|')
            .nth(2)
            .expect("the cause-variant cell")
            .split(';')
            .next()
            .expect("the closed cause list");
        assert_eq!(
            variants
                .split('`')
                .skip(1)
                .step_by(2)
                .filter(|tag| *tag == "invalid-memory-models")
                .count(),
            1,
            "{name} lists the dedicated variant exactly once"
        );
        let (_, payload) = row
            .split_once("For `invalid-memory-models`, ")
            .expect("the dedicated cause has its own payload rule");
        for required in [
            "backend identity",
            "`empty`",
            "`duplicate-label`",
            "`non-temporal`",
            "offending model label for `duplicate-label`",
            "only a defective `memory_models` member",
        ] {
            assert!(payload.contains(required), "{name} retains {required}");
        }
        assert!(
            !payload.contains("`invalid-dynamics`"),
            "{name} keeps memory-model defects distinct from dynamics"
        );
    }
}
