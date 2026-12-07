# Implementation Scope

The initial Fractal Matrix Engine repository implements the exact mathematical
core of the baseline Fractal Evaluation Rule profile:

`FME-FER-AFFINE-2D-BINARY-V1`

Initial scope includes:

- exact root state;
- binary transform selectors;
- logical baseline paths;
- exact `P`, `Q`, and depth state;
- exact `F0` recurrence;
- exact `F1` recurrence;
- evaluation from the root;
- continuation from retained exact parent state;
- deterministic malformed-path failure;
- versioned canonical production wire encoding for baseline paths and exact
  states;
- deterministic malformed and noncanonical wire rejection;
- conformance fixtures;
- unit/integration testing;
- benchmark instrumentation;
- versioned cryptographic-domain and hash-suite registries;
- canonical domain-separated cryptographic preimage framing;
- deterministic registered SHA2-256 and SHA2-512 digest execution;
- baseline `SingularityRootArtifactV1` semantics;
- versioned canonical production wire encoding for the baseline SRA;
- deterministic malformed and noncanonical SRA rejection;
- baseline SRA cryptographic commitment profile `FME-SRA-COMMITMENT-V1`;
- deterministic SRA commitment generation through the registered
  `FME/SINGULARITY/V1` preimage and hash-suite pipeline;
- baseline Stable SRA Identity profile `FME-SRA-STABLE-IDENTITY-V1`;
- deterministic typed Stable SRA Identity derivation through the original
  historical SRA commitment;
- baseline Authority Domain materialization boundary profile
  `FME-AUTHORITY-MATERIALIZATION-BOUNDARY-V1`;
- typed prospective materialization candidates retaining historical SRA identity;
- distinct Primary Trunk and descendant materialization intent;
- baseline Primary Trunk declaration profile
  `FME-PRIMARY-TRUNK-DECLARATION-V1`;
- typed prospective Primary Trunk declarations;
- deterministic declaration validation and rejection;
- profile-aware Topology Address Descriptor contract
  `FME-TOPOLOGY-ADDRESS-DESCRIPTOR-V1`;
- canonical baseline topology descriptor serialization;
- deterministic path and exact-state consistency verification;
- canonical descriptor rejection and conformance fixtures;
- baseline Stable Authority Identity profile
  `FME-AUTHORITY-STABLE-IDENTITY-V1`;
- typed prospective Primary Trunk identity material;
- canonical FMEI identity payload encoding;
- historical typed SRA identity preservation;
- explicit declaration, HashHelix Profile, topology, and
  identity hash-suite binding;
- deterministic prospective Authority Domain identity
  derivation through registered cryptographic primitives;
- baseline canonical prospective structural operation profile
  `FME-STRUCTURAL-OPERATION-V1`;
- typed `StructuralOperationV1` retaining validated Primary Trunk
  identity material;
- deterministic versioned FMEO canonical encoding;
- explicit prospective Primary Trunk operation discriminator;
- exact nested Phase 015 FMEI payload preservation;
- immutable operation material access and typed encoding errors;
- Rust behavioral and canonical conformance verification;
- secondary Python FMEO framing reproduction.

The initial scope does not include:

- HashHelix accepted-event authority;
- operational Authority Domain materialization;
- descendant Stable Authority Identity derivation;
- recognition of prospective identities as accepted authority;
- operational HashHelix Profile validation;
- accepted structural transition execution;
- descendant structural operation encoding;
- standalone FMEO and FMEI wire decoding;
- structural operation digest generation;
- complete structural authorization target binding;
- structural authorization policy and evidence verification;
- accepted resulting structural lifecycle-state semantics;
- deterministic placement allocation;
- duplicate operational materialization prevention;
- Authority Domain Commitments;
- MMR history commitments;
- authenticated state trees;
- Proof Capsules;
- archive infrastructure;
- authorization;
- cross-domain coordination;
- multidimensional FER profiles.

Architecture-permitted behavior is not treated as implemented behavior.
