use std::collections::HashSet;

use fme_authority::{
    AUTHORITY_IDENTITY_MAGIC, AUTHORITY_IDENTITY_PROFILE_ID, AUTHORITY_IDENTITY_WIRE_VERSION,
    AuthorityIdentityErrorV1, MaterializationCandidateV1, MaterializationPathV1,
    PrimaryTrunkDeclarationV1, PrimaryTrunkIdentityMaterialV1, TopologyAddressDescriptorV1,
    derive_authority_identity, encode_authority_identity_material, encode_topology_address,
};

use fme_crypto::{DomainId, HashSuiteId, decode_preimage, encode_preimage};

use fme_sra::{SingularityRootArtifactV1, derive_sra_identity};

const FIXTURE: &str =
    include_str!("../../../conformance/authority-identity-v1/authority-identity-v1.tsv");

fn decode_hex(value: &str) -> Vec<u8> {
    assert_eq!(value.len() % 2, 0);

    (0..value.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&value[i..i + 2], 16).unwrap())
        .collect()
}

fn suite(value: &str) -> HashSuiteId {
    HashSuiteId::from_bytes(value.as_bytes()).unwrap()
}

fn material(
    namespace: &[u8],
    seed: Option<Vec<u8>>,
    root_suite: HashSuiteId,
    declaration: &[u8],
    hh_profile: &str,
    path: &str,
    identity_suite: HashSuiteId,
) -> Result<PrimaryTrunkIdentityMaterialV1, AuthorityIdentityErrorV1> {
    let artifact = SingularityRootArtifactV1::new(namespace.to_vec(), root_suite, seed).unwrap();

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
}

fn baseline(
    declaration: &[u8],
    profile: &str,
    path: &str,
    identity_suite: HashSuiteId,
) -> PrimaryTrunkIdentityMaterialV1 {
    material(
        b"example-system",
        None,
        HashSuiteId::Sha2_256,
        declaration,
        profile,
        path,
        identity_suite,
    )
    .unwrap()
}

#[test]
fn reference_vectors_match_exact_identity_bytes() {
    let mut lines = FIXTURE.lines();

    assert_eq!(
        lines.next().unwrap(),
        concat!(
            "id\tkind\troot_vector_id\tnamespace_hex\t",
            "root_seed_hex\troot_suite\troot_digest_hex\t",
            "declaration_hex\thashhelix_profile_hex\tpath\t",
            "topology_hex\tidentity_suite\tpayload_hex\t",
            "preimage_hex\tidentity_digest_hex\texpected_error"
        )
    );

    let mut identifiers = HashSet::new();
    let mut payloads = HashSet::new();
    let mut identities = HashSet::new();

    let mut positive = 0;
    let mut negative = 0;

    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();

        assert_eq!(fields.len(), 16);

        let id = fields[0];

        assert!(identifiers.insert(id), "duplicate vector: {id}");

        let seed = match fields[4] {
            "-" => None,
            value => Some(decode_hex(value)),
        };

        let namespace = decode_hex(fields[3]);
        let root_suite = suite(fields[5]);
        let declaration = decode_hex(fields[7]);

        let profile = String::from_utf8(decode_hex(fields[8])).unwrap();

        let identity_suite = suite(fields[11]);

        let result = material(
            &namespace,
            seed,
            root_suite,
            &declaration,
            &profile,
            fields[9],
            identity_suite,
        );

        match fields[1] {
            "success" => {
                positive += 1;

                let value = result.unwrap();

                let root = value.declaration().root_identity();

                assert_eq!(
                    root.as_bytes(),
                    decode_hex(fields[6]),
                    "{id}: historical root digest"
                );

                assert_eq!(root.hash_suite(), root_suite, "{id}: historical root suite");

                assert_eq!(
                    root.domain(),
                    DomainId::SingularityV1,
                    "{id}: historical domain"
                );

                assert_eq!(
                    encode_topology_address(value.topology()).unwrap(),
                    decode_hex(fields[10]),
                    "{id}: canonical topology"
                );

                let payload = encode_authority_identity_material(&value).unwrap();

                assert_eq!(payload, decode_hex(fields[12]), "{id}: canonical payload");

                let preimage = encode_preimage(DomainId::AuthorityDomainV1, &payload).unwrap();

                assert_eq!(preimage, decode_hex(fields[13]), "{id}: canonical preimage");

                let parsed = decode_preimage(&preimage).unwrap();

                assert_eq!(parsed.domain(), DomainId::AuthorityDomainV1);

                assert_eq!(parsed.canonical_payload(), payload.as_slice());

                let identity = derive_authority_identity(&value).unwrap();

                assert_eq!(identity.profile_id(), AUTHORITY_IDENTITY_PROFILE_ID);

                assert_eq!(identity.domain(), DomainId::AuthorityDomainV1);

                assert_eq!(identity.hash_suite(), identity_suite);

                assert_eq!(identity.as_bytes().len(), identity_suite.digest_len());

                assert_eq!(
                    identity.as_bytes(),
                    decode_hex(fields[14]),
                    "{id}: identity digest"
                );

                assert_eq!(
                    identity,
                    derive_authority_identity(&value).unwrap(),
                    "{id}: repeat derivation"
                );

                assert!(payloads.insert(payload), "{id}: duplicate positive payload");

                assert!(
                    identities.insert((identity.hash_suite(), identity.as_bytes().to_vec(),)),
                    "{id}: duplicate positive identity"
                );

                assert_eq!(fields[15], "-");
            }

            "failure" => {
                negative += 1;

                match (fields[15], result) {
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

                assert!(fields[12].is_empty());
                assert!(fields[13].is_empty());
                assert!(fields[14].is_empty());
            }

            kind => panic!("{id}: unsupported vector kind {kind}"),
        }
    }

    assert_eq!(positive, 30);
    assert_eq!(negative, 7);
    assert_eq!(identifiers.len(), 37);
}

