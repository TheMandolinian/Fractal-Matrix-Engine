use std::error::Error;
use std::fmt;

use fme_crypto::{
    DigestError, DigestValue, DomainId, HashSuiteId, PreimageError, digest_preimage,
    encode_preimage,
};

use crate::{
    PrimaryTrunkDeclarationV1, TopologyAddressDescriptorV1, TopologyAddressErrorV1,
    encode_topology_address,
};

pub const AUTHORITY_IDENTITY_PROFILE_ID: &str = "FME-AUTHORITY-STABLE-IDENTITY-V1";

pub const AUTHORITY_IDENTITY_MAGIC: [u8; 4] = *b"FMEI";
pub const AUTHORITY_IDENTITY_WIRE_VERSION: u8 = 1;

const PRIMARY_TRUNK_CONTEXT: u8 = 1;

#[derive(Debug)]
pub enum AuthorityIdentityErrorV1 {
    EmptyHashHelixProfile,
    InvalidHashHelixProfile,
    LengthOverflow,
    TopologyAddress(TopologyAddressErrorV1),
    Preimage(PreimageError),
    Digest(DigestError),
}

impl fmt::Display for AuthorityIdentityErrorV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyHashHelixProfile => f.write_str("empty HashHelix profile identifier"),
            Self::InvalidHashHelixProfile => f.write_str("invalid HashHelix profile identifier"),
            Self::LengthOverflow => f.write_str("identity material length overflow"),
            Self::TopologyAddress(error) => {
                write!(f, "topology address encoding failed: {error:?}")
            }
            Self::Preimage(error) => {
                write!(f, "identity preimage construction failed: {error}")
            }
            Self::Digest(error) => {
                write!(f, "identity digest execution failed: {error}")
            }
        }
    }
}

impl Error for AuthorityIdentityErrorV1 {}

/// Validated prospective Primary Trunk identity material.
///
/// Construction does not establish authorization, accepted structural
/// authority, or operational materialization.
///
/// HashHelix profile validation is syntactic only.
///
/// ```compile_fail,E0616
/// use fme_authority::PrimaryTrunkIdentityMaterialV1;
///
/// fn mutate(material: &mut PrimaryTrunkIdentityMaterialV1) {
///     material.hashhelix_profile_id.clear();
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrimaryTrunkIdentityMaterialV1 {
    declaration: PrimaryTrunkDeclarationV1,
    hashhelix_profile_id: String,
    topology: TopologyAddressDescriptorV1,
    identity_suite: HashSuiteId,
}

impl PrimaryTrunkIdentityMaterialV1 {
    pub fn new(
        declaration: PrimaryTrunkDeclarationV1,
        hashhelix_profile_id: String,
        topology: TopologyAddressDescriptorV1,
        identity_suite: HashSuiteId,
    ) -> Result<Self, AuthorityIdentityErrorV1> {
        if hashhelix_profile_id.is_empty() {
            return Err(AuthorityIdentityErrorV1::EmptyHashHelixProfile);
        }

        if !hashhelix_profile_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
        {
            return Err(AuthorityIdentityErrorV1::InvalidHashHelixProfile);
        }

        Ok(Self {
            declaration,
            hashhelix_profile_id,
            topology,
            identity_suite,
        })
    }

    pub const fn profile_id(&self) -> &'static str {
        AUTHORITY_IDENTITY_PROFILE_ID
    }

    pub const fn declaration(&self) -> &PrimaryTrunkDeclarationV1 {
        &self.declaration
    }

    pub fn hashhelix_profile_id(&self) -> &str {
        &self.hashhelix_profile_id
    }

    pub const fn topology(&self) -> &TopologyAddressDescriptorV1 {
        &self.topology
    }

    pub const fn identity_suite(&self) -> HashSuiteId {
        self.identity_suite
    }
}

/// Deterministically derived prospective Authority Domain identity.
///
/// A derived identity is not evidence of accepted materialization.
///
/// ```compile_fail,E0616
/// use fme_authority::ProspectiveAuthorityIdentityV1;
///
/// fn access(identity: ProspectiveAuthorityIdentityV1) {
///     let _digest = identity.digest;
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProspectiveAuthorityIdentityV1 {
    digest: DigestValue,
}

impl ProspectiveAuthorityIdentityV1 {
    pub const fn profile_id(&self) -> &'static str {
        AUTHORITY_IDENTITY_PROFILE_ID
    }

    pub const fn domain(&self) -> DomainId {
        DomainId::AuthorityDomainV1
    }

    pub const fn hash_suite(&self) -> HashSuiteId {
        self.digest.hash_suite()
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.digest.as_bytes()
    }
}

fn append_component(
    output: &mut Vec<u8>,
    component: &[u8],
) -> Result<(), AuthorityIdentityErrorV1> {
    let length =
        u64::try_from(component.len()).map_err(|_| AuthorityIdentityErrorV1::LengthOverflow)?;

    output.extend_from_slice(&length.to_be_bytes());
    output.extend_from_slice(component);

    Ok(())
}

/// Encode the normative Phase 015 identity derivation payload.
///
/// Opaque declaration bytes retain their exact byte-valued semantics.
pub fn encode_authority_identity_material(
    material: &PrimaryTrunkIdentityMaterialV1,
) -> Result<Vec<u8>, AuthorityIdentityErrorV1> {
    let declaration = material.declaration();
    let root = declaration.root_identity();

    let topology = encode_topology_address(material.topology())
        .map_err(AuthorityIdentityErrorV1::TopologyAddress)?;

    let mut output = Vec::new();

    output.extend_from_slice(&AUTHORITY_IDENTITY_MAGIC);
    output.push(AUTHORITY_IDENTITY_WIRE_VERSION);

    append_component(&mut output, AUTHORITY_IDENTITY_PROFILE_ID.as_bytes())?;

    append_component(&mut output, root.profile_id().as_bytes())?;
    append_component(&mut output, root.commitment().profile_id().as_bytes())?;
    append_component(&mut output, root.domain().as_bytes())?;
    append_component(&mut output, root.hash_suite().as_bytes())?;
    append_component(&mut output, root.as_bytes())?;

    output.push(PRIMARY_TRUNK_CONTEXT);

    append_component(&mut output, declaration.profile_id().as_bytes())?;
    append_component(&mut output, declaration.declaration_material())?;
    append_component(&mut output, material.hashhelix_profile_id().as_bytes())?;
    append_component(&mut output, &topology)?;
    append_component(&mut output, material.identity_suite().as_bytes())?;

    Ok(output)
}

/// Derive a prospective identity using sealed cryptographic primitives.
///
/// No structural acceptance or authorization is performed.
pub fn derive_authority_identity(
    material: &PrimaryTrunkIdentityMaterialV1,
) -> Result<ProspectiveAuthorityIdentityV1, AuthorityIdentityErrorV1> {
    let payload = encode_authority_identity_material(material)?;

    let preimage = encode_preimage(DomainId::AuthorityDomainV1, &payload)
        .map_err(AuthorityIdentityErrorV1::Preimage)?;

    let digest = digest_preimage(material.identity_suite(), &preimage)
        .map_err(AuthorityIdentityErrorV1::Digest)?;

    Ok(ProspectiveAuthorityIdentityV1 { digest })
}
