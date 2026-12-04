// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Build-time publication checks for FR-336 and FR-660, also exercised directly
//! by qualification tests. Native unsupported classification remains consumer-
//! owned: a corpus RefusalDisposition does not encode its outcome category.

use std::collections::BTreeSet;
use std::fmt::{self, Write as _};
use std::path::Path;

use serde_json::{Map, Value};

use ix_trace_rs::implements;

use crate::conformance_policy::{
    CapabilityClass, ConformancePolicyBinding, CorpusConsumerType, CorpusSubject,
    InventoryCapability, TicketKey, UnsupportedVectorPolicy,
};

/// Distinct publication defects; callers never classify display strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PublicationErrorCode {
    Inventory,
    DuplicateCapability,
    Shape,
    Version,
    Ticket,
    Criterion,
    DuplicateBinding,
    Corpus,
    Vector,
    Capability,
    Subject,
    IntegrityException,
    CompletedOutcome,
}

/// A build-time contract error with its offending member or identity.
#[derive(Debug)]
pub struct PublicationError {
    pub code: PublicationErrorCode,
    pub at: String,
}

impl fmt::Display for PublicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.code, self.at)
    }
}

impl std::error::Error for PublicationError {}

fn error(code: PublicationErrorCode, at: &str) -> PublicationError {
    PublicationError {
        code,
        at: at.to_owned(),
    }
}

/// Reads inventory rows without interpreting their descriptions or origins.
#[implements("FR-660-AC-7")]
pub fn inventory(text: &str) -> Result<Vec<InventoryCapability<'_>>, PublicationError> {
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    for line in text.lines().filter(|line| line.starts_with("| V1-")) {
        let cells: Vec<_> = line.trim_matches('|').trim().split(" | ").collect();
        let [id, _, class, _] = cells.as_slice() else {
            return Err(error(PublicationErrorCode::Inventory, line));
        };
        let class = match *class {
            "Required" => CapabilityClass::Required,
            "Integrity" => CapabilityClass::Integrity,
            _ => return Err(error(PublicationErrorCode::Inventory, id)),
        };
        if !seen.insert(*id) {
            return Err(error(PublicationErrorCode::DuplicateCapability, id));
        }
        result.push(InventoryCapability { id, class });
    }
    if result.is_empty() {
        return Err(error(PublicationErrorCode::Inventory, "empty inventory"));
    }
    Ok(result)
}

#[implements("FR-336-AC-13")]
fn object<'a>(
    value: &'a Value,
    members: &[&str],
) -> Result<&'a Map<String, Value>, PublicationError> {
    let object = value
        .as_object()
        .ok_or_else(|| error(PublicationErrorCode::Shape, "object"))?;
    if object.len() != members.len() || members.iter().any(|name| !object.contains_key(*name)) {
        return Err(error(PublicationErrorCode::Shape, "object members"));
    }
    Ok(object)
}

#[implements("FR-336-AC-13")]
fn string<'a>(object: &'a Map<String, Value>, member: &str) -> Result<&'a str, PublicationError> {
    object
        .get(member)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .ok_or_else(|| error(PublicationErrorCode::Shape, member))
}

#[implements("FR-336-AC-13")]
fn criterion_id(value: &str) -> bool {
    let Some((requirement, ac)) = value.strip_prefix("FR-").and_then(|s| s.split_once("-AC-"))
    else {
        return false;
    };
    !requirement.is_empty()
        && requirement.bytes().all(|byte| byte.is_ascii_digit())
        && matches!(ac.as_bytes().first(), Some(b'1'..=b'9'))
        && ac.bytes().all(|byte| byte.is_ascii_digit())
}

/// Extracts the owning FR's acceptance-table identities, excluding examples
/// and tables in other sections.
#[implements("FR-660-AC-8")]
pub fn criterion_rows<'a>(file_name: &str, text: &'a str) -> BTreeSet<&'a str> {
    let Some((number, _)) = file_name
        .strip_prefix("FR-")
        .filter(|name| name.ends_with(".md"))
        .and_then(|name| name.split_once('-'))
    else {
        return BTreeSet::new();
    };
    if number.is_empty() || !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return BTreeSet::new();
    }
    let owner = format!("FR-{number}-AC-");
    let mut result = BTreeSet::new();
    let mut acceptance = false;
    let mut table = false;
    let mut fence = None;
    for line in text.lines() {
        let trimmed = line.trim_start();
        let marker = trimmed.as_bytes().first().copied();
        let fence_length = trimmed
            .bytes()
            .take_while(|byte| Some(*byte) == marker)
            .count();
        if let Some((fenced_marker, length)) = fence {
            if marker == Some(fenced_marker)
                && fence_length >= length
                && trimmed[fence_length..].trim().is_empty()
            {
                fence = None;
            }
            continue;
        }
        if matches!(marker, Some(b'`' | b'~')) && fence_length >= 3 {
            fence = marker.map(|marker| (marker, fence_length));
            table = false;
            continue;
        }
        if line.starts_with("# ") || line.starts_with("## ") {
            acceptance = line == "## Acceptance Criteria";
            table = false;
            continue;
        }
        if !acceptance {
            continue;
        }
        let Some(row) = line.strip_prefix('|') else {
            table = false;
            continue;
        };
        let mut cells = row.split('|').map(str::trim);
        let Some(id) = cells.next() else {
            continue;
        };
        if id == "ID" {
            table = cells.next() == Some("Criteria") && cells.next() == Some("Verification");
            continue;
        }
        if table && id.starts_with(&owner) && criterion_id(id) {
            result.insert(id);
        }
    }
    result
}

