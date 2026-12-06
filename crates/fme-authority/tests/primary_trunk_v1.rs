use fme_authority::{
    MaterializationCandidateV1, MaterializationPathV1, PRIMARY_TRUNK_DECLARATION_PROFILE_ID,
    PrimaryTrunkDeclarationErrorV1, PrimaryTrunkDeclarationV1,
};
use fme_crypto::HashSuiteId;
use fme_sra::{SingularityRootArtifactV1, derive_sra_identity};

fn candidate(
    namespace: &[u8],
    suite: HashSuiteId,
    path: MaterializationPathV1,
) -> MaterializationCandidateV1 {
    let sra = SingularityRootArtifactV1::new(namespace.to_vec(), suite, None).unwrap();

    MaterializationCandidateV1::new(derive_sra_identity(&sra).unwrap(), path)
}

fn primary() -> MaterializationCandidateV1 {
    candidate(
        b"system",
        HashSuiteId::Sha2_256,
        MaterializationPathV1::PrimaryTrunk,
    )
}

#[test]
fn declaration_preserves_root_and_material() {
    for suite in [HashSuiteId::Sha2_256, HashSuiteId::Sha2_512] {
        let c = candidate(b"system", suite, MaterializationPathV1::PrimaryTrunk);

        let d = PrimaryTrunkDeclarationV1::new(c.clone(), vec![0, 255]).unwrap();

        assert_eq!(d.root_identity(), c.root_identity());
        assert_eq!(d.candidate(), &c);
        assert_eq!(d.declaration_material(), &[0, 255]);
        assert_eq!(d.profile_id(), PRIMARY_TRUNK_DECLARATION_PROFILE_ID,);
    }
}

#[test]
fn identical_declarations_are_equal() {
    let a = PrimaryTrunkDeclarationV1::new(primary(), vec![1]).unwrap();

    let b = PrimaryTrunkDeclarationV1::new(primary(), vec![1]).unwrap();

    assert_eq!(a, b);
}

#[test]
fn distinct_material_produces_distinct_declarations() {
    let a = PrimaryTrunkDeclarationV1::new(primary(), vec![1]).unwrap();

    let b = PrimaryTrunkDeclarationV1::new(primary(), vec![2]).unwrap();

    assert_ne!(a, b);
}

#[test]
fn descendant_candidates_are_rejected() {
    let c = candidate(
        b"system",
        HashSuiteId::Sha2_256,
        MaterializationPathV1::Descendant,
    );

    assert_eq!(
        PrimaryTrunkDeclarationV1::new(c, vec![1]),
        Err(PrimaryTrunkDeclarationErrorV1::InvalidMaterializationPath),
    );
}

#[test]
fn empty_declaration_material_is_rejected() {
    assert_eq!(
        PrimaryTrunkDeclarationV1::new(primary(), vec![]),
        Err(PrimaryTrunkDeclarationErrorV1::EmptyDeclarationMaterial),
    );
}

#[test]
fn distinct_roots_produce_distinct_declarations() {
    let a = PrimaryTrunkDeclarationV1::new(primary(), vec![1]).unwrap();

    let b = PrimaryTrunkDeclarationV1::new(
        candidate(
            b"other-system",
            HashSuiteId::Sha2_256,
            MaterializationPathV1::PrimaryTrunk,
        ),
        vec![1],
    )
    .unwrap();

    assert_ne!(a, b);
}

#[test]
fn invalid_path_precedes_empty_material() {
    let c = candidate(
        b"system",
        HashSuiteId::Sha2_256,
        MaterializationPathV1::Descendant,
    );

    assert_eq!(
        PrimaryTrunkDeclarationV1::new(c, vec![]),
        Err(PrimaryTrunkDeclarationErrorV1::InvalidMaterializationPath),
    );
}
