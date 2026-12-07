use fme_authority::{
    MaterializationCandidateV1, MaterializationPathV1, PrimaryTrunkDeclarationV1,
    PrimaryTrunkIdentityMaterialV1, STRUCTURAL_OPERATION_MAGIC, STRUCTURAL_OPERATION_PROFILE_ID,
    STRUCTURAL_OPERATION_WIRE_VERSION, StructuralOperationV1, TopologyAddressDescriptorV1,
    derive_authority_identity, encode_authority_identity_material, encode_structural_operation,
};

use fme_crypto::HashSuiteId;

use fme_sra::{SingularityRootArtifactV1, derive_sra_identity};

fn material(
    declaration: &[u8],
    hh_profile: &str,
    path: &str,
    identity_suite: HashSuiteId,
) -> PrimaryTrunkIdentityMaterialV1 {
    let artifact =
        SingularityRootArtifactV1::new(b"example-system".to_vec(), HashSuiteId::Sha2_256, None)
            .unwrap();

    let root = derive_sra_identity(&artifact).unwrap();

    let candidate = MaterializationCandidateV1::new(root, MaterializationPathV1::PrimaryTrunk);

    let declaration = PrimaryTrunkDeclarationV1::new(candidate, declaration.to_vec()).unwrap();

    let topology = TopologyAddressDescriptorV1::baseline(path.parse().unwrap()).unwrap();

    PrimaryTrunkIdentityMaterialV1::new(
        declaration,
        hh_profile.to_owned(),
        topology,
        identity_suite,
    )
    .unwrap()
}

fn baseline() -> StructuralOperationV1 {
    StructuralOperationV1::primary_trunk_materialization(material(
        b"primary",
        "TEST-HH-V1",
        "01",
        HashSuiteId::Sha2_256,
    ))
}

fn read_component<'a>(input: &mut &'a [u8]) -> &'a [u8] {
    let length = u64::from_be_bytes(input[..8].try_into().unwrap());

    let length = usize::try_from(length).unwrap();

    let (component, remaining) = input[8..].split_at(length);

    *input = remaining;

    component
}

#[test]
fn operation_retains_validated_identity_material() {
    let original = material(b"primary", "TEST-HH-V1", "01", HashSuiteId::Sha2_256);

    let operation = StructuralOperationV1::primary_trunk_materialization(original.clone());

    assert_eq!(operation.material(), &original);

    assert_eq!(operation.profile_id(), "FME-STRUCTURAL-OPERATION-V1");
}

#[test]
fn canonical_header_and_operation_class_are_explicit() {
    let bytes = encode_structural_operation(&baseline()).unwrap();

    assert_eq!(STRUCTURAL_OPERATION_MAGIC, *b"FMEO");
    assert_eq!(STRUCTURAL_OPERATION_WIRE_VERSION, 1);

    assert_eq!(&bytes[..4], b"FMEO");
    assert_eq!(bytes[4], 1);

    let mut input = &bytes[5..];

    let profile = read_component(&mut input);

    assert_eq!(profile, b"FME-STRUCTURAL-OPERATION-V1");

    assert_eq!(profile, STRUCTURAL_OPERATION_PROFILE_ID.as_bytes());

    assert_eq!(input[0], 1);
}

#[test]
fn nested_identity_payload_is_preserved_exactly() {
    let operation = baseline();

    let expected = encode_authority_identity_material(operation.material()).unwrap();

    let bytes = encode_structural_operation(&operation).unwrap();

    let mut input = &bytes[5..];

    read_component(&mut input);

    assert_eq!(input[0], 1);

    input = &input[1..];

    let payload = read_component(&mut input);

    assert_eq!(payload, expected.as_slice());
    assert_eq!(&payload[..4], b"FMEI");
    assert!(input.is_empty());
}

#[test]
fn operation_encoding_is_deterministic() {
    let first = baseline();
    let second = baseline();

    assert_eq!(first, second);
    assert_eq!(first, first.clone());

    assert_eq!(
        encode_structural_operation(&first).unwrap(),
        encode_structural_operation(&second).unwrap(),
    );
}

