use crate::{MaterializationCandidateV1, MaterializationPathV1};
use fme_sra::StableSraIdentityV1;

pub const PRIMARY_TRUNK_DECLARATION_PROFILE_ID: &str = "FME-PRIMARY-TRUNK-DECLARATION-V1";

/// Deterministic declaration construction failures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimaryTrunkDeclarationErrorV1 {
    InvalidMaterializationPath,
    EmptyDeclarationMaterial,
}

/// Prospective Primary Trunk declaration.
///
/// Construction does not establish acceptance, authorization,
/// topology placement, or operational materialization.
///
/// ```compile_fail,E0451
/// use fme_authority::{
///     MaterializationCandidateV1, PrimaryTrunkDeclarationV1,
/// };
/// fn bypass(candidate: MaterializationCandidateV1) {
///     let _ = PrimaryTrunkDeclarationV1 {
///         candidate,
///         declaration_material: vec![],
///     };
/// }
/// ```
///
/// ```compile_fail,E0616
/// use fme_authority::PrimaryTrunkDeclarationV1;
/// fn mutate(declaration: &mut PrimaryTrunkDeclarationV1) {
///     declaration.declaration_material.clear();
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrimaryTrunkDeclarationV1 {
    candidate: MaterializationCandidateV1,
    declaration_material: Vec<u8>,
}

impl PrimaryTrunkDeclarationV1 {
    pub fn new(
        candidate: MaterializationCandidateV1,
        declaration_material: Vec<u8>,
    ) -> Result<Self, PrimaryTrunkDeclarationErrorV1> {
        if candidate.path() != MaterializationPathV1::PrimaryTrunk {
            return Err(PrimaryTrunkDeclarationErrorV1::InvalidMaterializationPath);
        }

        if declaration_material.is_empty() {
            return Err(PrimaryTrunkDeclarationErrorV1::EmptyDeclarationMaterial);
        }

        Ok(Self {
            candidate,
            declaration_material,
        })
    }

    pub const fn profile_id(&self) -> &'static str {
        PRIMARY_TRUNK_DECLARATION_PROFILE_ID
    }

    pub const fn root_identity(&self) -> &StableSraIdentityV1 {
        self.candidate.root_identity()
    }

    pub const fn candidate(&self) -> &MaterializationCandidateV1 {
        &self.candidate
    }

    pub fn declaration_material(&self) -> &[u8] {
        &self.declaration_material
    }
}
