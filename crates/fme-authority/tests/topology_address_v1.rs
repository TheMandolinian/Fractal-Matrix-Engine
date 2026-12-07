use fme_authority::{
    TOPOLOGY_ADDRESS_PROFILE_ID, TopologyAddressDescriptorV1, TopologyAddressErrorV1,
    decode_topology_address, encode_topology_address,
};
use fme_fer::{
    BaselinePath,
    baseline_v1::{PROFILE_ID, evaluate},
    wire_v1::encode_exact_state,
};

fn descriptor(path: &str) -> TopologyAddressDescriptorV1 {
    TopologyAddressDescriptorV1::baseline(path.parse().unwrap()).unwrap()
}

fn encoded(path: &str) -> Vec<u8> {
    encode_topology_address(&descriptor(path)).unwrap()
}

fn payload_offset() -> usize {
    6 + PROFILE_ID.len()
}

fn decode_hex(value: &str) -> Vec<u8> {
    assert_eq!(value.len() % 2, 0);

    (0..value.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&value[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn profile_binding_is_explicit() {
    let value = descriptor("01");

    assert_eq!(value.profile_id(), TOPOLOGY_ADDRESS_PROFILE_ID);
    assert_eq!(value.fer_profile_id(), PROFILE_ID);
}

#[test]
fn mathematical_root_is_representable() {
    let value = descriptor("");

    let TopologyAddressDescriptorV1::BaselineBinary(address) = value else {
        panic!("unexpected descriptor profile");
    };

    assert!(address.path().is_empty());
    assert_eq!(address.state().depth(), 0);
}

#[test]
fn complete_path_is_preserved() {
    for path in ["0", "00", "000", "00101", "01100", "01101"] {
        let value = descriptor(path);

        let TopologyAddressDescriptorV1::BaselineBinary(address) = value else {
            panic!("unexpected descriptor profile");
        };

        let expected: BaselinePath = path.parse().unwrap();

        assert_eq!(address.path(), &expected);
        assert_eq!(address.state(), &evaluate(&expected).unwrap());
    }
}

#[test]
fn different_path_lengths_have_distinct_encodings() {
    let paths = ["", "0", "00", "000", "0000"];

    for (i, left) in paths.iter().enumerate() {
        for right in &paths[i + 1..] {
            assert_ne!(encoded(left), encoded(right));
        }
    }
}

#[test]
fn shared_prefixes_preserve_distinct_descriptors() {
    assert_ne!(descriptor("01100"), descriptor("01101"));
    assert_ne!(encoded("01100"), encoded("01101"));
}

#[test]
fn canonical_serialization_is_deterministic() {
    let value = descriptor("00110101");

    assert_eq!(
        encode_topology_address(&value).unwrap(),
        encode_topology_address(&value.clone()).unwrap()
    );
}

#[test]
fn round_trip_reproduces_exact_bytes() {
    for path in ["", "0", "1", "001", "01010101", "000000001"] {
        let bytes = encoded(path);
        let decoded = decode_topology_address(&bytes).unwrap();

        assert_eq!(decoded, descriptor(path));
        assert_eq!(encode_topology_address(&decoded).unwrap(), bytes);
    }
}

#[test]
fn deep_path_preserves_exact_state() {
    let path = "01".repeat(256);
    let bytes = encoded(&path);
    let decoded = decode_topology_address(&bytes).unwrap();

    assert_eq!(decoded, descriptor(&path));

    let TopologyAddressDescriptorV1::BaselineBinary(address) = decoded else {
        panic!("unexpected descriptor profile");
    };

    assert_eq!(address.state().depth(), 512);
}

#[test]
fn invalid_magic_is_rejected() {
    let mut bytes = encoded("01");
    bytes[0] ^= 1;

    assert!(matches!(
        decode_topology_address(&bytes),
        Err(TopologyAddressErrorV1::InvalidMagic)
    ));
}

#[test]
fn unsupported_version_is_rejected() {
    let mut bytes = encoded("01");
    bytes[4] = 255;

    assert!(matches!(
        decode_topology_address(&bytes),
        Err(TopologyAddressErrorV1::UnsupportedVersion)
    ));
}

#[test]
fn unsupported_profile_is_rejected() {
    let mut bytes = encoded("01");
    bytes[6] ^= 1;

    assert!(matches!(
        decode_topology_address(&bytes),
        Err(TopologyAddressErrorV1::UnsupportedFerProfile)
    ));
}

#[test]
fn every_truncated_prefix_is_rejected() {
    let bytes = encoded("00101");

    for end in 0..bytes.len() {
        assert!(
            decode_topology_address(&bytes[..end]).is_err(),
            "accepted truncated prefix of length {end}"
        );
    }
}

#[test]
fn oversized_component_length_is_rejected() {
    let mut bytes = encoded("01");
    let offset = payload_offset();

    bytes[offset..offset + 8].copy_from_slice(&u64::MAX.to_be_bytes());

    assert!(matches!(
        decode_topology_address(&bytes),
        Err(TopologyAddressErrorV1::TruncatedInput) | Err(TopologyAddressErrorV1::LengthOverflow)
    ));
}

#[test]
fn malformed_nested_path_is_rejected() {
    let mut bytes = encoded("01");
    bytes[payload_offset() + 8] ^= 1;

    assert!(matches!(
        decode_topology_address(&bytes),
        Err(TopologyAddressErrorV1::CanonicalWire(_))
    ));
}

#[test]
fn malformed_nested_state_is_rejected() {
    let mut bytes = encoded("01");
    let offset = payload_offset();

    let length = u64::from_be_bytes(bytes[offset..offset + 8].try_into().unwrap()) as usize;

    bytes[offset + 8 + length + 8] ^= 1;

    assert!(matches!(
        decode_topology_address(&bytes),
        Err(TopologyAddressErrorV1::CanonicalWire(_))
    ));
}

#[test]
fn inconsistent_path_and_state_are_rejected() {
    let mut bytes = encoded("01");
    let offset = payload_offset();

    let path_length = u64::from_be_bytes(bytes[offset..offset + 8].try_into().unwrap()) as usize;

    bytes.truncate(offset + 8 + path_length);

    let wrong_path: BaselinePath = "10".parse().unwrap();
    let wrong_state = evaluate(&wrong_path).unwrap();
    let state_bytes = encode_exact_state(&wrong_state).unwrap();

    bytes.extend_from_slice(&(state_bytes.len() as u64).to_be_bytes());

    bytes.extend_from_slice(&state_bytes);

    assert!(matches!(
        decode_topology_address(&bytes),
        Err(TopologyAddressErrorV1::CoordinateMismatch)
    ));
}

#[test]
fn trailing_bytes_are_rejected() {
    let mut bytes = encoded("01");
    bytes.push(0);

    assert!(matches!(
        decode_topology_address(&bytes),
        Err(TopologyAddressErrorV1::TrailingBytes)
    ));
}

#[test]
fn reference_vectors_match_canonical_bytes() {
    let fixture = include_str!("../../../conformance/topology-address-v1/topology-address-v1.tsv");

    let mut count = 0;

    for line in fixture.lines().skip(1) {
        let (path, expected_hex) = line.split_once('\t').unwrap();
        let expected = decode_hex(expected_hex);
        let actual = encoded(path);

        assert_eq!(actual, expected, "path: {path}");
        assert_eq!(
            decode_topology_address(&expected).unwrap(),
            descriptor(path)
        );

        count += 1;
    }

    assert!(count > 0);
}