/// Reads authored criterion rows once for publication checks and generated
/// package membership. A missing source cannot silently publish a partial set.
#[implements("FR-660-AC-8")]
pub fn criterion_ids(directory: &Path) -> std::io::Result<BTreeSet<String>> {
    let mut result = BTreeSet::new();
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            result.extend(criterion_ids(&entry.path())?);
        } else if kind.is_file() {
            let name = entry.file_name();
            let Some(name) = name
                .to_str()
                .filter(|name| name.starts_with("FR-") && name.ends_with(".md"))
            else {
                continue;
            };
            let text = std::fs::read_to_string(entry.path())?;
            result.extend(criterion_rows(name, &text).into_iter().map(str::to_owned));
        }
    }
    Ok(result)
}

/// Decodes the closed policy into the same borrowed types the library exposes.
#[implements("FR-336-AC-13", "FR-336-AC-14")]
pub fn policy(value: &Value) -> Result<Vec<ConformancePolicyBinding<'_>>, PublicationError> {
    let root = object(value, &["contract_version", "bindings"])?;
    if string(root, "contract_version")? != "filament.conformance-policy/v1" {
        return Err(error(PublicationErrorCode::Version, "contract_version"));
    }
    let rows = root["bindings"]
        .as_array()
        .ok_or_else(|| error(PublicationErrorCode::Shape, "bindings"))?;
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    for row in rows {
        let row = object(
            row,
            &["corpus", "vector_id", "capability_id", "subject", "policy"],
        )?;
        let corpus = string(row, "corpus")?;
        let vector_id = string(row, "vector_id")?;
        if !seen.insert((corpus, vector_id)) {
            return Err(error(PublicationErrorCode::DuplicateBinding, vector_id));
        }
        let subject = object(&row["subject"], &["consumer_type", "operation"])?;
        let consumer_type = CorpusConsumerType::parse(string(subject, "consumer_type")?)
            .ok_or_else(|| error(PublicationErrorCode::Subject, "consumer_type"))?;
        let raw_policy = row["policy"]
            .as_object()
            .ok_or_else(|| error(PublicationErrorCode::Shape, "policy"))?;
        let kind = string(raw_policy, "kind")?;
        let members = match kind {
            "required-exception" => &["kind", "ticket"][..],
            "intentional-negative" => &["kind", "ticket", "criterion"][..],
            _ => return Err(error(PublicationErrorCode::Shape, "policy.kind")),
        };
        let raw_policy = object(&row["policy"], members)?;
        let ticket = TicketKey::parse(string(raw_policy, "ticket")?)
            .ok_or_else(|| error(PublicationErrorCode::Ticket, "policy.ticket"))?;
        let policy = match kind {
            "required-exception" => UnsupportedVectorPolicy::RequiredException { ticket },
            "intentional-negative" => {
                let criterion = string(raw_policy, "criterion")?;
                if !criterion_id(criterion) {
                    return Err(error(PublicationErrorCode::Criterion, criterion));
                }
                UnsupportedVectorPolicy::IntentionalNegative { ticket, criterion }
            }
            _ => unreachable!("kind checked above"),
        };
        result.push(ConformancePolicyBinding {
            corpus,
            vector_id,
            capability_id: string(row, "capability_id")?,
            subject: CorpusSubject {
                consumer_type,
                operation: string(subject, "operation")?,
            },
            policy,
        });
    }
    Ok(result)
}

