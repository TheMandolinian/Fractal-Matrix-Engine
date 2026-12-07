# FME Topology Address Descriptor V1

Descriptor profile:

`FME-TOPOLOGY-ADDRESS-DESCRIPTOR-V1`

Wire version: 1

## 1. Scope and architectural authority

Whitepaper sections 7.13, 7.14, 10.3, 10.4,
15.2–15.7, 16.1–16.3, and 19.5–19.6 establish the
profile-general topology and canonicalization requirements.

The exact framing defined here is the Phase 014 production
specification, not a preexisting whitepaper wire format.

The only supported FER profile in V1 is:

`FME-FER-AFFINE-2D-BINARY-V1`

Other FER profiles may define different topology representations.

## 2. Baseline logical representation

The baseline descriptor contains:

- the complete BaselinePath;
- the exact corresponding FER state (P, Q, depth).

The exact state MUST be derived from the complete path using
the sealed baseline FER evaluation contract.

Coordinate equality does not establish path equality or
Stable Authority Identity.

The empty mathematical path is valid but does not establish
an operational root or Primary Trunk.

## 3. Canonical wire representation

Fields occur in the following exact order:

| Field | Encoding |
|---|---|
| Magic | ASCII FMET, four bytes |
| Wire version | u8, value 1 |
| FER profile length | u8 |
| FER profile identifier | Exact ASCII profile bytes |
| Path component length | Big-endian u64 |
| Path component | Canonical Phase 006 path bytes |
| Exact-state component length | Big-endian u64 |
| Exact-state component | Canonical Phase 006 state bytes |

The FER profile identifier selects the payload representation.

There is no separate payload discriminator in V1.

The magic and version identify the descriptor wire contract.

No padding, alternate field order, text normalization, or
trailing bytes are permitted.

Nested canonical components retain their complete Phase 006
headers, profile bindings, and rejection requirements.

## 4. Canonical validation

The decoder MUST verify:

1. Complete and correct magic.
2. Supported descriptor wire version.
3. Complete and supported FER profile identifier.
4. Complete length-delimited path component.
5. Complete length-delimited exact-state component.
6. Absence of trailing bytes.
7. Canonical nested path encoding.
8. Canonical nested exact-state encoding.
9. Successful baseline FER evaluation.
10. Exact equality between evaluated and encoded state.

Validation follows this order. Nested failures are propagated
through the typed canonical wire error boundary.

The decoder MUST NOT repair malformed or inconsistent material.

Lengths that cannot be represented by the implementation
are rejected. Claimed component lengths exceeding the
remaining input are rejected before slicing.

A successful decode MUST reproduce the same canonical bytes
when re-encoded.

## 5. Architectural boundaries

Topology descriptor != Stable Authority Identity

Topology descriptor != structural authorization

Valid mathematical position != operational placement

Coordinate equality != authority identity equality

Canonical representation != cryptographic commitment

Descriptor construction and decoding establish mathematical
consistency only.

They do not establish accepted structural state, namespace
ownership, parent authorization, or SRA binding.

These contexts belong to separate governing authority contracts.

## 6. Cryptographic boundary

No digest operation, new cryptographic domain, hash suite,
or identity derivation is introduced.

No third-party production dependency is introduced.

## 7. Conformance

The topology-address-v1.tsv fixture provides canonical byte
vectors derived from existing baseline mathematical fixtures.

The secondary Python generator reconstructs descriptor and
nested canonical bytes independently of the Rust encoder.

It reuses established mathematical fixture values and is not
an independent reproduction of FER mathematical evaluation.

The TSV file is a conformance artifact, not a production
wire representation.

Independent external conformance reproduction and external
security certification are not claimed.

## 8. Resource considerations

This profile introduces no new mathematical depth limit.

Implementations processing untrusted inputs must consider
memory and computational resource limits, including the cost
of arbitrary-precision FER evaluation.

Successful canonical parsing does not establish that an
input is inexpensive to process.

Deployment-specific resource policy remains outside this
canonical representation contract.
