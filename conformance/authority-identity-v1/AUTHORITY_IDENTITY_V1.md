# FME Authority Stable Identity Profile V1

Profile: FME-AUTHORITY-STABLE-IDENTITY-V1

Phase: 015

## 1. Scope

This profile establishes deterministic prospective Primary Trunk
identity derivation under a historical Singularity Root Artifact.

Successful derivation does not establish accepted structural
authority, authorization, or operational materialization.

Descendant identity derivation is outside this profile.

## 2. Whitepaper Authority

Sections 7.6, 15.1–15.7, 18.1–18.8, 19.2–19.3,
19.5–19.12, 49.9, 59.3, and 145.

The whitepaper defines architectural requirements.

This specification establishes the exact baseline identity
derivation formula and canonical payload representation.

## 3. Normative Dependencies

- FME-SRA-STABLE-IDENTITY-V1
- FME-SRA-COMMITMENT-V1
- FME-PRIMARY-TRUNK-DECLARATION-V1
- FME-TOPOLOGY-ADDRESS-DESCRIPTOR-V1
- FME-FER-AFFINE-2D-BINARY-V1
- FME-CRYPTO-DOMAIN-REGISTRY-V1
- FME-HASH-SUITE-REGISTRY-V1
- FME-DOMAIN-PREIMAGE-V1
- FME-REGISTERED-SHA2-DIGEST-V1

Sealed dependency semantics SHALL remain unchanged.

## 4. Identity Material

Identity material SHALL contain:

- a validated prospective Primary Trunk declaration;
- its retained historical Stable SRA Identity;
- a declared HashHelix Profile identifier;
- a validated canonical topology descriptor;
- an explicitly selected registered identity hash suite.

An ordinary operational parent SHALL NOT be required.

The system namespace and historical FER context remain
bound through the original typed SRA commitment.

## 5. Declaration Material

Phase 013 declaration material SHALL retain its exact
nonempty byte-valued semantics.

No normalization, text interpretation, application-level
canonicalization, or implicit declaration hashing is performed.

Canonical identity encoding does not establish canonical
application-level declaration semantics.

Different opaque byte sequences are different identity inputs.

## 6. HashHelix Profile Identifier

The identifier SHALL be nonempty.

Permitted bytes are exactly:

- ASCII A through Z;
- ASCII a through z;
- ASCII 0 through 9;
- hyphen;
- underscore;
- period.

Identifiers are case-sensitive.

No whitespace trimming, case normalization, alias resolution,
or fallback identifier is permitted.

Validation is syntactic only.

This profile does not establish that a declared HashHelix
Profile exists, is supported, or is authorized.

## 7. Canonical Identity Payload

The canonical payload SHALL use the following exact field order:

| Field | Encoding |
|---|---|
| Magic | Four ASCII bytes FMEI |
| Wire version | One byte 0x01 |
| Identity profile | Length-prefixed bytes |
| Historical SRA identity profile | Length-prefixed bytes |
| Historical SRA commitment profile | Length-prefixed bytes |
| Historical SRA commitment domain | Length-prefixed bytes |
| Historical SRA hash suite | Length-prefixed bytes |
| Historical SRA commitment digest | Length-prefixed bytes |
| Structural context | One byte 0x01 |
| Declaration profile | Length-prefixed bytes |
| Declaration material | Length-prefixed bytes |
| HashHelix Profile identifier | Length-prefixed bytes |
| Canonical topology descriptor | Length-prefixed bytes |
| Identity hash suite | Length-prefixed bytes |

Every length prefix SHALL be an unsigned 64-bit
big-endian integer specifying the component byte length.

Structural context 0x01 identifies Primary Trunk derivation.

No other structural context is supported by this profile.

Profile and registry identifiers SHALL use their exact
authoritative ASCII bytes.

Nested topology descriptor bytes SHALL use the existing
Phase 014 FMET representation.

The topology descriptor retains its governing FER Profile
and complete validated baseline mathematical representation.

No terminators, implicit padding, or trailing bytes
are emitted.

This profile defines canonical identity payload encoding.
Standalone identity payload decoding is not implemented.

## 8. Historical SRA Binding

Historical SRA identity material SHALL retain:

- FME-SRA-STABLE-IDENTITY-V1;
- FME-SRA-COMMITMENT-V1;
- FME/SINGULARITY/V1;
- the original registered hash-suite identifier;
- the original commitment digest.

Digest bytes alone are insufficient.

Historical SRA identity SHALL NOT be recalculated under
a replacement suite or mutable root configuration.

## 9. Cryptographic Derivation

Let P be the canonical FMEI payload.