/// Validates structural package references for metadata publication, not
/// execution admission. RefusalDisposition has no outcome category; emitted
/// metadata must pass the public `ConformancePolicyBinding::preflight` stage
/// using the operation owner's classifier before any vector executes.
#[implements("FR-336-AC-14")]
pub fn structural_references(
    bindings: &[ConformancePolicyBinding<'_>],
    inventory: &[InventoryCapability<'_>],
    corpus_file: impl Fn(&str) -> Option<Value>,
    criterion_exists: impl Fn(&str) -> bool,
) -> Result<(), PublicationError> {
    for binding in bindings {
        let capability = inventory
            .iter()
            .find(|entry| entry.id == binding.capability_id)
            .ok_or_else(|| error(PublicationErrorCode::Capability, binding.capability_id))?;
        let corpus = corpus_file(binding.corpus)
            .ok_or_else(|| error(PublicationErrorCode::Corpus, binding.corpus))?;
        if corpus["contract_version"] != "filament.conformance-corpus/v1" {
            return Err(error(PublicationErrorCode::Corpus, binding.corpus));
        }
        let vectors = corpus["vectors"]
            .as_array()
            .ok_or_else(|| error(PublicationErrorCode::Corpus, binding.corpus))?;
        let mut matching = vectors
            .iter()
            .filter(|vector| vector["id"].as_str() == Some(binding.vector_id));
        let vector = matching
            .next()
            .ok_or_else(|| error(PublicationErrorCode::Vector, binding.vector_id))?;
        if matching.next().is_some() {
            return Err(error(PublicationErrorCode::Vector, binding.vector_id));
        }
        if vector["capability_id"].as_str() != Some(binding.capability_id) {
            return Err(error(PublicationErrorCode::Capability, binding.vector_id));
        }
        let subject = &vector["subject"];
        if subject["consumer_type"]
            .as_str()
            .and_then(CorpusConsumerType::parse)
            != Some(binding.subject.consumer_type)
            || subject["operation"].as_str() != Some(binding.subject.operation)
        {
            return Err(error(PublicationErrorCode::Subject, binding.vector_id));
        }
        match vector["expected"]["disposition"].as_str() {
            Some("refusal") => {}
            Some("value") if vector["expected"]["value"]["category"] == "unsupported" => {}
            _ => {
                return Err(error(
                    PublicationErrorCode::CompletedOutcome,
                    binding.vector_id,
                ));
            }
        }
        match binding.policy {
            UnsupportedVectorPolicy::RequiredException { .. }
                if capability.class != CapabilityClass::Required =>
            {
                return Err(error(
                    PublicationErrorCode::IntegrityException,
                    binding.vector_id,
                ));
            }
            UnsupportedVectorPolicy::IntentionalNegative { criterion, .. }
                if !criterion_exists(criterion) =>
            {
                return Err(error(PublicationErrorCode::Criterion, criterion));
            }
            _ => {}
        }
    }
    Ok(())
}

/// Emits borrowed static views; the authored Markdown and JSON remain the only
/// maintained data, and no inventory population count is embedded.
#[implements("FR-660-AC-7", "FR-660-AC-8", "FR-336-AC-13")]
pub fn generated(
    inventory: &[InventoryCapability<'_>],
    bindings: &[ConformancePolicyBinding<'_>],
    criteria: &BTreeSet<String>,
) -> String {
    let mut out = String::from(
        "/// Every authored V1 inventory row, in authored order.\npub static V1_CAPABILITIES: &[InventoryCapability<'static>] = &[\n",
    );
    for entry in inventory {
        writeln!(
            out,
            "InventoryCapability {{ id: {:?}, class: CapabilityClass::{:?} }},",
            entry.id, entry.class
        )
        .expect("write string");
    }
    out.push_str("];\n/// Authored ticket-binding metadata, requiring operation-owned preflight before execution.\n/// An empty table grants no unsupported exemption.\npub static V1_CONFORMANCE_POLICY_BINDINGS: &[ConformancePolicyBinding<'static>] = &[\n");
    for binding in bindings {
        let policy = match binding.policy {
            UnsupportedVectorPolicy::RequiredException { ticket } => format!(
                "UnsupportedVectorPolicy::RequiredException {{ ticket: TicketKey({:?}) }}",
                ticket.as_str()
            ),
            UnsupportedVectorPolicy::IntentionalNegative { ticket, criterion } => format!(
                "UnsupportedVectorPolicy::IntentionalNegative {{ ticket: TicketKey({:?}), criterion: {criterion:?} }}",
                ticket.as_str()
            ),
        };
        writeln!(out, "ConformancePolicyBinding {{ corpus: {:?}, vector_id: {:?}, capability_id: {:?}, subject: CorpusSubject {{ consumer_type: CorpusConsumerType::{:?}, operation: {:?} }}, policy: {policy} }},", binding.corpus, binding.vector_id, binding.capability_id, binding.subject.consumer_type, binding.subject.operation).expect("write string");
    }
    out.push_str("];\n");
    out.push_str("static CONFORMANCE_CRITERIA: &[&str] = &[\n");
    for criterion in criteria {
        writeln!(out, "{criterion:?},").expect("write string");
    }
    out.push_str("];\n");
    out
}
