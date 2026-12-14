// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Exercises the actual build publisher and the standard-owned policy API.
//! Unsupported classification is an explicit consumer precondition; these
//! tests do not claim to validate a product's native diagnostic catalog.

use std::collections::BTreeSet;

use filament_specification::{
    CapabilityClass, CorpusConsumerType, CorpusSubject, InventoryCapability, PolicyPreflightError,
    UnsupportedVectorPolicy, V1_CAPABILITIES, V1_CAPABILITY_INVENTORY,
    V1_CONFORMANCE_POLICY_BINDINGS, conformance_criterion_exists, conformance_policy,
    published_file, published_files,
};
use ix_trace_rs::trace;
use serde_json::{Value, json};

// The build publisher is the semantic checker under test, not a second reader.
#[path = "../build_support/conformance_publication.rs"]
mod publication;

const POLICY: &str = "proposals/conformance-policy-v1/policy.json";
const SCHEMA: &str = "proposals/conformance-policy-v1/schema.json";
const CORPUS: &str = "proposals/conformance-corpus-v1/fixtures/complete-v1.json";

fn validator() -> jsonschema::Validator {
    let corpus: Value = serde_json::from_slice(
        published_file("proposals/conformance-corpus-v1/schema.json")
            .expect("published corpus schema"),
    )
    .expect("schema JSON");
    let checked: Value = serde_json::from_slice(
        published_file("proposals/checked-package-v2/schema.json")
            .expect("published checked-package schema"),
    )
    .expect("schema JSON");
    let registry = jsonschema::Registry::new()
        .add("urn:filament:conformance-corpus:v1", corpus)
        .expect("corpus registry")
        .add("urn:filament:checked-package:v2", checked)
        .expect("checked-package registry")
        .prepare()
        .expect("registry prepares");
    let schema: Value =
        serde_json::from_slice(published_file(SCHEMA).expect("published policy schema"))
            .expect("schema JSON");
    jsonschema::options()
        .with_registry(&registry)
        .build(&schema)
        .expect("policy schema compiles")
}

fn binding(kind: &str) -> Value {
    let mut policy = json!({"kind":kind, "ticket":"QSL-2049"});
    if kind == "intentional-negative" {
        policy["criterion"] = json!("FR-336-AC-15");
    }
    json!({"corpus":CORPUS,"vector_id":"one","capability_id":"V1-SRC-001",
        "subject":{"consumer_type":"language","operation":"compile"},"policy":policy})
}

fn policy(row: Value) -> Value {
    json!({"contract_version":"filament.conformance-policy/v1","bindings":[row]})
}

fn corpus() -> Value {
    // Independently authored outcome envelope; no product execution is claimed.
    json!({"contract_version":"filament.conformance-corpus/v1","vectors":[{
        "id":"one","capability_id":"V1-SRC-001",
        "subject":{"consumer_type":"language","operation":"compile"},
        "expected":{"disposition":"value","value":{"category":"unsupported"}}
    }]})
}

fn check_references(value: &Value, corpus: &Value) -> Result<(), publication::PublicationError> {
    let bindings = publication::policy(value)?;
    publication::structural_references(
        &bindings,
        V1_CAPABILITIES,
        |path| (path == CORPUS || path == "proposals/another-corpus.json").then(|| corpus.clone()),
        conformance_criterion_exists,
    )
}

