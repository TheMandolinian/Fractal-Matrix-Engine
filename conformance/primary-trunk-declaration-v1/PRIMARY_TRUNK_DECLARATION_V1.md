# FME Primary Trunk Declaration V1

Profile: FME-PRIMARY-TRUNK-DECLARATION-V1

Phase: 013

## Architectural Authority

Whitepaper sections: 7.4, 8.1, 8.3, 10.4,
10.7, 17.7, 17.9, and 17.10.

## Declaration Contract

A declaration SHALL retain a Phase 012 materialization
candidate and nonempty opaque declaration material.

The candidate SHALL preserve its historical Stable SRA
Identity and SHALL select the PrimaryTrunk path.

An ordinary operational parent SHALL NOT be required.

## Deterministic Rejection

Non-PrimaryTrunk paths SHALL return InvalidMaterializationPath.

Empty declaration material SHALL return EmptyDeclarationMaterial.

Path validation SHALL precede material validation.

## Value Semantics

Identical inputs SHALL produce equal declaration values.

Declaration fields SHALL remain private.

Historical SRA Identity SHALL remain unchanged.

## Declaration Material

Material consists of nonempty opaque bytes.

No normalization, hashing, or semantic interpretation
is performed.

These bytes are not a normative canonical wire format.

## Governing Invariants

Prospective declaration != accepted declaration

Declaration material != canonical wire representation

Stable SRA Identity != structural authorization

Declaration equality != Stable Authority Identity

Declaration construction != operational materialization

## Compatibility and Exclusions

All sealed Phase 012 semantics SHALL remain unchanged.

No new dependencies, cryptographic domains, digest
operations, or hash suites are introduced.

Acceptance, authorization, topology placement,
operational materialization, Stable Authority Identity,
and accepted structural history remain outside scope.
