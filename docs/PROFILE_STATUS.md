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

## FME-AUTHORITY-STABLE-IDENTITY-V1

Status: **implemented prospective Primary Trunk identity / not accepted authority**

Phase 015 freezes and implements:

- typed `PrimaryTrunkIdentityMaterialV1`;
- typed `ProspectiveAuthorityIdentityV1`;
- versioned canonical FMEI identity payload encoding;
- historical typed Stable SRA Identity binding;
- exact opaque declaration material binding;
- explicit declared HashHelix Profile identifier binding;
- canonical topology descriptor binding;
- explicit registered identity hash-suite selection;
- registered `FME/AUTHORITY_DOMAIN/V1` preimage construction;
- deterministic SHA2-256 and SHA2-512 identity derivation;
- private identity-bearing fields;
- 30 positive and 7 negative conformance vectors;
- repository-local secondary Python reference reproduction.

The identity hash suite may differ from the historical SRA
hash suite without replacing the historical SRA identity.

HashHelix Profile identifier validation is syntactic only.

The profile does not establish:

- descendant identity derivation;
- accepted structural authority;
- operational Authority Domain materialization;
- authorization verification;
- operational HashHelix Profile validation;
- standalone identity wire decoding;
- structural transition execution;
- identity migration or reparenting;
- Authority Domain Commitments;
- accepted-history progression;
- cross-domain coordination.

Future Authority Domain Commitment profiles sharing the
registered domain must use disjoint canonical payload
representations.

Production resource-exhaustion limits remain deferred.

`Prospective identity != accepted structural authority`

`Historical identity != mutable configuration`

`Stable Authority Identity != Authority Domain Commitment`

## FME-STRUCTURAL-OPERATION-V1

Status: **implemented canonical prospective operation / not accepted authority**

Phase 016 freezes and implements:

- typed `StructuralOperationV1`;
- typed `StructuralOperationErrorV1`;
- validated prospective Primary Trunk identity material retention;
- versioned canonical FMEO operation encoding;
- explicit prospective Primary Trunk operation discriminator;
- exact nested Phase 015 FMEI payload preservation;
- unsigned 64-bit big-endian component length encoding;
- immutable operation material access;
- deterministic operation value semantics;
- typed encoding error propagation;
- private operation fields;
- 30 positive canonical operation conformance vectors;
- seven inherited malformed identity input cases;
- repository-local secondary Python FMEO framing reproduction.

The production encoder reuses the sealed Phase 015
identity material encoder.

No additional identity digest derivation is required.

No new cryptographic domain, hash suite, commitment
profile, or dependency is introduced.

Only prospective Primary Trunk materialization
operation encoding is implemented.

The operation does not establish a resulting
accepted structural lifecycle state.

HashHelix Profile identifier validation remains
syntactic only.

Canonical FMEO bytes do not constitute a complete
authorization target.

Future authorization profiles must explicitly bind
applicable policy identity, authorization-state
context, and exact operation material.

The inherited negative cases establish rejection
before operation construction, not FMEO wire
decoder rejection.

The profile does not establish:

- descendant structural operations;
- descendant identity derivation;
- standalone FMEO or FMEI decoding;
- structural operation digest generation;
- authorization policy implementation;
- authorization evidence verification;
- structural declaration acceptance;
- operational HashHelix Profile validation;
- deterministic placement allocation;
- duplicate operational materialization prevention;
- operational Authority Domain materialization;
- accepted structural transition execution;
- accepted-history progression;
- Authority Domain Commitments;
- cross-domain coordination;
- cross-domain atomicity.

Deployment-specific resource limits remain deferred.

`Prospective structural operation != accepted structural transition`

`Canonical operation bytes != authorization evidence`

`Canonical operation encoding != operational materialization`

`Operation equality != duplicate operational materialization`

`Declared HashHelix Profile != validated HashHelix Profile`

`Historical identity != mutable configuration`

`Structural operation representation != accepted history`
