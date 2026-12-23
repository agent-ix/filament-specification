---
id: TC-001
title: "Represent all six verification artifact roles"
type: TC
relationships:
  - target: "ix://agent-ix/filament-specification/FR-017"
    type: verifies
---
# TC-001: Represent all six verification artifact roles

## Description

Accepted portable contract control for FR-017-AC-1 using six separately
identified artifacts and exact artifact references. This artifact does not claim executed portfolio coverage.

## Test Procedure

For each of trace, fault-model, review-procedure, oracle, observation and
review-disposition, validate a current producer's 2-draft envelope with the
eight-member 3-draft reference against the published schema. Include artifacts
with populated semantic metadata and artifacts with explicit null language,
null semantic profile and an empty feature set. Submit each envelope to the
consumer's same-role selection. An omitted role fails setup.

## Expected Results

All six shapes validate and each exact role matches. Record structural
validation and consumer role selection as separate observations.