#[test]
#[trace("FR-660-AC-7")]
fn published_inventory_is_complete_unique_and_generated_from_authored_rows() {
    let path = "docs/v1-capability-inventory.md";
    assert_eq!(
        published_file(path),
        Some(V1_CAPABILITY_INVENTORY.as_bytes())
    );
    assert_eq!(
        published_files("docs/").collect::<Vec<_>>(),
        vec![(path, V1_CAPABILITY_INVENTORY.as_bytes())]
    );
    assert!(published_file("docs/v1-complete-architecture.md").is_none());
    let authored = publication::inventory(V1_CAPABILITY_INVENTORY).expect("authored inventory");
    assert_eq!(V1_CAPABILITIES, authored);
    assert_eq!(
        authored
            .iter()
            .map(|row| row.id)
            .collect::<BTreeSet<_>>()
            .len(),
        authored.len()
    );
    assert!(
        authored
            .iter()
            .any(|row| row.class == CapabilityClass::Required)
    );
    assert!(
        authored
            .iter()
            .any(|row| row.class == CapabilityClass::Integrity)
    );
    let edited = "| V1-TEST-001 | New product behavior | Required | example |\n| V1-TEST-002 | New integrity behavior | Integrity | example |\n";
    let changed = publication::inventory(edited).expect("edited rows");
    assert_eq!(
        changed,
        vec![
            InventoryCapability {
                id: "V1-TEST-001",
                class: CapabilityClass::Required
            },
            InventoryCapability {
                id: "V1-TEST-002",
                class: CapabilityClass::Integrity
            }
        ]
    );
    let generated = publication::generated(&changed, &[], &BTreeSet::new());
    assert!(generated.contains("V1-TEST-001"));
    assert!(generated.contains("CapabilityClass::Integrity"));
    assert!(!generated.contains("V1-SRC-001"));
    let duplicate = format!("{edited}{edited}");
    assert_eq!(
        publication::inventory(&duplicate)
            .expect_err("duplicate inventory")
            .code,
        publication::PublicationErrorCode::DuplicateCapability
    );
    assert_eq!(
        publication::inventory(&edited.replace("Required", "Optional"))
            .expect_err("unknown inventory class")
            .code,
        publication::PublicationErrorCode::Inventory
    );
}

#[test]
#[trace("FR-336-AC-13")]
fn closed_policy_wire_and_typed_publisher_agree_on_both_ticket_bearing_arms() {
    let validator = validator();
    for kind in ["required-exception", "intentional-negative"] {
        let valid = policy(binding(kind));
        assert!(validator.is_valid(&valid), "{kind}");
        let bindings = publication::policy(&valid).expect("valid typed policy");
        assert_eq!(bindings.len(), 1);
        match bindings[0].policy {
            UnsupportedVectorPolicy::RequiredException { ticket } => {
                assert_eq!(ticket.as_str(), "QSL-2049")
            }
            UnsupportedVectorPolicy::IntentionalNegative { ticket, criterion } => {
                assert_eq!(ticket.as_str(), "QSL-2049");
                assert_eq!(criterion, "FR-336-AC-15");
            }
        }
        for invalid_ticket in [
            "",
            "QSL",
            "qsl-2049",
            "QSL-0",
            "QSL-02049",
            "QSL-2049-extra",
            "QSL-2049\n",
        ] {
            let mut invalid = valid.clone();
            invalid["bindings"][0]["policy"]["ticket"] = json!(invalid_ticket);
            assert!(!validator.is_valid(&invalid), "ticket {invalid_ticket:?}");
            assert!(publication::policy(&invalid).is_err());
        }
        for member in ["corpus", "vector_id", "capability_id", "subject", "policy"] {
            let mut invalid = valid.clone();
            invalid["bindings"][0]
                .as_object_mut()
                .expect("row")
                .remove(member);
            assert!(!validator.is_valid(&invalid), "missing {member}");
            assert!(publication::policy(&invalid).is_err());
        }
        let mut unknown = valid.clone();
        unknown["bindings"][0]["policy"]["details"] = json!({"ticket":"QSL-1"});
        assert!(!validator.is_valid(&unknown));
        assert!(publication::policy(&unknown).is_err());
    }
    let initial: Value = serde_json::from_slice(published_file(POLICY).expect("published policy"))
        .expect("authored JSON");
    assert!(validator.is_valid(&initial));
    let initial_bindings = publication::policy(&initial).expect("initial policy");
    assert_eq!(V1_CONFORMANCE_POLICY_BINDINGS, initial_bindings);
    assert!(
        initial_bindings.is_empty(),
        "initial publication grants no exception"
    );
    for member in ["contract_version", "bindings"] {
        let mut invalid = initial.clone();
        invalid.as_object_mut().expect("policy").remove(member);
        assert!(!validator.is_valid(&invalid));
        assert!(publication::policy(&invalid).is_err());
    }
    let mut version = initial.clone();
    version["contract_version"] = json!("filament.conformance-policy/v2");
    assert!(!validator.is_valid(&version));
    assert_eq!(
        publication::policy(&version).expect_err("version").code,
        publication::PublicationErrorCode::Version
    );
    for invalid_criterion in ["FR-336", "FR-336-AC-0", "FR-336-AC-015", "FR-336-AC-15\n"] {
        let mut invalid = policy(binding("intentional-negative"));
        invalid["bindings"][0]["policy"]["criterion"] = json!(invalid_criterion);
        assert!(!validator.is_valid(&invalid));
        assert!(publication::policy(&invalid).is_err());
    }
}

