# Phase 014 — Topology Address Descriptor Canonical Contract

Status: **SEALED**

Implementation merge anchor:

`77c4afd`

Documentation merge anchor:

`3b60ef3`

Anchor repair merge:

`95e8a58`

## Objective

Establish the profile-general canonical representation
boundary for deterministic FME topology descriptors.

The first supported descriptor representation uses
FME-FER-AFFINE-2D-BINARY-V1.

## Whitepaper Authority

Sections 7.13, 7.14, 10.3, 10.4, 15.2–15.7,
16.1–16.3, and 19.5–19.6.

The whitepaper establishes architectural requirements.
The exact FMET framing is defined by the Phase 014
versioned production specification.

## Implemented Scope

- Profile FME-TOPOLOGY-ADDRESS-DESCRIPTOR-V1.
- Typed TopologyAddressDescriptorV1.
- Validated BaselineTopologyAddressV1.
- Complete baseline mathematical path retention.
- Deterministic exact-state derivation.
- Canonical descriptor serialization and decoding.
- Exact path and state consistency verification.
- Typed deterministic rejection.
- Existing Phase 006 canonical encoding reuse.
- Behavioral and compile-fail tests.
- Canonical conformance specification.
- Secondary Python serialization reproduction.
- Dedicated regression audit and baseline integration.

## Canonical Representation

The FMET V1 representation binds an explicit FER profile
identifier and length-delimited canonical path and exact-state
components.

Nested components retain the sealed Phase 006 wire formats.

The decoder independently evaluates the decoded path and
rejects any disagreement with the encoded exact state.

No new cryptographic domain or digest operation is introduced.

## Dependency Boundary

The authority crate now directly consumes the existing
fme-fer workspace crate.

No new third-party dependency or workspace crate is introduced.

The Phase 012 regression audit was updated to preserve exact
dependency enforcement while permitting this authorized extension.

Phase 012 production semantics remain unchanged.

## Verification Evidence

- Workspace tests: 92 passed.
- New behavioral and conformance tests: 18.
- New compile-fail tests: 2.
- Canonical descriptor vectors: 34.
- Regression audits: 11 passed.
- Repository baseline audit: PASS.
- Locked workspace compilation: PASS.
- Formatting and whitespace checks: PASS.
- Compiler warnings: 0.
- Clippy warnings: 0.
- Depth-512 topology descriptor test: PASS.
- Implementation PR: #33.
- Implementation PR CI: PASS (22 seconds).
- Implementation main-push CI: PASS (31 seconds).
- Implementation changed files: 11.
- Implementation insertions: 872.
- Implementation deletions: 2.

## Implementation Growth

- Production Rust: +214 lines.
- Rust tests: +260 lines.
- Total Rust: +474 lines.
- Python: +200 net lines.
- Shell: +9 lines.
- Combined code: +683 net lines.
- Total physical repository lines: +870 net lines.
- New tracked files: 6.

These are implementation-merge measurements and exclude
subsequent lifecycle documentation changes.

## Architectural Boundaries

Topology descriptor != Stable Authority Identity

Topology descriptor != structural authorization

Valid mathematical position != operational placement

Coordinate equality != authority identity equality

Canonical representation != cryptographic commitment

An empty mathematical path does not establish an
operational root or Primary Trunk.

## Known Limitations

The baseline binary FER profile is the only implemented
descriptor representation.

The secondary Python generator independently reproduces
canonical serialization but reuses established mathematical
fixture values.

The regression audit performs targeted static verification
rather than exhaustive semantic analysis.

Untrusted-input resource-exhaustion policy remains deferred.
Unrestricted production exposure is not established.

No independent external security certification or external
conformance reproduction is claimed.

## Explicit Non-Scope

- Stable Authority Identity derivation.
- Accepted structural declarations.
- Operational Authority Domain materialization.
- Structural authorization.
- Deterministic placement allocation.
- Additional FER topology representations.
- Topology migration.
- Cross-domain coordination.

## Conformance Artifacts

- conformance/topology-address-v1/TOPOLOGY_ADDRESS_V1.md
- conformance/topology-address-v1/topology-address-v1.tsv
- scripts/conformance/generate_topology_address_v1.py
- scripts/audit/audit_phase_014_topology_address.py

## Next Phase

Phase 015 — Stable Authority Domain Identity Derivation.

## Anchor Discipline

The implementation merge anchor was obtained from Git
after implementation PR #33 was squash-merged into main.

The documentation merge anchor was obtained from Git
after documentation PR #34 was squash-merged into main.

Documentation PR CI passed in 22 seconds.
Documentation main-push CI passed in 31 seconds.

The anchor-repair merge anchor was obtained from Git
after anchor-repair PR #35 was squash-merged into main.

Anchor-repair PR CI passed in 25 seconds.
Anchor-repair main-push CI passed in 31 seconds.

Implementation, documentation, and anchor-repair
ancestry was verified.

The final recording change records the actual repair
anchor and restores the universal pending-anchor prohibition.

The final recording merge is administrative bookkeeping,
not a fourth architectural lifecycle anchor.

No lifecycle anchor may be predicted or fabricated.
