use fme_fer::{
    BaselinePath, CanonicalWireError, ExactState, FerError,
    baseline_v1::{PROFILE_ID, evaluate},
    wire_v1::{decode_exact_state, decode_path, encode_exact_state, encode_path},
};

pub const TOPOLOGY_ADDRESS_PROFILE_ID: &str = "FME-TOPOLOGY-ADDRESS-DESCRIPTOR-V1";

pub const TOPOLOGY_ADDRESS_MAGIC: [u8; 4] = *b"FMET";
pub const TOPOLOGY_ADDRESS_WIRE_VERSION: u8 = 1;

#[derive(Debug)]
pub enum TopologyAddressErrorV1 {
    InvalidMagic,
    UnsupportedVersion,
    UnsupportedFerProfile,
    TruncatedInput,
    LengthOverflow,
    TrailingBytes,
    CoordinateMismatch,
    FerEvaluation(FerError),
    CanonicalWire(CanonicalWireError),
}

/// Validated topology state under the baseline FER profile.
///
/// Exact state is derived from the complete mathematical path.
///
/// ```compile_fail,E0451
/// use fme_authority::BaselineTopologyAddressV1;
/// use fme_fer::{BaselinePath, ExactState};
/// let _ = BaselineTopologyAddressV1 {
///     path: BaselinePath::root(),
///     state: ExactState::root(),
/// };
/// ```
///
/// ```compile_fail,E0616
/// use fme_authority::BaselineTopologyAddressV1;
/// use fme_fer::BaselinePath;
/// fn mutate(address: &mut BaselineTopologyAddressV1) {
///     address.path = BaselinePath::root();
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BaselineTopologyAddressV1 {
    path: BaselinePath,
    state: ExactState,
}

impl BaselineTopologyAddressV1 {
    pub fn new(path: BaselinePath) -> Result<Self, TopologyAddressErrorV1> {
        let state = evaluate(&path).map_err(TopologyAddressErrorV1::FerEvaluation)?;

        Ok(Self { path, state })
    }

    pub const fn path(&self) -> &BaselinePath {
        &self.path
    }

    pub const fn state(&self) -> &ExactState {
        &self.state
    }

    pub const fn fer_profile_id(&self) -> &'static str {
        PROFILE_ID
    }
}

/// Profile-aware topology descriptor.
///
/// The baseline profile is the only supported V1 representation.
/// Future profiles may introduce different topology models.
///
/// Descriptor construction does not establish accepted structural
/// authority, authorization, or operational materialization.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TopologyAddressDescriptorV1 {
    BaselineBinary(BaselineTopologyAddressV1),
}

impl TopologyAddressDescriptorV1 {
    pub fn baseline(path: BaselinePath) -> Result<Self, TopologyAddressErrorV1> {
        BaselineTopologyAddressV1::new(path).map(Self::BaselineBinary)
    }

    pub const fn profile_id(&self) -> &'static str {
        TOPOLOGY_ADDRESS_PROFILE_ID
    }

    pub const fn fer_profile_id(&self) -> &'static str {
        match self {
            Self::BaselineBinary(address) => address.fer_profile_id(),
        }
    }
}

fn append_component(output: &mut Vec<u8>, component: &[u8]) -> Result<(), TopologyAddressErrorV1> {
    let length =
        u64::try_from(component.len()).map_err(|_| TopologyAddressErrorV1::LengthOverflow)?;

    output.extend_from_slice(&length.to_be_bytes());
    output.extend_from_slice(component);

    Ok(())
}

fn take<'a>(input: &mut &'a [u8], length: usize) -> Result<&'a [u8], TopologyAddressErrorV1> {
    if input.len() < length {
        return Err(TopologyAddressErrorV1::TruncatedInput);
    }

    let (value, remaining) = input.split_at(length);
    *input = remaining;

    Ok(value)
}

fn read_component<'a>(input: &mut &'a [u8]) -> Result<&'a [u8], TopologyAddressErrorV1> {
    let mut length_bytes = [0u8; 8];
    length_bytes.copy_from_slice(take(input, 8)?);

    let length = usize::try_from(u64::from_be_bytes(length_bytes))
        .map_err(|_| TopologyAddressErrorV1::LengthOverflow)?;

    take(input, length)
}

/// Serialize a validated topology descriptor into canonical bytes.
pub fn encode_topology_address(
    descriptor: &TopologyAddressDescriptorV1,
) -> Result<Vec<u8>, TopologyAddressErrorV1> {
    let mut output = Vec::new();

    output.extend_from_slice(&TOPOLOGY_ADDRESS_MAGIC);
    output.push(TOPOLOGY_ADDRESS_WIRE_VERSION);

    let profile = descriptor.fer_profile_id().as_bytes();
    let profile_length =
        u8::try_from(profile.len()).map_err(|_| TopologyAddressErrorV1::LengthOverflow)?;

    output.push(profile_length);
    output.extend_from_slice(profile);

    match descriptor {
        TopologyAddressDescriptorV1::BaselineBinary(address) => {
            let path =
                encode_path(address.path()).map_err(TopologyAddressErrorV1::CanonicalWire)?;
            let state = encode_exact_state(address.state())
                .map_err(TopologyAddressErrorV1::CanonicalWire)?;

            append_component(&mut output, &path)?;
            append_component(&mut output, &state)?;
        }
    }

    Ok(output)
}

/// Decode canonical topology material and verify path/state consistency.
///
/// Successful decoding establishes mathematical consistency only.
pub fn decode_topology_address(
    bytes: &[u8],
) -> Result<TopologyAddressDescriptorV1, TopologyAddressErrorV1> {
    let mut input = bytes;

    if take(&mut input, 4)? != TOPOLOGY_ADDRESS_MAGIC.as_slice() {
        return Err(TopologyAddressErrorV1::InvalidMagic);
    }

    let version = take(&mut input, 1)?[0];

    if version != TOPOLOGY_ADDRESS_WIRE_VERSION {
        return Err(TopologyAddressErrorV1::UnsupportedVersion);
    }

    let profile_length = usize::from(take(&mut input, 1)?[0]);
    let profile = take(&mut input, profile_length)?;

    if profile != PROFILE_ID.as_bytes() {
        return Err(TopologyAddressErrorV1::UnsupportedFerProfile);
    }

    let path_bytes = read_component(&mut input)?;
    let state_bytes = read_component(&mut input)?;

    if !input.is_empty() {
        return Err(TopologyAddressErrorV1::TrailingBytes);
    }

    let path = decode_path(path_bytes).map_err(TopologyAddressErrorV1::CanonicalWire)?;

    let encoded_state =
        decode_exact_state(state_bytes).map_err(TopologyAddressErrorV1::CanonicalWire)?;

    let address = BaselineTopologyAddressV1::new(path)?;

    if address.state() != &encoded_state {
        return Err(TopologyAddressErrorV1::CoordinateMismatch);
    }

    Ok(TopologyAddressDescriptorV1::BaselineBinary(address))
}
