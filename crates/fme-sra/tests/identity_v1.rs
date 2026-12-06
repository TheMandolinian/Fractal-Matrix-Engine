use fme_crypto::{DomainId, HashSuiteId};
use fme_sra::{
    SRA_IDENTITY_PROFILE_ID, SingularityRootArtifactV1, commit_sra, derive_sra_identity,
};

fn artifact(
    namespace: &[u8],
    suite: HashSuiteId,
    seed: Option<Vec<u8>>,
) -> SingularityRootArtifactV1 {
    SingularityRootArtifactV1::new(namespace.to_vec(), suite, seed).unwrap()
}

#[test]
fn identity_retains_original_commitment() {
    for suite in [HashSuiteId::Sha2_256, HashSuiteId::Sha2_512] {
        let sra = artifact(b"example-system", suite, None);
        let commitment = commit_sra(&sra).unwrap();
        let identity = derive_sra_identity(&sra).unwrap();

        assert_eq!(identity.profile_id(), SRA_IDENTITY_PROFILE_ID);
        assert_eq!(identity.domain(), DomainId::SingularityV1);
        assert_eq!(identity.hash_suite(), suite);
        assert_eq!(identity.commitment(), &commitment);
        assert_eq!(identity.as_bytes(), commitment.as_bytes());
        assert_eq!(identity.as_bytes().len(), suite.digest_len());
    }
}

#[test]
fn identity_is_deterministic() {
    let a = artifact(b"example-system", HashSuiteId::Sha2_256, None);
    let b = artifact(b"example-system", HashSuiteId::Sha2_256, None);

    assert_eq!(
        derive_sra_identity(&a).unwrap(),
        derive_sra_identity(&b).unwrap()
    );
}

#[test]
fn identity_binds_namespace() {
    let a = artifact(b"system-a", HashSuiteId::Sha2_256, None);
    let b = artifact(b"system-b", HashSuiteId::Sha2_256, None);

    assert_ne!(
        derive_sra_identity(&a).unwrap(),
        derive_sra_identity(&b).unwrap()
    );
}

#[test]
fn identity_binds_root_seed_presence() {
    let a = artifact(b"system", HashSuiteId::Sha2_256, None);
    let b = artifact(b"system", HashSuiteId::Sha2_256, Some(vec![0]));

    assert_ne!(
        derive_sra_identity(&a).unwrap(),
        derive_sra_identity(&b).unwrap()
    );
}

#[test]
fn identity_binds_root_seed_content() {
    let a = artifact(b"system", HashSuiteId::Sha2_256, Some(vec![1]));
    let b = artifact(b"system", HashSuiteId::Sha2_256, Some(vec![2]));

    assert_ne!(
        derive_sra_identity(&a).unwrap(),
        derive_sra_identity(&b).unwrap()
    );
}

#[test]
fn identity_preserves_hash_suite_distinction() {
    let a = artifact(b"system", HashSuiteId::Sha2_256, None);
    let b = artifact(b"system", HashSuiteId::Sha2_512, None);

    assert_ne!(
        derive_sra_identity(&a).unwrap(),
        derive_sra_identity(&b).unwrap()
    );
}