#[test]
#[trace("FR-336-AC-14")]
fn exact_references_reject_missing_duplicate_and_cross_wired_bindings() {
    let valid = policy(binding("required-exception"));
    assert!(check_references(&valid, &corpus()).is_ok());
    let negative = policy(binding("intentional-negative"));
    assert!(check_references(&negative, &corpus()).is_ok());
    for (member, replacement, code) in [
        (
            "corpus",
            "docs/not-published.json",
            publication::PublicationErrorCode::Corpus,
        ),
        (
            "vector_id",
            "absent",
            publication::PublicationErrorCode::Vector,
        ),
        (
            "capability_id",
            "V1-ABSENT-001",
            publication::PublicationErrorCode::Capability,
        ),
        (
            "capability_id",
            "V1-SRC-002",
            publication::PublicationErrorCode::Capability,
        ),
    ] {
        let mut invalid = valid.clone();
        invalid["bindings"][0][member] = json!(replacement);
        assert_eq!(
            check_references(&invalid, &corpus())
                .expect_err(member)
                .code,
            code
        );
    }
    for (member, replacement) in [("consumer_type", "runtime"), ("operation", "run")] {
        let mut invalid = valid.clone();
        invalid["bindings"][0]["subject"][member] = json!(replacement);
        assert_eq!(
            check_references(&invalid, &corpus())
                .expect_err("subject")
                .code,
            publication::PublicationErrorCode::Subject
        );
    }
    let mut duplicate = valid.clone();
    duplicate["bindings"]
        .as_array_mut()
        .expect("bindings")
        .push(binding("intentional-negative"));
    assert_eq!(
        publication::policy(&duplicate).expect_err("duplicate").code,
        publication::PublicationErrorCode::DuplicateBinding
    );
    duplicate["bindings"][1]["corpus"] = json!("proposals/another-corpus.json");
    assert!(
        check_references(&duplicate, &corpus()).is_ok(),
        "identity includes corpus path"
    );
    let mut criterion = negative;
    criterion["bindings"][0]["policy"]["criterion"] = json!("FR-999999-AC-1");
    assert_eq!(
        check_references(&criterion, &corpus())
            .expect_err("absent criterion")
            .code,
        publication::PublicationErrorCode::Criterion
    );
    let mut integrity = valid;
    integrity["bindings"][0]["capability_id"] = json!("V1-SRC-015");
    let mut target = corpus();
    target["vectors"][0]["capability_id"] = json!("V1-SRC-015");
    assert_eq!(
        check_references(&integrity, &target)
            .expect_err("Integrity exception")
            .code,
        publication::PublicationErrorCode::IntegrityException
    );
    let mut completed = corpus();
    completed["vectors"][0]["expected"]["value"]["category"] = json!("success");
    assert_eq!(
        check_references(&policy(binding("required-exception")), &completed)
            .expect_err("completed target")
            .code,
        publication::PublicationErrorCode::CompletedOutcome
    );
}

