# FER Profile Status

## FME-FER-AFFINE-2D-BINARY-V1

Status: **implementation research / not production normative**

Currently targeted:

- exact two-dimensional baseline recurrence;
- binary logical path semantics;
- arbitrary-precision integer numerators;
- deterministic root evaluation;
- deterministic continuation;
- implementation conformance vectors.

Frozen and implemented for the baseline FER profile:

- normative canonical wire encoding for baseline logical paths;
- normative canonical wire encoding for exact baseline `P`, `Q`, and depth states.

Not yet frozen beyond that baseline wire profile:

- topology-address representations for additional FER profiles;
- additional coordinate or profile representations;
- maximum authoritative topology depth;
- production resource limits;
- profile registry representation;
- cryptographic binding;
- profile-transition wire semantics.

Implementation convenience must not silently define any unresolved normative
profile rule.

## FME-SRA-COMMITMENT-V1

Status: **implemented baseline commitment profile / not operational authority**

Phase 010 freezes and implements:

- commitment over exact `FME-SRA-CANONICAL-V1` bytes;
- semantic domain `FME/SINGULARITY/V1`;
- hash-suite selection from the SRA's declared `default_hash_suite_id`;
- registered `SHA2-256` and `SHA2-512` digest execution;
- typed `SraCommitmentV1` output;
- deterministic Rust and secondary Python conformance evidence.

The commitment profile does not define:

- Stable SRA identity;
- Stable Authority Identity;
- Authority Domain materialization;
- Primary Trunk authority;
- accepted-history commitments;
- MMR history;
- authenticated state;
- Proof Capsules;
- authorization;
- cross-domain coordination.

`SRA commitment != SRA stable identity`

`root artifact != operational trunk`

## FME-SRA-STABLE-IDENTITY-V1

Status: **implemented baseline identity profile / not operational authority**

Phase 011 freezes and implements:

- typed `StableSraIdentityV1`;
- deterministic `derive_sra_identity`;
- retention of the original typed SRA commitment;
- explicit identity profile, domain, hash-suite, and digest interpretation;
- historical SRA identity preservation semantics;
- deterministic Rust and secondary Python conformance evidence.

The identity profile introduces no additional cryptographic digest
operation, semantic domain, or hash suite.

The identity profile does not define:

- production identity wire serialization;
- Stable Authority Identity;
- Authority Domain materialization;
- Primary Trunk authority;
- cryptographic migration execution;
- accepted-history commitments;
- MMR history;
- authenticated state;
- Proof Capsules;
- authorization;
- cross-domain coordination.

`SRA commitment != SRA stable identity`

`historical identity != mutable root configuration`

`root artifact != operational trunk`

## FME-AUTHORITY-MATERIALIZATION-BOUNDARY-V1

Status: **implemented candidate boundary / not operational authority**

Phase 012 freezes and implements:

- dedicated `fme-authority` workspace crate;
- typed `MaterializationCandidateV1`;
- typed `MaterializationPathV1`;
- retention of historical Stable SRA Identity;
- deterministic candidate value semantics;
- distinct Primary Trunk and descendant intent;
- private candidate fields;
- behavioral and compile-fail test coverage.

The profile does not define:

- accepted structural declarations;
- operational Authority Domain materialization;
- Primary Trunk declaration schemas;
- canonical topology descriptors;
- Stable Authority Identity;
- structural transition execution;
- authorization verification;
- HashHelix accepted-event progression;
- production wire serialization;
- cross-domain coordination.

`mathematical possibility != materialized authority`

`Stable SRA Identity != structural authorization`

`candidate declaration != accepted declaration`

## FME-PRIMARY-TRUNK-DECLARATION-V1

Status: **implemented declaration contract / not accepted authority**

Phase 013 implements:

- typed `PrimaryTrunkDeclarationV1`;
- historical Stable SRA Identity retention;
- nonempty opaque declaration material;
- deterministic path and material rejection;
- private fields and deterministic value semantics.

Acceptance, authorization, canonical wire serialization,
topology placement, and operational materialization remain deferred.

`prospective declaration != accepted declaration`

`declaration equality != Stable Authority Identity`


## FME-TOPOLOGY-ADDRESS-DESCRIPTOR-V1

Status: **implemented canonical baseline descriptor / not operational authority**

Phase 014 freezes and implements:

- profile-aware `TopologyAddressDescriptorV1`;
- validated `BaselineTopologyAddressV1`;
- complete baseline path retention;
- deterministic exact FER state derivation;
- versioned FMET canonical descriptor framing;
- reuse of Phase 006 canonical path and state encodings;
- deterministic malformed descriptor rejection;
- exact path and coordinate consistency verification;
- 34 canonical descriptor conformance vectors;
- repository-local secondary Python serialization reproduction.

The baseline binary FER profile is the only supported
descriptor representation in V1.

Additional FER profiles may define different representations.

The descriptor does not establish:

- accepted structural authority;
- operational placement;
- Stable Authority Identity;
- structural authorization;
- SRA or namespace ownership;
- topology migration;
- cross-domain coordination.

Deployment-specific resource limits remain deferred.

`Topology descriptor != Stable Authority Identity`

`Topology descriptor != structural authorization`

`Canonical representation != cryptographic commitment`
