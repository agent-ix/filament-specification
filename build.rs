// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Generates the typed vector table from the authored test-case tables.
//!
//! The authored rows in `spec/test-cases/TC-*.md` are the only source. This
//! build step reads them and emits `static` data into
//! `OUT_DIR`, so consumers iterate the rows through `filament_specification` and
//! never read or copy Markdown themselves.

use std::fmt::Write as _;
use std::path::Path;

use ix_trace_rs::implements;

// The build publisher and library share the same policy types. The build
// does not call consumers' runtime policy application method.
#[allow(dead_code)]
#[path = "src/conformance_policy.rs"]
mod conformance_policy;
#[path = "build_support/conformance_publication.rs"]
mod conformance_publication;

/// `(variant, file stem prefix, test case id)` of each exported test case.
const CASES: [(&str, &str, &str); 5] = [
    ("Tc185", "TC-185-", "TC-185"),
    ("Tc186", "TC-186-", "TC-186"),
    ("Tc187", "TC-187-", "TC-187"),
    ("Tc192", "TC-192-", "TC-192"),
    ("Tc193", "TC-193-", "TC-193"),
];

#[implements("FR-660-AC-7", "FR-336-AC-13", "FR-336-AC-14")]
fn main() {
    let root = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let dir = Path::new(&root).join("spec/test-cases");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=spec/test-cases");
    let mut out = String::from("pub static QUALIFICATION_VECTORS: &[QualificationVector] = &[\n");
    for (variant, prefix, tc) in CASES {
        let mut paths: Vec<_> = std::fs::read_dir(&dir)
            .expect("read spec/test-cases")
            .map(|e| e.expect("dir entry").path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with(prefix) && n.ends_with(".md"))
            })
            .collect();
        assert_eq!(paths.len(), 1, "{tc}: expected exactly one authored file");
        let path = paths.remove(0);
        println!("cargo:rerun-if-changed={}", path.display());
        let text = std::fs::read_to_string(&path).expect("read test case");
        let mut in_vectors = false;
        for line in text.lines() {
            let Some(cells) = split_row(line) else {
                in_vectors = false;
                continue;
            };
            if cells.first().map(String::as_str) == Some("Vector") {
                assert_eq!(cells.len(), 3, "{tc}: vector table must have 3 columns");
                in_vectors = true;
                continue;
            }
            if !in_vectors || cells.iter().all(|c| c.chars().all(|ch| ch == '-')) {
                continue;
            }
            assert_eq!(cells.len(), 3, "{tc}: row `{line}` must have 3 cells");
            writeln!(
                out,
                "    QualificationVector {{ test_case: TestCase::{variant}, id: {:?}, inputs: {:?}, expected: {:?} }},",
                cells[0], cells[1], cells[2]
            )
            .expect("write");
        }
    }
    out.push_str("];\n");
    let dest = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("vectors.rs");
    std::fs::write(dest, out).expect("write vectors.rs");
    generate_published_files(Path::new(&root));
    generate_conformance_policy(Path::new(&root));
}

#[implements("FR-660-AC-7", "FR-336-AC-13", "FR-336-AC-14")]
fn generate_conformance_policy(root: &Path) {
    let inventory_path = "docs/v1-capability-inventory.md";
    let policy_path = "proposals/conformance-policy-v1/policy.json";
    println!("cargo:rerun-if-changed={inventory_path}");
    println!("cargo:rerun-if-changed={policy_path}");
    println!("cargo:rerun-if-changed=spec");
    let text = std::fs::read_to_string(root.join(inventory_path)).expect("read authored inventory");
    let inventory = conformance_publication::inventory(&text).expect("valid authored inventory");
    let policy: serde_json::Value = serde_json::from_slice(
        &std::fs::read(root.join(policy_path)).expect("read authored policy"),
    )
    .expect("policy JSON");
    let bindings = conformance_publication::policy(&policy).expect("closed authored policy");
    conformance_publication::structural_references(
        &bindings,
        &inventory,
        |path| {
            let safe = Path::new(path)
                .components()
                .all(|component| matches!(component, std::path::Component::Normal(_)));
            if !safe || !(path.starts_with("proposals/") || path.starts_with("spec/test-cases/")) {
                return None;
            }
            serde_json::from_slice(&std::fs::read(root.join(path)).ok()?).ok()
        },
        |criterion| {
            let Some((id, _)) = criterion.split_once("-AC-") else {
                return false;
            };
            #[implements("FR-336-AC-14")]
            fn contains(directory: &Path, id: &str, criterion: &str) -> bool {
                let Ok(entries) = std::fs::read_dir(directory) else {
                    return false;
                };
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() && contains(&path, id, criterion) {
                        return true;
                    }
                    if path
                        .file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| {
                            name.starts_with(&format!("{id}-")) && name.ends_with(".md")
                        })
                        && std::fs::read_to_string(&path).is_ok_and(|text| {
                            text.lines()
                                .any(|line| line.starts_with(&format!("| {criterion} |")))
                        })
                    {
                        return true;
                    }
                }
                false
            }
            contains(&root.join("spec"), id, criterion)
        },
    )
    .expect("policy metadata references published standard; consumer preflight still required");
    let generated = conformance_publication::generated(&inventory, &bindings);
    let destination =
        Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("conformance_policy.rs");
    std::fs::write(destination, generated).expect("write typed inventory and policy");
}

#[implements("FR-660-AC-1", "FR-660-AC-6", "FR-660-AC-7")]
fn generate_published_files(root: &Path) {
    fn visit(directory: &Path, root: &Path, paths: &mut Vec<String>) {
        println!("cargo:rerun-if-changed={}", directory.display());
        for entry in std::fs::read_dir(directory).expect("read proposals directory") {
            let path = entry.expect("proposals entry").path();
            if path.is_dir() {
                visit(&path, root, paths);
            } else if path.is_file() {
                println!("cargo:rerun-if-changed={}", path.display());
                let relative = path
                    .strip_prefix(root)
                    .expect("proposal is under repository root")
                    .to_str()
                    .expect("published file path is UTF-8")
                    .replace('\\', "/");
                paths.push(relative);
            }
        }
    }

    let mut paths = Vec::new();
    visit(&root.join("proposals"), root, &mut paths);
    visit(&root.join("spec/test-cases"), root, &mut paths);
    let inventory = "docs/v1-capability-inventory.md";
    println!("cargo:rerun-if-changed={inventory}");
    paths.push(inventory.to_owned());
    paths.sort();

    let mut out = String::from("pub(crate) static PUBLISHED_FILES: &[(&str, &[u8])] = &[\n");
    for path in paths {
        writeln!(
            out,
            "    ({path:?}, include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/\", {path:?}))),"
        )
        .expect("write published file entry");
    }
    out.push_str("];\n");

    let destination =
        Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("published_files.rs");
    std::fs::write(destination, out).expect("write published file table");
}

/// Splits a Markdown table row into trimmed cells, honouring code spans and
/// `\|` escapes. Returns `None` for a line that is not a table row.
fn split_row(line: &str) -> Option<Vec<String>> {
    let line = line.trim();
    let inner = line.strip_prefix('|')?.strip_suffix('|')?;
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut in_code = false;
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '`' => {
                in_code = !in_code;
                cur.push(c);
            }
            '\\' if chars.peek() == Some(&'|') => {
                cur.push('|');
                chars.next();
            }
            '|' if !in_code => {
                cells.push(cur.trim().to_owned());
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    cells.push(cur.trim().to_owned());
    Some(cells)
}
