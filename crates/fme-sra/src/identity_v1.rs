use fme_crypto::{DomainId, HashSuiteId};

use crate::{SingularityRootArtifactV1, SraCommitmentError, SraCommitmentV1, commit_sra};

/// Identifier for the Phase 011 stable SRA identity profile.
pub const SRA_IDENTITY_PROFILE_ID: &str = "FME-SRA-STABLE-IDENTITY-V1";

/// Stable identity of a canonical historical Singularity Root Artifact.
///
/// This identity retains the original typed SRA commitment.
/// It does not introduce another cryptographic digest operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StableSraIdentityV1 {
    commitment: SraCommitmentV1,
}

impl StableSraIdentityV1 {
    pub const fn profile_id(&self) -> &'static str {
        SRA_IDENTITY_PROFILE_ID
    }

    pub const fn commitment(&self) -> &SraCommitmentV1 {
        &self.commitment
    }

    pub const fn domain(&self) -> DomainId {
        self.commitment.domain()
    }

    pub const fn hash_suite(&self) -> HashSuiteId {
        self.commitment.hash_suite()
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.commitment.as_bytes()
    }
}

/// Derive stable identity under the original SRA commitment profile.
pub fn derive_sra_identity(
    artifact: &SingularityRootArtifactV1,
) -> Result<StableSraIdentityV1, SraCommitmentError> {
    Ok(StableSraIdentityV1 {
        commitment: commit_sra(artifact)?,
    })
}
