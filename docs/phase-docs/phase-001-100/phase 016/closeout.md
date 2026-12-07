# Phase 016 — Canonical Prospective Structural Operation Contract

Status: **SEALED**

Implementation merge anchor:

`bd61123`

Documentation merge anchor:

`b18fb91`

Anchor repair merge:

`5609095`

## Objective

Establish deterministic canonical encoding of prospective
Primary Trunk structural operations through composition
of validated Phase 015 identity material.

Operation construction and encoding do not establish
authorization, structural acceptance, operational
materialization, or accepted history.

## Whitepaper Authority

Sections 10.1–10.7, 17.9–17.10, 19.5, 52.4–52.8,
52.13–52.20, 53.2, 114, 116, 127, and 145.

The whitepaper establishes architectural requirements.

The Phase 016 versioned specification establishes
the exact baseline FMEO canonical representation.

## Scope Reconciliation

The original candidate phase anticipated replayable
structural transitions.

Reconnaissance established that authorization,
accepted structural authority, operational profile
validation, and other required dependencies remain
unimplemented.

Phase 016 was therefore narrowed to canonical
prospective structural operation encoding.

No accepted structural transition is implemented.

## Implemented Scope

- Profile FME-STRUCTURAL-OPERATION-V1.
- Typed StructuralOperationV1.
- Typed StructuralOperationErrorV1.
- Validated Primary Trunk identity material retention.
- Versioned canonical FMEO encoding.
- Explicit operation discriminator.
- Exact nested FMEI payload preservation.
- Immutable operation material access.
- Deterministic operation value semantics.
- Private operation fields.
- Typed encoding error propagation.
- Behavioral and compile-fail coverage.
- Normative conformance specification.
- Secondary Python reference reproduction.
- Dedicated regression audit and baseline integration.

## Canonical Operation Composition

Validated prospective Primary Trunk identity material
    -> sealed Phase 015 canonical FMEI encoding
    -> Phase 016 canonical FMEO encoding

The FMEO representation contains:

- Four-byte FMEO magic.
- Wire version 1.
- Length-prefixed operation profile identifier.
- Operation discriminator 0x01.
- Length-prefixed complete canonical FMEI payload.

Variable-length components use unsigned 64-bit
big-endian length prefixes.

No normalization, alternate ordering, implicit
padding, or trailing bytes are introduced.

The complete historical identity material is
retained without reinterpretation.

## Dependency Boundary

The production encoder reuses the existing Phase 015
encode_authority_identity_material operation.

No additional identity digest calculation is required.

No new workspace crate, third-party dependency,
cryptographic domain, digest suite, or commitment
profile is introduced.

Cargo.toml and Cargo.lock remain unchanged.

All previously sealed production modules remain
unchanged.

All twelve previous regression audits remain unchanged.

The repository baseline orchestrator is extended
to require and execute the Phase 016 regression audit.

## Verification Evidence

- Workspace tests: 118 passed.
- New behavioral and conformance tests: 11.
- New compile-fail tests: 2.
- Positive operation conformance vectors: 30.
- Inherited malformed identity input cases: 7.
- Regression audits: 13 passed.
- Repository baseline audit: PASS.
- Locked workspace compilation: PASS.
- Formatting and staged whitespace checks: PASS.
- Compiler warnings: 0.
- Clippy warnings: 0.
- Depth-512 topology encoding: PASS.
- All four historical/identity suite combinations: PASS.
- Historical identity preservation: PASS.
- Exact nested FMEI preservation: PASS.
- Rust and secondary Python byte agreement: PASS.
- Implementation PR: #41.
- Implementation PR CI: PASS (28 seconds).
- Implementation PR CI run: 47739560268.
- Implementation main-push CI: PASS.
- Implementation main-push CI run: 47739935845.
- Implementation changed files: 8.
- Implementation insertions: 1499.
- Implementation deletions: 0.

Verified implementation tree:

`87581a00016a4d9e65487af399d7eecef2aacb55`

Original implementation commit:

`2e980134f01b3b3134b793bfef1dda504b3a70d1`

Implementation squash merge:

`bd61123fff7705faad5cc06e618669d8d41472ea`

The implementation commit and squash merge retain
the same verified implementation tree.

## Implementation Growth

- Production Rust module: 122 lines.
- Rust public API extension: 7 lines.
- Rust integration test module: 410 lines.
- Total Rust: +539 net lines.
- Python reference generator: 282 lines.
- Python regression audit: 351 lines.
- Total Python: +633 net lines.
- Shell: +9 net lines.
- Combined code: +1181 net lines.
- Normative specification: 280 lines.
- Conformance fixture: 38 lines.
- Total physical repository lines: +1499 net lines.
- New tracked files: 6.

