use fme_crypto::{DomainId, HashSuiteId, encode_preimage};
use fme_sra::{
    SRA_COMMITMENT_PROFILE_ID, SRA_IDENTITY_PROFILE_ID, SingularityRootArtifactV1, commit_sra,
    decode_sra, derive_sra_identity, encode_sra,
};
use serde_json::Value;
use std::collections::HashSet;

fn hex(value: &str) -> Vec<u8> {
    assert_eq!(value.len() % 2, 0);

    (0..value.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&value[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn phase_011_identity_vectors_match_rust() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../conformance/sra-identity-v1/sra-identity-v1.json"
    ))
    .unwrap();

    assert_eq!(fixture["fixture_format_version"], 1);
    assert_eq!(fixture["profile_id"], SRA_IDENTITY_PROFILE_ID);
    assert_eq!(fixture["provenance"]["independent_reproduction"], false);

    let vectors = fixture["identity_vectors"].as_array().unwrap();
    assert_eq!(vectors.len(), 10);

    let mut seen = HashSet::new();

    for v in vectors {
        let id = v["id"].as_str().unwrap();
        assert!(seen.insert(id), "Duplicate vector: {id}");

        let suite =
            HashSuiteId::from_bytes(v["hash_suite_identifier"].as_str().unwrap().as_bytes())
                .unwrap();

        let namespace = hex(v["namespace_hex"].as_str().unwrap());
        let seed = v["root_seed_hex"].as_str().map(hex);

        let sra = SingularityRootArtifactV1::new(namespace, suite, seed).unwrap();

        let canonical = encode_sra(&sra).unwrap();
        assert_eq!(
            canonical,
            hex(v["canonical_sra_hex"].as_str().unwrap()),
            "{id}"
        );

        assert_eq!(decode_sra(&canonical).unwrap(), sra);

        let preimage = encode_preimage(DomainId::SingularityV1, &canonical).unwrap();

        assert_eq!(preimage, hex(v["preimage_hex"].as_str().unwrap()), "{id}");

        let commitment = commit_sra(&sra).unwrap();
        let identity = derive_sra_identity(&sra).unwrap();
        let expected = &v["identity"];

        assert_eq!(
            commitment.as_bytes(),
            hex(v["commitment_digest_hex"].as_str().unwrap())
        );

        assert_eq!(expected["profile_id"], SRA_IDENTITY_PROFILE_ID);
        assert_eq!(expected["commitment_profile_id"], SRA_COMMITMENT_PROFILE_ID);
        assert_eq!(identity.profile_id(), SRA_IDENTITY_PROFILE_ID);
        assert_eq!(
            identity.commitment().profile_id(),
            SRA_COMMITMENT_PROFILE_ID
        );
        assert_eq!(
            identity.domain().as_str(),
            expected["domain_identifier"].as_str().unwrap()
        );
        assert_eq!(
            identity.hash_suite().as_str(),
            expected["hash_suite_identifier"].as_str().unwrap()
        );
        assert_eq!(
            identity.as_bytes(),
            hex(expected["digest_hex"].as_str().unwrap())
        );
        assert_eq!(identity.commitment(), &commitment);
        assert_eq!(identity, derive_sra_identity(&sra).unwrap());
    }

    assert_eq!(seen.len(), 10);
}