Let B be the Phase 007 canonical preimage formed using:

    domain = FME/AUTHORITY_DOMAIN/V1
    payload = P

Let s be the explicitly selected identity hash suite.

The prospective identity digest is:

    A = H_s(B)

Digest execution SHALL reuse the Phase 008 registered
digest implementation.

Supported identity suites are exactly:

- SHA2-256;
- SHA2-512.

The selected identity suite SHALL be explicitly encoded
within P and retained in the derived typed identity.

The identity suite need not equal the historical SRA suite.

The Phase 007 FMEP framing SHALL remain unchanged.

## 10. Semantic Separation

The FMEI payload belongs exclusively to this identity
derivation profile.

Future Authority Domain Commitment profiles using the
same registered domain SHALL define disjoint canonical
payload representations.

Identity digest interpretation SHALL retain its
governing profile, domain, suite, and digest bytes.

A generic digest is not automatically an Authority Identity.

## 11. Determinism and Equality

Identical validated identity material SHALL produce
identical canonical payloads and typed identities.

Changes to identity-bearing material SHALL change
the canonical payload.

Distinct payloads are expected to produce distinct
digests subject to cryptographic collision resistance.

Absolute collision-free identity is not claimed.

Identical prospective identities do not establish
duplicate operational materialization.

Duplicate operational materialization prevention belongs
to accepted structural authority.

## 12. Historical Continuity

An existing identity retains its original derivation
profile, domain, suite, and digest.

Later commitment-suite changes SHALL NOT silently
replace historical identity.

Changes to identity-bearing topology or declaration
material produce new prospective derivation material.

Operational identity replacement, migration acceptance,
and successor lineage remain outside this profile.

## 13. Deterministic Rejection

Empty HashHelix Profile identifiers SHALL return
EmptyHashHelixProfile.

Identifiers containing prohibited bytes SHALL return
InvalidHashHelixProfile.

Length conversion failures SHALL return LengthOverflow.

Topology encoding, canonical preimage, and digest
execution failures SHALL propagate through their
respective typed error variants.

Existing Phase 013 declaration validation and Phase 014
topology validation SHALL remain authoritative.

No fallback suite or normalization is permitted.

Authorization verification is not implemented.

## 14. Production Implementation

Production types:

- PrimaryTrunkIdentityMaterialV1
- ProspectiveAuthorityIdentityV1
- AuthorityIdentityErrorV1

Production operations:

- encode_authority_identity_material
- derive_authority_identity

Identity-bearing fields SHALL remain private.

No unchecked public raw-digest constructor is permitted.

No duplicate cryptographic digest implementation
or alternative preimage framing is permitted.

## 15. Conformance Requirements

Conformance evidence SHALL cover:

- both registered identity suites;
- both historical SRA suites;
- differing historical and identity suites;
- historical namespace variation;
- historical root-seed variation;
- exact opaque declaration byte preservation;
- declaration material variation;
- HashHelix Profile identifier variation;
- canonical topology variation;
- deterministic repeated derivation;
- variable-length field boundary distinction;
- invalid HashHelix Profile identifiers;
- private-field compile-fail coverage.

Positive vectors SHALL expose sufficient material to
reproduce the historical SRA identity, canonical topology
descriptor, canonical FMEI payload, canonical FMEP preimage,
and expected typed identity digest.

Secondary reference generation SHALL NOT invoke the
Rust production identity encoder or digest implementation.

Repository-local reference reproduction does not constitute
independent external conformance reproduction.

## 16. Architectural Invariants

Prospective identity != accepted structural authority

Identity derivation != operational materialization

Stable SRA Identity != Stable Authority Identity

Topology descriptor != Stable Authority Identity

Coordinate equality != authority identity equality

Canonical identity encoding != declaration authorization

Declared HashHelix Profile != validated HashHelix Profile

Historical identity != mutable configuration

Stable Authority Identity != Authority Domain Commitment

## 17. Explicit Non-Scope

- Descendant identity derivation.
- Accepted structural declarations.
- Operational Authority Domain materialization.
- Authorization verification.
- HashHelix Profile registry and operational integration.
- Structural transition execution.
- Deterministic placement allocation.
- Standalone identity wire decoding.
- Migration and reparenting execution.
- Authority Domain Commitments.
- Accepted-history progression.
- Cross-domain coordination.
- Cross-domain atomicity.

No independent external security certification is claimed.

## 18. Conformance Fixture Representation

The TSV fixture uses a hyphen as the explicit no-error sentinel
in the expected_error column for successful vectors.

Rejected vectors retain their exact expected error identifiers.

This convention belongs exclusively to the fixture representation.
It does not modify canonical FMEI payloads, FMEP preimages,
identity digests, or production identity semantics.
