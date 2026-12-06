use fme_authority::{
    MATERIALIZATION_BOUNDARY_PROFILE_ID, MaterializationCandidateV1, MaterializationPathV1,
};
use fme_crypto::HashSuiteId;
use fme_sra::{SingularityRootArtifactV1, StableSraIdentityV1, derive_sra_identity};

fn identity(namespace: &[u8], suite: HashSuiteId, seed: Option<Vec<u8>>) -> StableSraIdentityV1 {
    let artifact = SingularityRootArtifactV1::new(namespace.to_vec(), suite, seed).unwrap();

    derive_sra_identity(&artifact).unwrap()
}

#[test]
fn candidate_preserves_historical_identity() {
    for suite in [HashSuiteId::Sha2_256, HashSuiteId::Sha2_512] {
        let root = identity(b"system", suite, None);
        let candidate =
            MaterializationCandidateV1::new(root.clone(), MaterializationPathV1::PrimaryTrunk);

        assert_eq!(candidate.root_identity(), &root);
        assert_eq!(candidate.profile_id(), MATERIALIZATION_BOUNDARY_PROFILE_ID);
        assert_eq!(candidate.path(), MaterializationPathV1::PrimaryTrunk);
    }
}

#[test]
fn identical_inputs_produce_equal_candidates() {
    let a = MaterializationCandidateV1::new(
        identity(b"system", HashSuiteId::Sha2_256, None),
        MaterializationPathV1::PrimaryTrunk,
    );

    let b = MaterializationCandidateV1::new(
        identity(b"system", HashSuiteId::Sha2_256, None),
        MaterializationPathV1::PrimaryTrunk,
    );

    assert_eq!(a, b);
}

#[test]
fn different_authority_paths_remain_distinct() {
    let root = identity(b"system", HashSuiteId::Sha2_256, None);

    let primary =
        MaterializationCandidateV1::new(root.clone(), MaterializationPathV1::PrimaryTrunk);

    let descendant = MaterializationCandidateV1::new(root, MaterializationPathV1::Descendant);

    assert_ne!(primary, descendant);
    assert_eq!(primary.root_identity(), descendant.root_identity());
}

#[test]
fn candidates_preserve_root_distinctions() {
    let roots = [
        identity(b"system-a", HashSuiteId::Sha2_256, None),
        identity(b"system-b", HashSuiteId::Sha2_256, None),
        identity(b"system-a", HashSuiteId::Sha2_512, None),
        identity(b"system-a", HashSuiteId::Sha2_256, Some(vec![0])),
        identity(b"system-a", HashSuiteId::Sha2_256, Some(vec![1])),
    ];

    let candidates: Vec<_> = roots
        .into_iter()
        .map(|root| MaterializationCandidateV1::new(root, MaterializationPathV1::PrimaryTrunk))
        .collect();

    for (i, a) in candidates.iter().enumerate() {
        for b in candidates.iter().skip(i + 1) {
            assert_ne!(a, b);
        }
    }
}