#[test]
fn canonical_header_and_profile_are_explicit() {
    let value = baseline(b"primary", "TEST-HH-V1", "", HashSuiteId::Sha2_256);

    let bytes = encode_authority_identity_material(&value).unwrap();

    assert_eq!(&bytes[..4], &AUTHORITY_IDENTITY_MAGIC);
    assert_eq!(bytes[4], AUTHORITY_IDENTITY_WIRE_VERSION);

    let profile_length = u64::from_be_bytes(bytes[5..13].try_into().unwrap()) as usize;

    assert_eq!(profile_length, AUTHORITY_IDENTITY_PROFILE_ID.len());

    assert_eq!(
        &bytes[13..13 + profile_length],
        AUTHORITY_IDENTITY_PROFILE_ID.as_bytes()
    );
}

#[test]
fn identical_material_has_deterministic_value_semantics() {
    let left = baseline(b"primary", "TEST-HH-V1", "01", HashSuiteId::Sha2_256);

    let right = baseline(b"primary", "TEST-HH-V1", "01", HashSuiteId::Sha2_256);

    assert_eq!(left, right);

    assert_eq!(
        encode_authority_identity_material(&left).unwrap(),
        encode_authority_identity_material(&right).unwrap()
    );

    assert_eq!(
        derive_authority_identity(&left).unwrap(),
        derive_authority_identity(&right).unwrap()
    );
}

#[test]
fn variable_length_field_boundaries_are_unambiguous() {
    let left = baseline(b"a", "bc", "", HashSuiteId::Sha2_256);

    let right = baseline(b"ab", "c", "", HashSuiteId::Sha2_256);

    assert_ne!(
        encode_authority_identity_material(&left).unwrap(),
        encode_authority_identity_material(&right).unwrap()
    );

    assert_ne!(
        derive_authority_identity(&left).unwrap(),
        derive_authority_identity(&right).unwrap()
    );
}

#[test]
fn opaque_declaration_bytes_are_preserved_exactly() {
    let declaration = [0x00, 0xff, 0x80, 0x41];

    let value = baseline(&declaration, "TEST-HH-V1", "", HashSuiteId::Sha2_256);

    assert_eq!(value.declaration().declaration_material(), &declaration);

    let changed = baseline(
        &[0x00, 0xff, 0x80, 0x42],
        "TEST-HH-V1",
        "",
        HashSuiteId::Sha2_256,
    );

    assert_ne!(
        derive_authority_identity(&value).unwrap(),
        derive_authority_identity(&changed).unwrap()
    );
}

#[test]
fn identity_suite_does_not_replace_historical_root_suite() {
    let value = baseline(b"primary", "TEST-HH-V1", "", HashSuiteId::Sha2_512);

    let root_before = value.declaration().root_identity().clone();

    let identity = derive_authority_identity(&value).unwrap();

    assert_eq!(identity.hash_suite(), HashSuiteId::Sha2_512);
    assert_eq!(identity.as_bytes().len(), 64);

    assert_eq!(root_before.hash_suite(), HashSuiteId::Sha2_256);

    assert_eq!(value.declaration().root_identity(), &root_before);
}

#[test]
fn explicit_identity_suite_changes_canonical_material() {
    let left = baseline(b"primary", "TEST-HH-V1", "", HashSuiteId::Sha2_256);

    let right = baseline(b"primary", "TEST-HH-V1", "", HashSuiteId::Sha2_512);

    assert_ne!(
        encode_authority_identity_material(&left).unwrap(),
        encode_authority_identity_material(&right).unwrap()
    );

    assert_ne!(
        derive_authority_identity(&left).unwrap(),
        derive_authority_identity(&right).unwrap()
    );
}

#[test]
fn distinct_topology_descriptors_produce_distinct_identities() {
    let left = baseline(b"primary", "TEST-HH-V1", "01100", HashSuiteId::Sha2_256);

    let right = baseline(b"primary", "TEST-HH-V1", "01101", HashSuiteId::Sha2_256);

    assert_ne!(
        derive_authority_identity(&left).unwrap(),
        derive_authority_identity(&right).unwrap()
    );
}

#[test]
fn profile_identifiers_are_case_sensitive() {
    let left = baseline(b"primary", "TEST-HH-V1", "", HashSuiteId::Sha2_256);

    let right = baseline(b"primary", "test-hh-v1", "", HashSuiteId::Sha2_256);

    assert_ne!(
        derive_authority_identity(&left).unwrap(),
        derive_authority_identity(&right).unwrap()
    );
}

#[test]
fn deep_topology_material_remains_deterministic() {
    let path = "01".repeat(256);

    let value = baseline(b"primary", "TEST-HH-V1", &path, HashSuiteId::Sha2_256);

    let first = derive_authority_identity(&value).unwrap();
    let second = derive_authority_identity(&value).unwrap();

    assert_eq!(first, second);
}

#[test]
fn syntactically_valid_profile_is_retained_without_normalization() {
    let profile = "TEST_Unregistered.Profile-V1";

    let value = baseline(b"primary", profile, "", HashSuiteId::Sha2_256);

    assert_eq!(value.hashhelix_profile_id(), profile);

    assert!(derive_authority_identity(&value).is_ok());
}
