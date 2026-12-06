#![forbid(unsafe_code)]

//! Structural authority boundaries for the Fractal Matrix Engine.
//!
//! Phase 012 establishes materialization candidate semantics.
//!
//! Candidate construction does not establish accepted structural
//! authority, operational materialization, authorization,
//! Stable Authority Identity, or HashHelix event progression.

pub mod materialization_v1;

pub use materialization_v1::{
    MATERIALIZATION_BOUNDARY_PROFILE_ID, MaterializationCandidateV1, MaterializationPathV1,
};

pub mod primary_trunk_v1;

pub use primary_trunk_v1::{
    PRIMARY_TRUNK_DECLARATION_PROFILE_ID, PrimaryTrunkDeclarationErrorV1, PrimaryTrunkDeclarationV1,
};