#[test]
#[trace("FR-336-AC-14", "FR-336-AC-15")]
fn operation_owned_preflight_rejects_real_ordinary_and_unknown_refusals() {
    let corpus: Value = serde_json::from_slice(published_file(CORPUS).expect("published corpus"))
        .expect("authored corpus JSON");
    // Hand-derived owner classifications exercise the public boundary, not a
    // replacement Code-to-category decoder or product execution. TYPE-002's
    // `1 and true` is ordinary ill-typed input. FR-522 explicitly assigns
    // unsupported to an accepted but unrouted command's operation-not-routed
    // outcome. `format` is routed, so the TOOL-004 syntax vector is an ordinary
    // refusal (`invalid_syntax`, exit 20) and fails closed. Corpus vectors such as
    // V1-SRC-015-refusal (`unsupported_construct`, exit 21, FR-339-AC-7) are
    // unsupported refusals, but their capability is `Integrity` class, which a
    // Required exception cannot bind, so the `true` branch below is covered by
    // the synthetic fixture in the next test, not by a real corpus vector.
    for (id, code, cause, owner_classification) in [
        ("V1-TYPE-002-refusal", "ill_typed", "type-mismatch", false),
        (
            "V1-TOOL-004-refusal-format-invalid-syntax",
            "invalid_syntax",
            "unexpected-token",
            false,
        ),
    ] {
        let vector = corpus["vectors"]
            .as_array()
            .expect("vectors")
            .iter()
            .find(|vector| vector["id"] == id)
            .expect("real published vector");
        assert_eq!(vector["expected"]["disposition"], "refusal");
        assert_eq!(vector["expected"]["code"], code);
        assert_eq!(vector["expected"]["cause"], cause);
        let mut row = binding("required-exception");
        row["vector_id"] = vector["id"].clone();
        row["capability_id"] = vector["capability_id"].clone();
        row["subject"] = vector["subject"].clone();
        let policy = policy(row);
        let bindings = publication::policy(&policy).expect("closed metadata");
        assert!(
            publication::structural_references(
                &bindings,
                V1_CAPABILITIES,
                |path| (path == CORPUS).then(|| corpus.clone()),
                |_| false
            )
            .is_ok(),
            "structural validation publishes metadata, never execution admission"
        );
        let binding = bindings[0];
        assert_eq!(
            binding.preflight(|_| None),
            Err(PolicyPreflightError::Unclassified),
            "a refusal without its owner's classification must fail closed"
        );
        let classified = binding.preflight(|candidate| {
            assert_eq!(candidate.vector_id, id);
            assert_eq!(
                candidate.subject.operation,
                vector["subject"]["operation"].as_str().expect("operation")
            );
            Some(owner_classification)
        });
        if !owner_classification {
            assert_eq!(
                classified,
                Err(PolicyPreflightError::NotUnsupported),
                "ordinary ill-typed input must reject before any execution"
            );
            continue;
        }
        let admitted = classified.expect("FR-522 explicitly assigns category unsupported");
        let capability = *V1_CAPABILITIES
            .iter()
            .find(|capability| Some(capability.id) == vector["capability_id"].as_str())
            .expect("Required inventory row");
        assert!(
            matches!(admitted.for_matched_unsupported(CORPUS,id,capability,binding.subject,true,true),
            Some(UnsupportedVectorPolicy::RequiredException {ticket}) if ticket.as_str()=="QSL-2049"),
            "genuine unsupported Refusal reaches public preflight admission"
        );
        assert!(
            admitted
                .for_matched_unsupported(CORPUS, id, capability, binding.subject, false, true)
                .is_none(),
            "owner-classified unsupported cannot excuse an oracle mismatch"
        );
        assert!(
            admitted
                .for_matched_unsupported(CORPUS, id, capability, binding.subject, false, false)
                .is_none(),
            "fixed refusal becoming success remains denied on the admitted wrapper"
        );
    }
}

#[test]
#[trace("FR-336-AC-15")]
fn policy_requires_exact_identity_oracle_agreement_and_consumer_unsupported_classification() {
    let value = policy(binding("required-exception"));
    let bindings = publication::policy(&value).expect("policy");
    let selected = bindings[0]
        .preflight(|_| Some(true))
        .expect("independent fixture's unsupported envelope");
    let capability = InventoryCapability {
        id: "V1-SRC-001",
        class: CapabilityClass::Required,
    };
    let subject = CorpusSubject {
        consumer_type: CorpusConsumerType::Language,
        operation: "compile",
    };
    let applied = selected
        .for_matched_unsupported(CORPUS, "one", capability, subject, true, true)
        .expect("exact matched unsupported vector");
    assert!(
        matches!(applied, UnsupportedVectorPolicy::RequiredException {ticket} if ticket.as_str()=="QSL-2049"),
        "exception stays a ticket-bearing gap, not a passed outcome"
    );
    let expected = json!({"category":"unsupported","code":"unsupported_operation","cause":"operation-not-routed"});
    for actual in [
        json!({"category":"success","value":true}),
        json!({"category":"unsupported","code":"unsupported_operation","cause":"different"}),
        json!({"category":"unsupported","code":"another_code","cause":"operation-not-routed"}),
    ] {
        assert!(
            selected
                .for_matched_unsupported(
                    CORPUS,
                    "one",
                    capability,
                    subject,
                    actual == expected,
                    true
                )
                .is_none(),
            "stale expected refusal or mismatch cannot gain permission"
        );
    }
    assert!(
        selected
            .for_matched_unsupported(CORPUS, "one", capability, subject, true, false)
            .is_none(),
        "ordinary invalid-input refusal is not unsupported"
    );
    assert!(
        selected
            .for_matched_unsupported(CORPUS, "absent", capability, subject, true, true)
            .is_none()
    );
    assert!(
        selected
            .for_matched_unsupported(
                "proposals/other.json",
                "one",
                capability,
                subject,
                true,
                true
            )
            .is_none()
    );
    assert!(
        !V1_CONFORMANCE_POLICY_BINDINGS
            .iter()
            .any(|row| row.vector_id == "one"),
        "unbound vector grants no exception"
    );
    let negative = policy(binding("intentional-negative"));
    let negative = publication::policy(&negative).expect("negative");
    let negative = negative[0]
        .preflight(|_| Some(true))
        .expect("independent fixture's unsupported envelope");
    assert!(
        matches!(
            negative.for_matched_unsupported(CORPUS, "one", capability, subject, true, true),
            Some(UnsupportedVectorPolicy::IntentionalNegative { .. })
        ),
        "negative grants only its policy arm, not positive coverage"
    );
    assert!(
        negative
            .for_matched_unsupported(CORPUS, "one", capability, subject, false, true)
            .is_none()
    );
}

