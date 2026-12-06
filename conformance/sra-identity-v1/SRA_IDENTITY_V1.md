# FME SRA Stable Identity Profile V1

Profile identifier:

`FME-SRA-STABLE-IDENTITY-V1`

## 1. Scope

This profile establishes the deterministic stable identity of a
baseline Singularity Root Artifact.

It composes the existing canonical SRA serialization and
cryptographic commitment profiles without introducing an
additional cryptographic digest operation.

## 2. Normative Dependencies

This profile depends on:

- FME-SRA-CANONICAL-V1;
- FME-SRA-CANONICAL-V1-WIRE-V1;
- FME-DOMAIN-PREIMAGE-V1;
- FME-REGISTERED-SHA2-DIGEST-V1;
- FME-SRA-COMMITMENT-V1.

The historical semantics of these profiles remain unchanged.

## 3. Identity Definition

Let A be a validated SingularityRootArtifactV1.

Let C(A) be the typed SRA commitment produced by the
FME-SRA-COMMITMENT-V1 profile.

The Stable SRA Identity is defined conceptually as:

I(A) = (IdentityProfileID, C(A))

The commitment component retains:

- commitment profile identity;
- semantic domain identity;
- registered hash-suite identity;
- exact commitment digest bytes.

The identity profile identifier is exactly:

FME-SRA-STABLE-IDENTITY-V1

This tuple defines semantic identity. It does not define a
production identity wire encoding.

## 4. Domain Separation

Stable SRA Identity V1 is a typed identity reference to an
existing domain-separated SRA commitment.

It is not an independently hashed cryptographic object.

The underlying commitment MUST retain the semantic domain:

FME/SINGULARITY/V1

No additional cryptographic domain or digest operation is
introduced by this identity profile.

This distinction preserves semantic separation without
introducing a redundant cryptographic construction.

## 5. Hash-Suite Binding

The identity MUST retain the original hash suite declared
by the historical SRA and used by its commitment.

Supported suites are exactly:

- SHA2-256;
- SHA2-512.

Hash-suite identity MUST NOT be inferred from digest length.

No independent suite override is permitted.

## 6. Namespace and Profile Binding

Namespace, artifact version, canonicalization profile,
FER profile, default hash suite, and optional root seed
are bound through the canonical SRA commitment.

Identity derivation MUST NOT normalize, replace, or
independently reconstruct these fields.

The identity MUST NOT depend on a human-readable name,
physical location, topology coordinate, runtime process,
or database insertion order.

## 7. Determinism and Equality

Identical valid canonical SRA material interpreted under
the same governing profiles MUST produce identical
Stable SRA Identities.

Identity equality includes the complete typed commitment
and the governing identity profile.

Digest bytes alone are insufficient to establish
identity equality outside their declared interpretation.

Distinct canonical SRA material is expected to produce
distinct identities subject to the collision resistance
of the underlying cryptographic suite.

Absolute collision-free identity is not claimed.

## 8. Deployment Identity

Stable SRA Identity identifies the canonical historical
origin artifact, not an individual physical deployment.

Separate deployments using identical canonical SRA
material intentionally derive identical identities.

Deployments requiring distinct identities MUST establish
distinct committed initialization material.

The existing namespace and optional root-seed fields
provide mechanisms for such differentiation.

Automatic uniqueness of these fields is not guaranteed.

## 9. Historical Identity and Evolution

Stable SRA Identity V1 refers to the original historical
SRA and its original typed commitment.

Accepted successor configuration changes MUST NOT
silently rewrite this identity.

Changing the active suite for future commitments does
not automatically replace the historical SRA identity.

Constructing a different canonical SRA constitutes
different root-artifact material, not an implicit
configuration transition.

Cryptographic migration execution and continuity proofs
are outside this profile.

Historical identity preservation does not guarantee
indefinite security of the original hash algorithm.

## 10. Rust Implementation Boundary

The production identity type is:

StableSraIdentityV1

The derivation operation is:

derive_sra_identity

Identity derivation MUST consume a validated
SingularityRootArtifactV1 and reuse commit_sra.

The identity type MUST retain its typed commitment
through private implementation fields.

Read-only access to the identity profile, commitment,
semantic domain, hash suite, and digest is permitted.

No public unchecked raw-digest constructor is permitted.

No duplicate canonical serialization, preimage framing,
or cryptographic digest implementation is permitted.

## 11. Deterministic Failure

Identity derivation MUST propagate the deterministic
failures of the existing SRA commitment operation.

Malformed canonical SRA input remains subject to the
existing canonical decoder and registry rejection rules.

Unsupported profiles, malformed authority material,
and unknown suites MUST NOT receive fallback identities.

Identity derivation MUST NOT silently repair invalid
inputs or substitute another cryptographic suite.

## 12. Conformance Requirements

The normative fixture MUST cover both registered suites.

Required cases include:

- absent root seed;
- present non-empty root seed;
- namespace variation;
- root-seed variation;
- opaque binary namespace material;
- explicit hash-suite distinction;
- deterministic repeated derivation;
- preservation of the Phase 010 commitment.

The fixture MUST expose sufficient canonical SRA,
preimage, commitment, and typed identity information
for reproducible verification.

Fixture identifiers MUST be unique.

The JSON fixture representation is not a production
identity wire format.

Repository-local secondary Python reproduction does
not constitute independent external reproduction.

## 13. Architectural Invariants

Preserve:

- serialization != commitment
- digest != commitment semantics
- SRA commitment != SRA stable identity
- stable identity != topology coordinate
- stable identity != physical location
- root artifact != operational trunk
- mathematical possibility != materialization
- historical identity != mutable root configuration

Identity derivation does not create operational authority.

## 14. Explicit Non-Scope

This profile does not define:

- production identity wire serialization;
- Stable Authority Domain Identity;
- Authority Domain materialization;
- Primary Trunk declaration;
- structural transitions;
- HashHelix operational integration;
- accepted-history commitments;
- MMR history;
- authenticated derived state;
- Authority Domain commitments;
- Proof Capsules;
- cryptographic migration execution;
- signatures or key management;
- authorization;
- cross-domain coordination;
- cross-domain atomicity.
