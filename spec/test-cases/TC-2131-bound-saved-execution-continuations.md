---
id: TC-2131
title: "Bound saved execution continuation memory"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/NFR-130
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-323
    type: verifies
---
# TC-2131: Bound saved execution continuation memory

## Description

Verify the FSL reference continuation envelope and that every admitted
interpreted task or registered host body declares a demonstrated worst-case
saved footprint, including out-of-line backing, before plan selection or body
factory invocation.

## Test Procedure

Exercise tasks and registered host bodies at the admitted envelope, below it,
and above it. Repeat with a missing declaration, an unverified declaration,
out-of-line backing omitted from the declaration, and variable payload
attributed to its admitted occurrence/span/bulk capacity. Observe preflight
ordering, retained capacity, accounting counters, and public diagnostic shape.

## Expected Results

| Case | Expected result |
| --- | --- |
| 32 bytes per admitted live occurrence plus 256 bytes per live frame; 128 bytes reserved for continuation metadata | Admitted at the reference envelope; fixed-size metadata and handles fit within the reservation. |
| Missing, unverified or over-envelope declaration | Refused at preflight before selecting the plan or invoking a body factory. |
| Out-of-line continuation backing omitted from the declared maximum | Refused at preflight; no task or host body is invoked. |
| Variable payload charged to its admitted occurrence/span/bulk capacity | Admitted only within that existing capacity. |
| Continuation accounting | No new debit or public byte-limit stop is introduced; existing paid spans and bulk grants remain the only applicable accounting. |

## Oracle

The reference envelope and declaration requirements in NFR-130 are the oracle.
The test records actual preflight order and factory invocation count; it does not
infer a bound from live-frame count alone.