#[test]
fn operation_encoding_preserves_historical_identity() {
    let operation = StructuralOperationV1::primary_trunk_materialization(material(
        b"primary",
        "TEST-HH-V1",
        "01",
        HashSuiteId::Sha2_512,
    ));

    let before = operation.material().declaration().root_identity().clone();

    encode_structural_operation(&operation).unwrap();

    assert_eq!(operation.material().declaration().root_identity(), &before,);

    assert_eq!(before.hash_suite(), HashSuiteId::Sha2_256,);

    assert_eq!(operation.material().identity_suite(), HashSuiteId::Sha2_512,);
}

#[test]
fn operation_encoding_does_not_alter_identity_derivation() {
    let operation = baseline();

    let before = derive_authority_identity(operation.material()).unwrap();

    encode_structural_operation(&operation).unwrap();

    let after = derive_authority_identity(operation.material()).unwrap();

    assert_eq!(before, after);
}

#[test]
fn distinct_variable_length_fields_remain_distinct() {
    let left = StructuralOperationV1::primary_trunk_materialization(material(
        b"a",
        "bc",
        "",
        HashSuiteId::Sha2_256,
    ));

    let right = StructuralOperationV1::primary_trunk_materialization(material(
        b"ab",
        "c",
        "",
        HashSuiteId::Sha2_256,
    ));

    assert_ne!(
        encode_structural_operation(&left).unwrap(),
        encode_structural_operation(&right).unwrap(),
    );
}

#[test]
fn opaque_binary_declaration_is_preserved() {
    let declaration = [0x00, 0xff, 0x80, 0x41];

    let operation = StructuralOperationV1::primary_trunk_materialization(material(
        &declaration,
        "TEST-HH-V1",
        "",
        HashSuiteId::Sha2_256,
    ));

    assert_eq!(
        operation.material().declaration().declaration_material(),
        &declaration,
    );

    let bytes = encode_structural_operation(&operation).unwrap();

    assert!(
        bytes
            .windows(declaration.len())
            .any(|window| window == declaration),
    );
}

#[test]
fn deep_topology_operation_encoding_is_deterministic() {
    let path = "01".repeat(256);

    let operation = StructuralOperationV1::primary_trunk_materialization(material(
        b"primary",
        "TEST-HH-V1",
        &path,
        HashSuiteId::Sha2_256,
    ));

    assert_eq!(
        encode_structural_operation(&operation).unwrap(),
        encode_structural_operation(&operation).unwrap(),
    );
}

#[test]
fn declared_profile_remains_syntactic_only() {
    let profile = "TEST_Unregistered.Profile-V1";

    let operation = StructuralOperationV1::primary_trunk_materialization(material(
        b"primary",
        profile,
        "",
        HashSuiteId::Sha2_256,
    ));

    assert_eq!(operation.material().hashhelix_profile_id(), profile,);

    assert!(encode_structural_operation(&operation).is_ok());
}

const OPERATION_FIXTURE: &str =
    include_str!("../../../conformance/structural-operation-v1/structural-operation-v1.tsv");

fn decode_fixture_hex(value: &str) -> Vec<u8> {
    assert_eq!(value.len() % 2, 0);

    (0..value.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&value[index..index + 2], 16).unwrap())
        .collect()
}

