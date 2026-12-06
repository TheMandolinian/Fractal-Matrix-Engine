# Phase 013 — Primary Trunk Declaration Contract

Status: **IMPLEMENTED**

Implementation merge anchor:

`e4cdd25`

Documentation merge anchor:

`PENDING_AFTER_DOCUMENTATION_MERGE`

Anchor repair merge:

`PENDING_AFTER_ANCHOR_REPAIR_MERGE`

## Implemented Scope

- Profile FME-PRIMARY-TRUNK-DECLARATION-V1.
- Typed PrimaryTrunkDeclarationV1.
- Historical Stable SRA Identity preservation.
- Nonempty opaque declaration material.
- Deterministic path and material rejection.
- Private fields and deterministic value semantics.
- Normative conformance specification.
- Dedicated regression audit and baseline integration.

## Verification Evidence

- Workspace tests: 72 passed.
- New behavioral tests: 7.
- New compile-fail tests: 2.
- Regression audits: 10 passed.
- Clippy warnings: 0.
- Implementation PR: #29.
- PR CI: PASS (27 seconds).
- Main-push CI: PASS (29 seconds).
- Implementation changes: 6 files, 307 insertions.

## Architectural Boundaries

Prospective declaration != accepted declaration

Declaration material != canonical wire representation

Stable SRA Identity != structural authorization

Declaration equality != Stable Authority Identity

Declaration construction != operational materialization

## Limitations

Declaration material remains opaque and noncanonical.
The regression audit provides targeted static checks,
not exhaustive semantic verification.

No new dependencies or cryptographic operations.

## Next Phase

Phase 014 — Topology Address Descriptor Canonical Contract.