#[test]
#[trace("FR-660-AC-8", "FR-336-AC-14")]
fn published_criterion_membership_checks_actual_rows_without_publishing_fr_files() {
    for criterion in ["FR-336-AC-14", "FR-660-AC-8"] {
        assert!(conformance_criterion_exists(criterion), "{criterion}");
    }
    for criterion in [
        "",
        "FR-336",
        "FR-336-AC-0",
        "FR-336-AC-014",
        "FR-336-AC-14\n",
        "fr-336-ac-14",
        "FR-999999-AC-1",
    ] {
        assert!(!conformance_criterion_exists(criterion), "{criterion:?}");
    }
    let authored =
        publication::criterion_ids(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("spec"))
            .expect("the standard's own authored criteria are readable");
    for criterion in &authored {
        assert!(conformance_criterion_exists(criterion), "{criterion}");
    }
    assert!(published_file("spec/objects/interfaces/FR-336-conformance-corpus.md").is_none());
    assert!(published_files("spec/objects/").next().is_none());

    let mut negative = policy(binding("intentional-negative"));
    assert!(check_references(&negative, &corpus()).is_ok());
    negative["bindings"][0]["policy"]["criterion"] = json!("FR-999999-AC-1");
    assert_eq!(
        check_references(&negative, &corpus())
            .expect_err("an absent criterion cannot reach operation-owner preflight")
            .code,
        publication::PublicationErrorCode::Criterion
    );
}

#[test]
#[trace("FR-660-AC-8")]
fn criterion_extraction_excludes_other_sections_examples_and_other_owners() {
    let authored = "# FR-336\n\n## Description\n\n| ID | Criteria | Verification |\n| --- | --- | --- |\n| FR-336-AC-1 | A mentioned row outside acceptance. | Test |\n\n```markdown\n## Acceptance Criteria\n| ID | Criteria | Verification |\n| --- | --- | --- |\n| FR-336-AC-2 | An example section. | Test |\n```\n\n## Acceptance Criteria\n\n| FR-336-AC-3 | A row without a table header. | Test |\n\n| ID | Criteria | Verification |\n| --- | --- | --- |\n| FR-336-AC-4 | The authored criterion. | Test |\n| FR-999-AC-5 | A different requirement. | Test |\n| FR-336-AC-06 | A malformed identity. | Test |\n\n~~~markdown\n| ID | Criteria | Verification |\n| --- | --- | --- |\n| FR-336-AC-7 | A fenced example table. | Test |\n~~~\n\n## Dependencies\n\n| ID | Criteria | Verification |\n| --- | --- | --- |\n| FR-336-AC-8 | A mentioned row after acceptance. | Test |\n";
    assert_eq!(
        publication::criterion_rows("FR-336-example.md", authored),
        BTreeSet::from(["FR-336-AC-4"])
    );
    assert!(publication::criterion_rows("FR-999-example.md", authored).contains("FR-999-AC-5"));
    assert!(!publication::criterion_rows("FR-999-example.md", authored).contains("FR-336-AC-4"));
    for file_name in [
        "TC-336-example.md",
        "FR-bad-example.md",
        "FR-336-example.json",
    ] {
        assert!(publication::criterion_rows(file_name, authored).is_empty());
    }
}

