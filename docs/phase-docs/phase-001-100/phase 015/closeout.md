# Phase 015 — Stable Authority Domain Identity Derivation

Status: **SEALED**

Implementation merge anchor:

`7f8b054`

Documentation merge anchor:

`1cafcb3`

Anchor repair merge:

`6c18af8`

## Objective

Establish deterministic prospective Primary Trunk Authority
Domain identity derivation under a retained historical
Stable SRA Identity.

Identity derivation precedes accepted structural authority
and does not establish operational materialization.

## Whitepaper Authority

Sections 7.6, 15.1–15.7, 18.1–18.8, 19.2–19.3,
19.5–19.12, 49.9, 59.3, and 145.

The whitepaper establishes architectural requirements.

The Phase 015 versioned specification establishes the
exact baseline identity derivation contract.

## Implemented Scope

- Profile FME-AUTHORITY-STABLE-IDENTITY-V1.
- Typed PrimaryTrunkIdentityMaterialV1.
- Typed ProspectiveAuthorityIdentityV1.
- Typed AuthorityIdentityErrorV1.
- Canonical FMEI identity payload encoding.
- Complete historical typed SRA identity binding.
- Exact opaque declaration material retention.
- Explicit declared HashHelix Profile binding.
- Canonical topology descriptor binding.
- Explicit registered identity hash-suite binding.
- Deterministic prospective identity derivation.
- Private identity-bearing fields.
- Behavioral and compile-fail coverage.
- Normative conformance specification.
- Secondary Python reference reproduction.
- Dedicated regression audit and baseline integration.

## Canonical Cryptographic Composition

Validated prospective identity material
    -> canonical FMEI V1 payload
    -> FME/AUTHORITY_DOMAIN/V1 canonical FMEP preimage
    -> explicitly selected registered digest suite
    -> typed prospective Authority Domain identity

Supported identity digest suites:

- SHA2-256.
- SHA2-512.

The identity suite may differ from the historical SRA suite.

Historical SRA identity retains its original profile,
commitment profile, domain, suite, and digest.

No historical identity is silently replaced.

The FMEI payload uses exact field ordering and unsigned
64-bit big-endian length prefixes for variable components.

Future Authority Domain Commitment profiles sharing the
registered domain must use disjoint canonical payload
representations.

## Dependency Boundary

The existing fme-crypto workspace crate is promoted from
a test dependency to a production dependency of fme-authority.

The implementation reuses the sealed Phase 007 canonical
preimage and Phase 008 registered digest mechanisms.

No new workspace crate, third-party dependency,
cryptographic domain, or digest suite is introduced.

The Phase 012 regression audit was amended to recognize
the authorized dependency extension while preserving
its candidate representation boundary.

Cargo.lock remains unchanged.

## Verification Evidence

- Workspace tests: 105 passed.
- New behavioral and conformance tests: 11.
- New compile-fail tests: 2.
- Positive identity conformance vectors: 30.
- Negative identity conformance vectors: 7.
- Regression audits: 12 passed.
- Repository baseline audit: PASS.
- Locked workspace compilation: PASS.
- Formatting and whitespace checks: PASS.
- Compiler warnings: 0.
- Clippy warnings: 0.
- Depth-512 topology identity test: PASS.
- All four historical/identity suite combinations: PASS.
- Historical SRA commitment preservation: PASS.
- Canonical field-boundary distinction: PASS.
- Rust and secondary Python byte agreement: PASS.
- Implementation PR: #37.
- Implementation PR CI: PASS (26 seconds).
- Implementation PR CI run: 47728059754.
- Implementation main-push CI: PASS (31 seconds elapsed).
- Implementation main-push CI run: 47728447285.
- Implementation changed files: 10.
- Implementation insertions: 1589.
- Implementation deletions: 9.

Verified implementation tree:

`24c140ac25963e1da0de7707162b910c8e4c816f`

## Implementation Remediation

The initial generated TSV fixture used an empty final
expected_error column for successful vectors, producing
trailing tab characters.

The staged whitespace gate detected this defect.

