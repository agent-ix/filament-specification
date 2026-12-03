// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Standard-owned inventory and unsupported-policy views (FR-336, FR-660).

use ix_trace_rs::implements;

/// The closed scope classification authored by the V1 inventory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapabilityClass {
    /// Product behavior required within its applicable scope.
    Required,
    /// Required rejection or authority-preservation behavior.
    Integrity,
}

/// One row generated from the authoritative V1 inventory Markdown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InventoryCapability<'a> {
    /// The exact authored capability identity.
    pub id: &'a str,
    /// Product or integrity scope, independent of vector class and outcome.
    pub class: CapabilityClass,
}

/// An issue identity, checked against the policy contract's ticket grammar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TicketKey<'a>(pub(crate) &'a str);

impl<'a> TicketKey<'a> {
    /// Admits exactly `[A-Z][A-Z0-9]*-[1-9][0-9]*`.
    #[implements("FR-336-AC-13")]
    pub fn parse(value: &'a str) -> Option<Self> {
        let (team, number) = value.split_once('-')?;
        let mut team_bytes = team.bytes();
        if !team_bytes.next()?.is_ascii_uppercase()
            || !team_bytes.all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
            || !matches!(number.as_bytes().first(), Some(b'1'..=b'9'))
            || !number.bytes().all(|byte| byte.is_ascii_digit())
        {
            return None;
        }
        Some(Self(value))
    }

    /// The exact validated issue key; no tracker state is attached.
    #[implements("FR-336-AC-13")]
    pub const fn as_str(self) -> &'a str {
        self.0
    }
}

/// The closed ConsumerType vocabulary owned by the corpus schema.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CorpusConsumerType {
    /// Language compilation.
    Language,
    /// Runtime execution.
    Runtime,
    /// Monitoring.
    Monitor,
    /// Analyzer or backend execution.
    AnalyzerBackend,
    /// Tool operation.
    Tool,
    /// A consuming system's integration.
    ConsumingSystem,
}

impl CorpusConsumerType {
    /// Decodes the corpus schema's existing wire spellings.
    #[implements("FR-336-AC-13")]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "language" => Some(Self::Language),
            "runtime" => Some(Self::Runtime),
            "monitor" => Some(Self::Monitor),
            "analyzer/backend" => Some(Self::AnalyzerBackend),
            "tool" => Some(Self::Tool),
            "consuming-system" => Some(Self::ConsumingSystem),
            _ => None,
        }
    }
}

/// The existing corpus Subject shape, shared by typed policy bindings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CorpusSubject<'a> {
    /// The corpus-owned consumer category.
    pub consumer_type: CorpusConsumerType,
    /// The operation identity, preserved exactly rather than reclassified.
    pub operation: &'a str,
}

/// The reviewed meaning of a binding for an exactly matched unsupported result.
///
/// Consumers establish unsupported classification through their operation's
/// existing typed outcome/catalog and compare the entire oracle first. This
/// type is policy metadata, not a native outcome or qualification report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnsupportedVectorPolicy<'a> {
    /// A known gap that never establishes complete qualification.
    RequiredException {
        /// The exact vector's issue identity.
        ticket: TicketKey<'a>,
    },
    /// A deliberate negative that grants no positive-coverage evidence.
    IntentionalNegative {
        /// The exact vector's issue identity; a criterion cannot replace it.
        ticket: TicketKey<'a>,
        /// The pinned standard criterion grounding the deliberate rejection.
        criterion: &'a str,
    },
}

/// One exact corpus/vector policy binding, generated from the published policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConformancePolicyBinding<'a> {
    /// Repository-relative path of the published corpus document.
    pub corpus: &'a str,
    /// Exact vector identity within that corpus.
    pub vector_id: &'a str,
    /// Exact authoritative inventory capability identity.
    pub capability_id: &'a str,
    /// Exact subject of the bound vector.
    pub subject: CorpusSubject<'a>,
    /// Ticket-bearing policy; absence of a binding grants no exemption.
    pub policy: UnsupportedVectorPolicy<'a>,
}

impl<'a> ConformancePolicyBinding<'a> {
    /// Performs consumer preflight before any bound vector executes.
    ///
    /// The classifier uses the operation owner's existing typed expected-
    /// outcome/catalog decoder for this exact binding. Unknown classification
    /// fails closed. Shape and reference validation precede this stage; the
    /// generated table contains metadata, not preflight-admitted bindings.
    #[implements("FR-336-AC-14", "FR-336-AC-15")]
    pub fn preflight(
        &self,
        classify_expected: impl FnOnce(&Self) -> Option<bool>,
    ) -> Result<PreflightedPolicyBinding<'a>, PolicyPreflightError> {
        match classify_expected(self) {
            Some(true) => Ok(PreflightedPolicyBinding { binding: *self }),
            Some(false) => Err(PolicyPreflightError::NotUnsupported),
            None => Err(PolicyPreflightError::Unclassified),
        }
    }
}

/// A policy binding admitted by its operation owner's expected-outcome
/// classifier before execution. Only `ConformancePolicyBinding::preflight`
/// constructs this stage; raw published metadata cannot grant an exemption.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreflightedPolicyBinding<'a> {
    binding: ConformancePolicyBinding<'a>,
}

/// A failed operation-owned expected-outcome classification during preflight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolicyPreflightError {
    /// The owner classified this as an ordinary refusal or completed result.
    NotUnsupported,
    /// No owner classification was available; no vector may execute with it.
    Unclassified,
}

impl std::fmt::Display for PolicyPreflightError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NotUnsupported => "policy target is not an unsupported outcome",
            Self::Unclassified => "policy target lacks operation-owned classification",
        })
    }
}

impl std::error::Error for PolicyPreflightError {}

impl<'a> PreflightedPolicyBinding<'a> {
    /// Returns this binding's policy only for its exact matched unsupported vector.
    ///
    /// The consumer obtains `oracle_matches` from its existing complete oracle
    /// comparison, and `actual_unsupported` from the operation's existing typed
    /// outcome/catalog. Neither is inferred from this metadata. Missing vectors,
    /// primary rows or execution cannot call this method as a coverage substitute.
    /// Expected-outcome classification has already passed public preflight.
    #[implements("FR-336-AC-15")]
    pub fn for_matched_unsupported(
        &self,
        corpus: &str,
        vector_id: &str,
        capability: InventoryCapability<'_>,
        subject: CorpusSubject<'_>,
        oracle_matches: bool,
        actual_unsupported: bool,
    ) -> Option<UnsupportedVectorPolicy<'a>> {
        let binding = self.binding;
        if !oracle_matches
            || !actual_unsupported
            || binding.corpus != corpus
            || binding.vector_id != vector_id
            || binding.capability_id != capability.id
            || binding.subject != subject
            || matches!(
                (capability.class, binding.policy),
                (
                    CapabilityClass::Integrity,
                    UnsupportedVectorPolicy::RequiredException { .. }
                )
            )
        {
            return None;
        }
        Some(binding.policy)
    }
}
