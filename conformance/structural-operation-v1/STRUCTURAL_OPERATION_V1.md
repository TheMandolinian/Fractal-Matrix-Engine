# FME Canonical Prospective Structural Operation V1

Profile: FME-STRUCTURAL-OPERATION-V1

Phase: 016

Wire version: 1

## 1. Scope

This profile establishes deterministic canonical encoding
of a prospective Primary Trunk materialization operation.

The operation retains validated Phase 015 identity material.

Construction and encoding do not establish authorization,
structural acceptance, operational materialization,
or accepted history.

## 2. Whitepaper Authority

Architectural requirements derive from Sections 10.1-10.7,
17.9-17.10, 19.5, 52.4-52.8, 52.13-52.20, 53.2,
114, 116, 127, and 145.

The whitepaper establishes architectural requirements.

This versioned specification establishes the exact
FMEO canonical operation representation.

## 3. Normative Dependencies

- FME-SRA-STABLE-IDENTITY-V1
- FME-AUTHORITY-MATERIALIZATION-BOUNDARY-V1
- FME-PRIMARY-TRUNK-DECLARATION-V1
- FME-TOPOLOGY-ADDRESS-DESCRIPTOR-V1
- FME-AUTHORITY-STABLE-IDENTITY-V1

Sealed dependency semantics SHALL remain unchanged.

## 4. Supported Operation

V1 supports one prospective structural operation:

    Primary Trunk materialization

The operation SHALL retain validated
PrimaryTrunkIdentityMaterialV1.

An ordinary operational parent SHALL NOT be required.

No descendant, reservation, activation, retirement,
migration, reparenting, or relationship operation
is defined by this profile.

## 5. Production Representation

StructuralOperationV1 SHALL retain its validated
identity material through private fields.

Construction SHALL consume the existing typed
PrimaryTrunkIdentityMaterialV1 value.

The operation SHALL provide immutable access to
its retained material.

No unchecked raw-byte constructor or public field
mutation SHALL be permitted.

Identical validated operation material SHALL produce
equal operation values.

## 6. Canonical Wire Representation

Fields SHALL occur in the following exact order:

| Field | Encoding |
|---|---|
| Magic | Four ASCII bytes FMEO |
| Wire version | One byte 0x01 |
| Operation profile | Length-prefixed bytes |
| Operation discriminator | One byte 0x01 |
| Identity material | Length-prefixed canonical FMEI bytes |

Every length prefix SHALL be an unsigned 64-bit
big-endian integer specifying the component byte length.

The operation profile SHALL use the exact ASCII bytes
of FME-STRUCTURAL-OPERATION-V1.

Operation discriminator 0x01 identifies prospective
Primary Trunk materialization.

No other operation discriminator is defined in V1.

The identity material SHALL contain the complete canonical
Phase 015 FMEI payload.

No implicit padding, alternate ordering, terminators,
or trailing bytes SHALL be emitted.

## 7. Sealed Identity Material Preservation

The production encoder SHALL reuse:

    encode_authority_identity_material

The complete nested FMEI payload SHALL remain unchanged.

The encoder SHALL NOT independently reconstruct,
normalize, reinterpret, or replace identity-bearing fields.

Historical SRA identity, opaque declaration bytes,
declared HashHelix Profile, canonical topology descriptor,
and selected identity hash suite SHALL remain preserved.

The selected identity suite SHALL NOT replace the
historical SRA identity suite.

## 8. Cryptographic Boundary

This profile introduces no new cryptographic domain,
hash suite, digest operation, or commitment profile.

Canonical structural operation encoding SHALL NOT
require Authority Identity digest derivation.

The selected identity hash suite remains part of the
retained identity material.

Canonical FMEO bytes are prospective operation material,
not a complete authorization target.

Future authorization specifications must bind the exact
operation together with applicable policy identity and
authorization-state context.

## 9. Determinism

Identical validated operation values SHALL produce
identical canonical FMEO bytes.

Changes to retained identity-bearing material SHALL
change the corresponding canonical operation bytes.

Variable-length field boundaries SHALL remain explicit.

Opaque declaration bytes SHALL remain byte-valued
and SHALL NOT be normalized.

Operation equality SHALL NOT establish whether
duplicate operational materialization has occurred.

## 10. Deterministic Failure

Component lengths that cannot be represented as
unsigned 64-bit integers SHALL return LengthOverflow.

Existing identity material encoding failures SHALL
propagate through IdentityMaterial.

The operation encoder SHALL NOT repair or substitute
invalid dependency material.

Existing Phase 012-015 construction and validation
requirements remain authoritative.

Standalone FMEO and FMEI decoding are outside scope.

Malformed-wire rejection is not established by
this encoding-only profile.

## 11. Production API

Production constants:

- STRUCTURAL_OPERATION_PROFILE_ID
- STRUCTURAL_OPERATION_MAGIC
- STRUCTURAL_OPERATION_WIRE_VERSION

Production types:

- StructuralOperationV1
- StructuralOperationErrorV1

Production operations:

- StructuralOperationV1::primary_trunk_materialization
- StructuralOperationV1::profile_id
- StructuralOperationV1::material
- encode_structural_operation

No new workspace crate or production dependency
is introduced.

## 12. Conformance Requirements

Conformance evidence SHALL include:

- 30 positive canonical operation vectors;
- all four historical and identity hash-suite combinations;
- historical SRA identity preservation;
- exact nested FMEI byte preservation;
- explicit canonical operation framing;
- explicit operation discriminator;
- opaque binary declaration preservation;
- case-sensitive profile identifiers;
- topology variation;
- variable-length field boundary distinction;
- deterministic repeated encoding;
- depth-512 topology encoding;
- private-field compile-fail coverage;
- seven inherited malformed identity input cases.

The inherited negative cases demonstrate rejection
before structural operation construction.

They SHALL NOT be represented as FMEO wire-decoding
rejection vectors.

The secondary Python reference SHALL independently
reproduce FMEO framing using sealed Phase 015 fixtures.

It SHALL NOT invoke the Rust production encoder.

Repository-local reference reproduction does not
constitute independent external conformance reproduction.

## 13. Architectural Invariants

Prospective structural operation != accepted structural transition

Canonical operation bytes != authorization evidence

Canonical operation encoding != operational materialization

Operation equality != duplicate operational materialization

Declared HashHelix Profile != validated HashHelix Profile

Historical identity != mutable configuration

Structural operation representation != accepted history

## 14. Explicit Non-Scope

- Descendant structural operations.
- Descendant identity derivation.
- Standalone structural operation decoding.
- Standalone identity material decoding.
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

## 15. Resource and Assurance Limitations

This profile introduces no deployment-specific resource
exhaustion policy.

Successful encoding does not establish that all future
untrusted-input processing is safe or inexpensive.

The implemented contract remains a prospective
representation boundary.

No independent external security certification or
operational authority assurance is claimed.
