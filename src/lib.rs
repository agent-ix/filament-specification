// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Published standard files and authored qualification vectors, exposed by reference.
//!
//! Consumers read QSpec's package-selection vectors and
//! the native diagnostics catalog through these constants instead of holding copies. The crate carries the
//! exact authored bytes, plus the typed [`QUALIFICATION_VECTORS`] table that
//! `build.rs` generates from the authored test-case rows.

use ix_trace_rs::implements;

pub mod conformance_policy;

pub use conformance_policy::{
    CapabilityClass, ConformancePolicyBinding, CorpusConsumerType, CorpusSubject,
    InventoryCapability, PolicyPreflightError, PreflightedPolicyBinding, TicketKey,
    UnsupportedVectorPolicy,
};

/// The exact authored V1 inventory, also available through `published_file`.
pub const V1_CAPABILITY_INVENTORY: &str = include_str!("../docs/v1-capability-inventory.md");

/// The closed document type of the standard-owned unsupported-vector policy.
pub const CONFORMANCE_POLICY_VERSION: &str = "filament.conformance-policy/v1";

include!(concat!(env!("OUT_DIR"), "/conformance_policy.rs"));

/// Tests exact acceptance-criterion membership in this pinned standard.
///
/// Only authored rows in their owning FR's acceptance-criteria table enter
/// this generated set. Malformed, absent and merely mentioned IDs return false.
/// Policy readers validate raw intentional-negative criteria with this query
/// before operation-owned binding preflight; it grants no policy permission.
#[must_use]
#[implements("FR-660-AC-8")]
pub fn conformance_criterion_exists(criterion: &str) -> bool {
    CONFORMANCE_CRITERIA.binary_search(&criterion).is_ok()
}

/// `proposals/filament-v1/definitions/complete-value-selection-vectors.json`:
/// the accepted, refused and ordering vectors for the complete-value
/// package selection.
pub const COMPLETE_VALUE_SELECTION_VECTORS: &str =
    include_str!("../proposals/filament-v1/definitions/complete-value-selection-vectors.json");

/// `proposals/filament-v1/definitions/native-diagnostics.md`: the
/// `filament.native.diagnostics/v1` interpretation catalog document.
pub const NATIVE_DIAGNOSTICS: &str =
    include_str!("../proposals/filament-v1/definitions/native-diagnostics.md");

/// The complete `acme/colors` Semantic IR 2.0.0 model with the two nullary
/// `Color` cases, exposed for consumers' enum-comparison inputs.
pub const ACME_COLORS_DOMAIN_PACKAGE: &str =
    include_str!("../proposals/checked-package-v2/domain-package-acme-colors.json");

/// Native source selecting [`ACME_COLORS_DOMAIN_PACKAGE`] and declaring both
/// truth arms of equality and inequality over `Red` and `Green`. These are
/// authored input bytes, not a recorded runtime or generated-code agreement.
pub const ACME_COLORS_COMPARISON_SOURCE: &str =
    include_str!("../proposals/checked-package-v2/model-enum-comparison.native");

/// `proposals/filament-v1/definitions/value-accounting-charge-point-vectors.json`:
/// the complete charge-point spelling list of `filament.value.accounting/v1`'s
/// ordered table, with spellings the table does not declare. A kernel compares
/// its own `ChargePoint` set with this list.
pub const VALUE_ACCOUNTING_CHARGE_POINT_VECTORS: &str =
    include_str!("../proposals/filament-v1/definitions/value-accounting-charge-point-vectors.json");

/// `proposals/filament-v1/definitions/value-accounting-limit-kind-vectors.json`:
/// the complete `ScalarLimitsV1` counter spelling list of
/// `filament.value.accounting/v1`, in field order, with spellings that are not
/// `ScalarLimitsV1` counters. It does not cover the `limit_kind` values of
/// `PopulationAdmissionLimitsV1` or `ModelNormalizationLimitsV1`. A kernel compares its own
/// `LimitKind` set with this list.
pub const VALUE_ACCOUNTING_LIMIT_KIND_VECTORS: &str =
    include_str!("../proposals/filament-v1/definitions/value-accounting-limit-kind-vectors.json");

/// A test case whose authored vector table is exported.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TestCase {
    /// `spec/test-cases/TC-185-exact-decimal-semantics.md`.
    Tc185,
    /// `spec/test-cases/TC-186-text-and-enum-identity-semantics.md`.
    Tc186,
    /// `spec/test-cases/TC-187-quantity-and-unit-conversion.md`.
    Tc187,
    /// `spec/test-cases/TC-192-integer-division-profiles.md`.
    Tc192,
    /// `spec/test-cases/TC-193-ieee-exceptional-and-rounding-profiles.md`.
    Tc193,
}

impl TestCase {
    /// Every exported test case, in id order.
    pub const ALL: [TestCase; 5] = [
        TestCase::Tc185,
        TestCase::Tc186,
        TestCase::Tc187,
        TestCase::Tc192,
        TestCase::Tc193,
    ];

    /// The authored test-case id, for example `TC-185`.
    pub const fn id(self) -> &'static str {
        match self {
            TestCase::Tc185 => "TC-185",
            TestCase::Tc186 => "TC-186",
            TestCase::Tc187 => "TC-187",
            TestCase::Tc192 => "TC-192",
            TestCase::Tc193 => "TC-193",
        }
    }
}

/// One authored vector row of a test case's `Vector` table. The text fields
/// are the authored cells, trimmed; nothing is interpreted or re-spelled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QualificationVector {
    /// The test case the row belongs to.
    pub test_case: TestCase,
    /// The authored vector id, for example `D01` or `DIV-08`.
    pub id: &'static str,
    /// The authored operation, inputs, profile or domain cell.
    pub inputs: &'static str,
    /// The authored expected value, disposition, bits or result cell.
    pub expected: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/vectors.rs"));

include!(concat!(env!("OUT_DIR"), "/published_files.rs"));

/// Returns the exact bytes of one published file under `proposals/` or
/// `spec/test-cases/`, or the authoritative `docs/v1-capability-inventory.md`.
///
/// `path` is repository-relative, for example
/// `proposals/checked-package-v2/schema.json` or
/// `spec/test-cases/TC-210-finite-simulation-reproducibility.md`. Paths outside
/// those trees and that one inventory path, and paths that name no published
/// file, return `None`.
#[implements("FR-660-AC-1", "FR-660-AC-6", "FR-660-AC-7")]
pub fn published_file(path: &str) -> Option<&'static [u8]> {
    PUBLISHED_FILES
        .iter()
        .find_map(|(published_path, bytes)| (*published_path == path).then_some(*bytes))
}

/// Lists the published files whose repository-relative paths start with
/// `prefix`, in lexicographic path order.
#[implements("FR-660-AC-1", "FR-660-AC-6", "FR-660-AC-7")]
pub fn published_files(prefix: &str) -> impl Iterator<Item = (&'static str, &'static [u8])> + '_ {
    PUBLISHED_FILES
        .iter()
        .copied()
        .filter(move |(path, _)| path.starts_with(prefix))
}

/// The authored vectors of one test case, in authored order.
pub fn vectors_of(test_case: TestCase) -> impl Iterator<Item = &'static QualificationVector> {
    QUALIFICATION_VECTORS
        .iter()
        .filter(move |v| v.test_case == test_case)
}