Calculated implementation-merge repository totals:

- Tracked files: 125.
- Physical text lines: 31934.
- Rust lines: 5462.
- Python lines: 4647.
- Shell lines: 444.
- Combined physical code lines: 10553.
- Workspace crates: 4.

These totals are derived from the sealed Phase 015
census and verified Phase 016 implementation changes.

An independent final census remains part of
the phase-sealing procedure.

## Architectural Boundaries

Prospective structural operation != accepted structural transition

Canonical operation bytes != authorization evidence

Canonical operation encoding != operational materialization

Operation equality != duplicate operational materialization

Declared HashHelix Profile != validated HashHelix Profile

Historical identity != mutable configuration

Structural operation representation != accepted history

A prospective Primary Trunk operation does not
require an artificial ordinary operational parent.

## Known Limitations

Only prospective Primary Trunk operation encoding
is implemented.

The operation does not specify an accepted resulting
structural lifecycle state.

It must not be interpreted as implicit permission
to reserve, activate, retire, migrate, reparent,
or otherwise mutate structural state.

HashHelix Profile identifier validation remains
syntactic only.

Canonical FMEO bytes do not constitute a complete
authorization target.

Future authorization specifications must establish
applicable policy and authorization-state binding.

The seven inherited negative cases demonstrate
rejection before structural operation construction.

They are not standalone FMEO wire-decoding tests.

The secondary Python reference independently
reproduces FMEO framing using sealed Phase 015
identity fixtures.

The regression audit provides targeted verification,
not exhaustive semantic or security analysis.

Deployment-specific resource limits remain deferred.

No independent external security certification
or external conformance reproduction is claimed.

## Explicit Non-Scope

- Descendant structural operations.
- Descendant identity derivation.
- Standalone FMEO and FMEI decoding.
- Structural operation digest generation.
- Authorization policy implementation.
- Authorization evidence verification.
- Structural declaration acceptance.
- Operational HashHelix Profile validation.
- Deterministic placement allocation.
- Duplicate operational materialization prevention.
- Operational Authority Domain materialization.
- Accepted structural transition execution.
- Reservation and activation execution.
- Retirement, migration, and reparenting execution.
- Relationship creation and removal.
- Accepted-history progression.
- Authority Domain Commitments.
- Cross-domain coordination.
- Cross-domain atomicity.

## Conformance Artifacts

- conformance/structural-operation-v1/STRUCTURAL_OPERATION_V1.md
- conformance/structural-operation-v1/structural-operation-v1.tsv
- scripts/conformance/generate_structural_operation_v1.py
- scripts/audit/audit_phase_016_structural_operation.py

## Next Phase

Phase 017 — Structural Authorization Target Contract.

This is a candidate planning assignment, not an
implementation-authorized phase.

Reconnaissance must establish the applicable
policy identity, authorization-state context,
canonical operation binding, and required
cryptographic boundaries.

No unresolved operation or lifecycle semantics
may be silently inferred.

The original accepted-history leaf candidate
is deferred until the required accepted-event
authority dependencies are established.

## Anchor Discipline

The implementation merge anchor was obtained
from Git after implementation PR #41 was
squash-merged into main.

The verified implementation tree and original
Phase 015 parent were preserved.

Implementation PR CI and implementation
main-push CI both passed.

The documentation merge anchor was obtained
from Git after documentation PR #42 was
squash-merged into main.

Documentation PR CI passed in 30 seconds.
Documentation PR CI run: 47742142950.

Documentation main-push CI passed.
Documentation main-push CI run: 47742437101.

All documentation main-push CI steps passed.

The documentation merge preserved the verified
documentation tree:

`c76d9a6c3585fade373aa7b8ea81c0ed0f1a673c`

Documentation merge ancestry was verified.

The anchor-repair merge anchor was obtained
from Git after anchor-repair PR #43 was
squash-merged into main.

Full anchor-repair merge:

`5609095974f6695ced40a5ac728f7ee8d73f4c9a`

Anchor-repair PR CI passed in 28 seconds.
Anchor-repair PR CI run: 47743419430.

Anchor-repair main-push CI passed.
Anchor-repair main-push CI run: 47743654024.

All anchor-repair main-push CI steps passed.

The anchor-repair merge preserved the verified
anchor-repair tree:

`0219698409034c2e76ccfd089449a99619960a06`

Implementation, documentation, and anchor-repair
ancestry was verified.

The administrative recording change records the
actual repair anchor and restores the universal
pending-anchor prohibition.

The final recording merge is administrative
bookkeeping, not a fourth architectural
lifecycle anchor.

No lifecycle anchor may be predicted or fabricated.
