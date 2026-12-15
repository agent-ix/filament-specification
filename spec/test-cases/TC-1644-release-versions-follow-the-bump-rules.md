---
id: TC-1644
title: "The resolved standard dependency carries a version promise"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-660
    type: verifies
---

# TC-1644: The resolved standard dependency carries a version promise

## Description

Verify, offline, that a consumer resolves the standard through each allowed source form and that version checks match the source form. Scope: FR-660-AC-5.

## Test Procedure

Run `cargo metadata --locked --offline --format-version 1` in consumer fixtures whose manifest pins `filament-specification-qualification` by (1) a release `tag`, (2) a full commit SHA with `rev` for a required upstream change landed before its next release, and (3) a registry version requirement. For the tagged fixture, compare the resolved package version to the tag without its leading `v`. For the registry fixture, verify the resolved version satisfies the manifest requirement. Repeat with a shortened `rev` and with `branch = "main"`.

## Expected Results

- The tagged source resolves with package version `X.Y.Z` equal to its `vX.Y.Z` tag.
- The full-commit `rev` source resolves to that exact commit; no release-tag/version equality is required for it.
- The registry source resolves to a package version satisfying its manifest version requirement; no git tag equality is required.
- The shortened `rev` and `branch` sources fail, naming the dependency.