#[test]
fn reference_vectors_match_exact_structural_operation_bytes() {
    use fme_authority::AuthorityIdentityErrorV1;
    use std::collections::HashSet;

    let mut lines = OPERATION_FIXTURE.lines();

    assert_eq!(
        lines.next().unwrap(),
        concat!(
            "id\tkind\troot_vector_id\tnamespace_hex\t",
            "root_seed_hex\troot_suite\troot_digest_hex\t",
            "declaration_hex\thashhelix_profile_hex\tpath\t",
            "topology_hex\tidentity_suite\tidentity_payload_hex\t",
            "operation_hex\texpected_error"
        )
    );

    let mut identifiers = HashSet::new();
    let mut operations = HashSet::new();
    let mut suite_pairs = HashSet::new();

    let mut positive = 0;
    let mut negative = 0;

    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();

        assert_eq!(fields.len(), 15);

        let id = fields[0];

        assert!(identifiers.insert(id), "{id}: duplicate vector identifier",);

        let namespace = decode_fixture_hex(fields[3]);

        let seed = match fields[4] {
            "-" => None,
            value => Some(decode_fixture_hex(value)),
        };

        let root_suite = HashSuiteId::from_bytes(fields[5].as_bytes()).unwrap();

        let identity_suite = HashSuiteId::from_bytes(fields[11].as_bytes()).unwrap();

        let artifact = SingularityRootArtifactV1::new(namespace, root_suite, seed).unwrap();

        let root = derive_sra_identity(&artifact).unwrap();

        assert_eq!(
            root.as_bytes(),
            decode_fixture_hex(fields[6]),
            "{id}: historical root digest",
        );

        assert_eq!(root.hash_suite(), root_suite, "{id}: historical root suite",);

        let candidate = MaterializationCandidateV1::new(root, MaterializationPathV1::PrimaryTrunk);

        let declaration =
            PrimaryTrunkDeclarationV1::new(candidate, decode_fixture_hex(fields[7])).unwrap();

        let profile = String::from_utf8(decode_fixture_hex(fields[8])).unwrap();

        let topology = TopologyAddressDescriptorV1::baseline(fields[9].parse().unwrap()).unwrap();

        assert_eq!(
            fme_authority::encode_topology_address(&topology,).unwrap(),
            decode_fixture_hex(fields[10]),
            "{id}: canonical topology descriptor",
        );

        let result =
            PrimaryTrunkIdentityMaterialV1::new(declaration, profile, topology, identity_suite);

        match fields[1] {
            "success" => {
                positive += 1;

                let material = result.unwrap();

                assert_eq!(
                    encode_authority_identity_material(&material,).unwrap(),
                    decode_fixture_hex(fields[12]),
                    "{id}: sealed FMEI payload",
                );

                let operation = StructuralOperationV1::primary_trunk_materialization(material);

                let encoded = encode_structural_operation(&operation).unwrap();

                assert_eq!(
                    encoded,
                    decode_fixture_hex(fields[13]),
                    "{id}: canonical FMEO operation",
                );

                assert_eq!(
                    encoded,
                    encode_structural_operation(&operation,).unwrap(),
                    "{id}: deterministic encoding",
                );

                assert!(
                    operations.insert(encoded),
                    "{id}: duplicate positive encoding",
                );

                suite_pairs.insert((fields[5], fields[11]));

                assert_eq!(fields[14], "-");
            }

            "failure" => {
                negative += 1;

                match (fields[14], result) {
                    (
                        "EmptyHashHelixProfile",
                        Err(AuthorityIdentityErrorV1::EmptyHashHelixProfile),
                    ) => {}

                    (
                        "InvalidHashHelixProfile",
                        Err(AuthorityIdentityErrorV1::InvalidHashHelixProfile),
                    ) => {}

                    (expected, actual) => {
                        panic!("{id}: expected {expected}, got {actual:?}");
                    }
                }

                assert_eq!(fields[12], "-");
                assert_eq!(fields[13], "-");
            }

            kind => {
                panic!("{id}: unsupported vector kind {kind}");
            }
        }
    }

    assert_eq!(positive, 30);
    assert_eq!(negative, 7);
    assert_eq!(identifiers.len(), 37);
    assert_eq!(operations.len(), 30);

    assert_eq!(
        suite_pairs,
        HashSet::from([
            ("SHA2-256", "SHA2-256"),
            ("SHA2-256", "SHA2-512"),
            ("SHA2-512", "SHA2-256"),
            ("SHA2-512", "SHA2-512"),
        ]),
    );
}
