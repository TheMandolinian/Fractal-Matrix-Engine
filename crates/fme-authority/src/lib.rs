#![forbid(unsafe_code)]

//! Structural authority boundaries for the Fractal Matrix Engine.
//!
//! Phase 012 establishes materialization candidate semantics.
//!
//! Phase 015 establishes prospective Primary Trunk identity derivation.
//!
//! Candidate construction and identity derivation do not establish
//! accepted structural authority, operational materialization,
//! authorization, or HashHelix event progression.

pub mod materialization_v1;

pub use materialization_v1::{
    MATERIALIZATION_BOUNDARY_PROFILE_ID, MaterializationCandidateV1, MaterializationPathV1,
};

pub mod primary_trunk_v1;

pub use primary_trunk_v1::{
    PRIMARY_TRUNK_DECLARATION_PROFILE_ID, PrimaryTrunkDeclarationErrorV1, PrimaryTrunkDeclarationV1,
};

pub mod topology_address_v1;

pub use topology_address_v1::{
    BaselineTopologyAddressV1, TOPOLOGY_ADDRESS_MAGIC, TOPOLOGY_ADDRESS_PROFILE_ID,
    TOPOLOGY_ADDRESS_WIRE_VERSION, TopologyAddressDescriptorV1, TopologyAddressErrorV1,
    decode_topology_address, encode_topology_address,
};

pub mod authority_identity_v1;

pub use authority_identity_v1::{
    AUTHORITY_IDENTITY_MAGIC, AUTHORITY_IDENTITY_PROFILE_ID, AUTHORITY_IDENTITY_WIRE_VERSION,
    AuthorityIdentityErrorV1, PrimaryTrunkIdentityMaterialV1, ProspectiveAuthorityIdentityV1,
    derive_authority_identity, encode_authority_identity_material,
};

pub mod structural_operation_v1;

pub use structural_operation_v1::{
    STRUCTURAL_OPERATION_MAGIC, STRUCTURAL_OPERATION_PROFILE_ID, STRUCTURAL_OPERATION_WIRE_VERSION,
    StructuralOperationErrorV1, StructuralOperationV1, encode_structural_operation,
};