The generator and Rust fixture consumer were amended to
use an explicit no-error sentinel.

All 37 conformance records were verified against the
previous staged fixture.

Canonical payloads, preimages, and identity digests
remained unchanged.

The complete workspace verification was repeated after
the repair.

No whitespace enforcement was disabled.

## Implementation Growth

- Production Rust module: 219 lines.
- Rust integration test module: 390 lines.
- Total Rust: +619 net lines.
- Python: +572 net lines.
- Shell: +9 net lines.
- Combined code: +1200 net lines.
- Total physical repository lines: +1580 net lines.
- New tracked files: 6.

Implementation-merge repository census:

- Tracked files: 118.
- Physical text lines: 29998.
- Rust lines: 4923.
- Python lines: 4014.
- Shell lines: 417.
- Combined physical code lines: 9354.
- Workspace crates: 4.

These measurements exclude subsequent lifecycle
documentation changes.

## Architectural Boundaries

Prospective identity != accepted structural authority

Identity derivation != operational materialization

Stable SRA Identity != Stable Authority Identity

Topology descriptor != Stable Authority Identity

Coordinate equality != authority identity equality

Canonical identity encoding != declaration authorization

Declared HashHelix Profile != validated HashHelix Profile

Historical identity != mutable configuration

Stable Authority Identity != Authority Domain Commitment

A Primary Trunk does not require an artificial ordinary
operational parent for prospective identity derivation.

## Known Limitations

Only prospective Primary Trunk identity derivation
is implemented.

HashHelix Profile identifier validation is syntactic only.

Phase 013 opaque declaration material is bound exactly,
without establishing application-level canonical semantics.

The secondary Python reference independently reproduces
identity framing and digest execution while consuming
established historical SRA and topology fixtures.

The regression audit provides targeted verification
rather than exhaustive semantic analysis.

Production resource-exhaustion limits remain deferred.

No independent external security certification or
external conformance reproduction is claimed.

## Explicit Non-Scope

- Descendant identity derivation.
- Accepted structural declarations.
- Operational Authority Domain materialization.
- Authorization verification.
- HashHelix Profile registry and operational integration.
- Structural transition execution.
- Duplicate operational materialization prevention.
- Deterministic placement allocation.
- Standalone identity wire decoding.
- Migration and reparenting execution.
- Authority Domain Commitments.
- Accepted-history progression.
- Cross-domain coordination.
- Cross-domain atomicity.

## Conformance Artifacts

- conformance/authority-identity-v1/AUTHORITY_IDENTITY_V1.md
- conformance/authority-identity-v1/authority-identity-v1.tsv
- scripts/conformance/generate_authority_identity_v1.py
- scripts/audit/audit_phase_015_authority_identity.py

## Next Phase

Phase 016 — Structural Transition Contract.

The candidate phase remains subject to repository
reconnaissance and whitepaper grounding.

Before implementing dependent transition classes,
reconnaissance must determine the required boundaries
for descendant identity, authorization, operational
profile validation, and accepted structural authority.

Phase 016 may be narrowed or split when dependency
evidence requires it.

## Anchor Discipline

The implementation merge anchor was obtained from Git
after implementation PR #37 was squash-merged into main.

The documentation merge anchor was obtained from Git
after documentation PR #38 was squash-merged into main.

Documentation PR CI passed in 25 seconds.
Documentation PR CI run: 47730232585.

Documentation main-push CI passed in 27 seconds elapsed.
Documentation main-push CI run: 47730440195.

The anchor-repair merge anchor was obtained from Git
after anchor-repair PR #39 was squash-merged into main.

Anchor-repair PR CI passed in 26 seconds.
Anchor-repair PR CI run: 47731107373.

Anchor-repair main-push CI passed in 27 seconds elapsed.
Anchor-repair main-push CI run: 47731343346.

Implementation, documentation, and anchor-repair
ancestry was verified.

The final recording change records the actual repair
anchor and restores the universal pending-anchor prohibition.

The final recording merge is administrative bookkeeping,
not a fourth architectural lifecycle anchor.

No lifecycle anchor may be predicted or fabricated.
