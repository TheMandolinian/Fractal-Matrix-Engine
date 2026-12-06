use fme_sra::StableSraIdentityV1;

/// Identifier for the Phase 012 materialization boundary.
pub const MATERIALIZATION_BOUNDARY_PROFILE_ID: &str = "FME-AUTHORITY-MATERIALIZATION-BOUNDARY-V1";

/// Prospective structural authority path.
///
/// Selecting a path does not establish authorization.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterializationPathV1 {
    PrimaryTrunk,
    Descendant,
}

/// Prospective materialization intent.
///
/// This type does not represent an accepted declaration,
/// an operational Authority Domain, or authorization.
///
/// External callers cannot construct this type through
/// direct access to its private fields.
///
/// ```compile_fail,E0451
/// use fme_authority::{
///     MaterializationCandidateV1, MaterializationPathV1,
/// };
/// use fme_sra::StableSraIdentityV1;
///
/// fn construct(root: StableSraIdentityV1) {
///     let _candidate = MaterializationCandidateV1 {
///         root_identity: root,
///         path: MaterializationPathV1::PrimaryTrunk,
///     };
/// }
/// ```
///
/// External callers cannot mutate the retained root identity.
///
/// ```compile_fail,E0616
/// use fme_authority::MaterializationCandidateV1;
/// use fme_sra::StableSraIdentityV1;
///
/// fn replace_root(
///     candidate: &mut MaterializationCandidateV1,
///     root: StableSraIdentityV1,
/// ) {
///     candidate.root_identity = root;
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaterializationCandidateV1 {
    root_identity: StableSraIdentityV1,
    path: MaterializationPathV1,
}

impl MaterializationCandidateV1 {
    /// Construct prospective intent under a historical SRA.
    pub fn new(root_identity: StableSraIdentityV1, path: MaterializationPathV1) -> Self {
        Self {
            root_identity,
            path,
        }
    }

    pub const fn profile_id(&self) -> &'static str {
        MATERIALIZATION_BOUNDARY_PROFILE_ID
    }

    pub const fn root_identity(&self) -> &StableSraIdentityV1 {
        &self.root_identity
    }

    pub const fn path(&self) -> MaterializationPathV1 {
        self.path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_candidate_traits<T: Clone + Eq + core::fmt::Debug>() {}

    #[test]
    fn candidate_supports_deterministic_value_semantics() {
        assert_candidate_traits::<MaterializationCandidateV1>();
    }

    #[test]
    fn authority_paths_are_distinct() {
        assert_ne!(
            MaterializationPathV1::PrimaryTrunk,
            MaterializationPathV1::Descendant
        );
    }

    #[test]
    fn materialization_profile_is_stable() {
        assert_eq!(
            MATERIALIZATION_BOUNDARY_PROFILE_ID,
            "FME-AUTHORITY-MATERIALIZATION-BOUNDARY-V1"
        );
    }
}