#[test]
#[trace("FR-660-AC-8", "FR-336-AC-14")]
fn criterion_row_addition_and_removal_change_generation_and_policy_admission_together() {
    let initial = "## Acceptance Criteria\n\n| ID | Criteria | Verification |\n| --- | --- | --- |\n| FR-336-AC-15 | Ground the deliberate negative. | Test |\n";
    let added = format!("{initial}| FR-336-AC-16 | An added criterion. | Test |\n");
    let removed =
        "## Acceptance Criteria\n\n| ID | Criteria | Verification |\n| --- | --- | --- |\n";
    let negative = policy(binding("intentional-negative"));
    let bindings = publication::policy(&negative).expect("closed intentional-negative binding");
    let corpus = corpus();
    for (text, expected_ids, expected_admission) in [
        (initial, vec!["FR-336-AC-15"], true),
        (added.as_str(), vec!["FR-336-AC-15", "FR-336-AC-16"], true),
        (removed, Vec::new(), false),
    ] {
        let criteria: BTreeSet<String> = publication::criterion_rows("FR-336-fixture.md", text)
            .into_iter()
            .map(str::to_owned)
            .collect();
        assert_eq!(
            criteria.iter().map(String::as_str).collect::<Vec<_>>(),
            expected_ids
        );
        let generated = publication::generated(&[], &[], &criteria);
        let expected_rows: String = expected_ids
            .iter()
            .map(|criterion| format!("{criterion:?},\n"))
            .collect();
        assert!(generated.ends_with(&format!(
            "static CONFORMANCE_CRITERIA: &[&str] = &[\n{expected_rows}];\n"
        )));
        let admission = publication::structural_references(
            &bindings,
            V1_CAPABILITIES,
            |path| (path == CORPUS).then(|| corpus.clone()),
            |criterion| criteria.contains(criterion),
        );
        if expected_admission {
            admission.expect("the authored grounding criterion is present");
        } else {
            assert_eq!(
                admission
                    .expect_err("removing the authored criterion invalidates the same binding")
                    .code,
                publication::PublicationErrorCode::Criterion
            );
        }
    }
}

/// Lists every `| FR-n-AC-m |` line outside fenced blocks in FR files for the
/// file's own FR number, without the publisher's section or table state.
fn authored_own_rows(directory: &std::path::Path, found: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(directory).expect("spec directory") {
        let path = entry.expect("spec entry").path();
        if path.is_dir() {
            authored_own_rows(&path, found);
            continue;
        }
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        let Some(number) = name
            .strip_prefix("FR-")
            .filter(|rest| name.ends_with(".md") && !rest.is_empty())
            .and_then(|rest| rest.split('-').next())
            .filter(|number| {
                !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
            })
        else {
            continue;
        };
        let prefix = format!("| FR-{number}-AC-");
        let mut fenced = false;
        for line in std::fs::read_to_string(&path).expect("spec file").lines() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                fenced = !fenced;
            } else if !fenced && line.starts_with(&prefix) {
                let id = line[2..].split(" |").next().unwrap_or("").trim();
                if id.len() > prefix.len() - 2
                    && id
                        .bytes()
                        .skip(prefix.len() - 2)
                        .all(|b| b.is_ascii_digit())
                {
                    found.insert(format!("{id} ({name})"));
                }
            }
        }
    }
}

#[test]
#[trace("FR-660-AC-8")]
fn every_authored_owner_criterion_row_is_published_not_silently_dropped() {
    let spec = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("spec");
    let published = publication::criterion_ids(&spec).expect("authored criteria");
    let mut authored = BTreeSet::new();
    authored_own_rows(&spec, &mut authored);
    let dropped: Vec<_> = authored
        .iter()
        .filter(|entry| !published.contains(entry.split(' ').next().unwrap_or("")))
        .collect();
    assert!(
        dropped.is_empty(),
        "criterion rows outside the Acceptance Criteria table are not published: {dropped:?}"
    );
}
