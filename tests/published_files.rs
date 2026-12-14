// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::path::{Path, PathBuf};

use filament_specification::{published_file, published_files};
use ix_trace_rs::trace;

fn files_under(directory: &Path, root: &Path, files: &mut Vec<(String, Vec<u8>)>) {
    for entry in std::fs::read_dir(directory).expect("read published directory") {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            files_under(&path, root, files);
        } else if path.is_file() {
            let relative = path
                .strip_prefix(root)
                .expect("file stays under repository root")
                .to_str()
                .expect("published paths are UTF-8")
                .replace('\\', "/");
            files.push((relative, std::fs::read(path).expect("read published file")));
        }
    }
}

#[test]
#[trace("TC-1640", "FR-660-AC-1")]
fn published_file_returns_every_proposal_byte_and_lists_fixture_paths_in_order() {
    // The release tag is `v` plus the package version, so the check follows
    // each version bump instead of naming one release. The version must be a
    // plain `MAJOR.MINOR.PATCH` release, which is what a release tag names.
    let release_version = env!("CARGO_PKG_VERSION");
    let release_tag = format!("v{release_version}");
    let parts: Vec<&str> = release_version.split('.').collect();
    assert!(
        parts.len() == 3
            && parts
                .iter()
                .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit())),
        "Cargo package version {release_version} must be a MAJOR.MINOR.PATCH release"
    );
    assert_eq!(
        release_version,
        release_tag
            .strip_prefix('v')
            .expect("release tag has v prefix"),
        "Cargo package version must match the release tag"
    );

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut expected = Vec::new();
    files_under(&root.join("proposals"), &root, &mut expected);
    expected.sort_by(|left, right| left.0.cmp(&right.0));

    for (path, bytes) in &expected {
        assert_eq!(published_file(path), Some(bytes.as_slice()), "{path}");
    }
    assert!(published_file("spec/functional/ecosystem/FR-660-version-the-wire-the-published-files-and-the-consumer-facades.md").is_none());
    assert!(published_file("proposals/checked-package-v2/fixtures/absent.json").is_none());
    assert!(published_file("spec/test-cases/absent.md").is_none());

    let listed: Vec<_> = published_files("proposals/checked-package-v2/fixtures/")
        .map(|(path, _)| path.to_owned())
        .collect();
    let mut fixture_files: Vec<_> = expected
        .iter()
        .filter(|(path, _)| path.starts_with("proposals/checked-package-v2/fixtures/"))
        .map(|(path, _)| path.clone())
        .collect();
    fixture_files.sort();
    assert_eq!(listed, fixture_files);
}

#[test]
#[trace("TC-1640", "FR-660-AC-6")]
fn published_file_returns_test_case_bytes_and_lists_paths_in_order() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut expected = Vec::new();
    files_under(&root.join("spec/test-cases"), &root, &mut expected);
    expected.sort_by(|left, right| left.0.cmp(&right.0));

    for (path, bytes) in &expected {
        assert_eq!(published_file(path), Some(bytes.as_slice()), "{path}");
    }

    let tc210 = "spec/test-cases/TC-210-finite-simulation-reproducibility.md";
    let tc210_bytes = std::fs::read(root.join(tc210)).expect("read TC-210");
    assert_eq!(published_file(tc210), Some(tc210_bytes.as_slice()));
    let listed: Vec<_> = published_files("spec/test-cases/")
        .map(|(path, _)| path.to_owned())
        .collect();
    let mut case_files: Vec<_> = expected
        .iter()
        .filter(|(path, _)| path.starts_with("spec/test-cases/"))
        .map(|(path, _)| path.clone())
        .collect();
    case_files.sort();
    assert_eq!(listed, case_files);
}

#[test]
#[trace("FR-810-AC-1", "FR-810-AC-7")]
fn published_o1_rollout_has_receiver_frames_and_its_configured_work_allowance() {
    use serde_json::{Value, json};

    let model: Value = serde_json::from_slice(
        published_file("proposals/planning-v1/fixtures/o1-rollout/model.semantic-ir.json")
            .expect("the O1 model is published"),
    )
    .expect("the published O1 model is JSON");
    let server = model["types"]
        .as_array()
        .expect("the O1 model declares types")
        .iter()
        .find(|declaration| declaration["identity"] == "ix://example/plan-rollout/Server")
        .expect("the O1 model declares Server");
    let operations = server["operations"]
        .as_array()
        .expect("Server declares its operations");
    let state = "ix://example/plan-rollout/Server/state";
    let version = "ix://example/plan-rollout/Server/version";
    let expected = [
        ("drain", vec![state]),
        ("upgrade", vec![state, version]),
        ("rejoin", vec![state]),
    ];
    assert_eq!(operations.len(), expected.len());
    for (operation, (name, fields)) in operations.iter().zip(expected) {
        assert_eq!(operation["name"], name);
        assert_eq!(
            operation["frame"],
            json!({
                "modifies": [],
                "modifies_receiver": fields,
                "creates": [],
                "deletes": [],
            }),
            "{name} grants only its receiver's declared fields"
        );
    }

    let request: Value = serde_json::from_slice(
        published_file("proposals/planning-v1/fixtures/o1-rollout/plan.json")
            .expect("the O1 request is published"),
    )
    .expect("the published O1 request is JSON");
    assert_eq!(
        request,
        json!({
            "declaration": "Reach",
            "initial": "snapshot.json",
            "policy": ["KeepServing"],
            "accounting": {"work_units": 100000000},
        })
    );

    let o3: Value = serde_json::from_slice(
        published_file("proposals/planning-v1/fixtures/o3-production-schedule/plan.json")
            .expect("the O3 request is published"),
    )
    .expect("the published O3 request is JSON");
    assert_eq!(
        o3,
        json!({
            "declaration": "Reach",
            "initial": "snapshot.json",
            "policy": [],
            "i2": {"work_units": 2000000},
        })
    );
}
