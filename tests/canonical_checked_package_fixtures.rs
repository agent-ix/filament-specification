// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use filament_verification_contracts::jcs_canonicalize;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

fn assert_jcs_canonical(path: &Path) {
    let bytes = fs::read(path).expect("read fixture");
    let value: Value = serde_json::from_slice(&bytes).expect("fixture JSON");
    assert_eq!(
        jcs_canonicalize(&value).expect("canonicalize fixture"),
        bytes,
        "{} is emitted as canonical JSON without changing its parsed content",
        path.display()
    );
}

#[test]
fn governing_control_cases_are_jcs_canonical() {
    let cases = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("proposals/checked-package-v2/fixtures/governing-control-profiles/cases");
    let mut paths: Vec<_> = fs::read_dir(cases)
        .expect("governing-control cases")
        .map(|entry| entry.expect("case entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    paths.sort();
    assert_eq!(paths.len(), 50);
    for path in paths {
        assert_jcs_canonical(&path);
    }
}

#[test]
fn protocol_occurrence_packages_are_jcs_canonical() {
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("proposals/checked-package-v2/fixtures/protocol-requirement-occurrences");
    for name in ["same-package.json", "foreign-package.json"] {
        assert_jcs_canonical(&fixtures.join(name));
    }
}
