use std::error::Error;
use std::fmt;

use crate::{
    AuthorityIdentityErrorV1, PrimaryTrunkIdentityMaterialV1, encode_authority_identity_material,
};

pub const STRUCTURAL_OPERATION_PROFILE_ID: &str = "FME-STRUCTURAL-OPERATION-V1";

pub const STRUCTURAL_OPERATION_MAGIC: [u8; 4] = *b"FMEO";
pub const STRUCTURAL_OPERATION_WIRE_VERSION: u8 = 1;

const PRIMARY_TRUNK_MATERIALIZATION: u8 = 1;

#[derive(Debug)]
pub enum StructuralOperationErrorV1 {
    LengthOverflow,
    IdentityMaterial(AuthorityIdentityErrorV1),
}

impl fmt::Display for StructuralOperationErrorV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthOverflow => f.write_str("structural operation component length overflow"),
            Self::IdentityMaterial(error) => {
                write!(f, "identity material encoding failed: {error}")
            }
        }
    }
}

impl Error for StructuralOperationErrorV1 {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::IdentityMaterial(error) => Some(error),
            Self::LengthOverflow => None,
        }
    }
}

/// Prospective Primary Trunk materialization operation.
///
/// Construction does not establish authorization, structural
/// acceptance, operational materialization, or accepted history.
///
/// ```compile_fail,E0451
/// use fme_authority::{
///     PrimaryTrunkIdentityMaterialV1, StructuralOperationV1,
/// };
/// fn bypass(material: PrimaryTrunkIdentityMaterialV1) {
///     let _ = StructuralOperationV1 {
///         material,
///     };
/// }
/// ```
///
/// ```compile_fail,E0616
/// use fme_authority::{
///     PrimaryTrunkIdentityMaterialV1, StructuralOperationV1,
/// };
/// fn replace(
///     operation: &mut StructuralOperationV1,
///     material: PrimaryTrunkIdentityMaterialV1,
/// ) {
///     operation.material = material;
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StructuralOperationV1 {
    material: PrimaryTrunkIdentityMaterialV1,
}

impl StructuralOperationV1 {
    pub fn primary_trunk_materialization(material: PrimaryTrunkIdentityMaterialV1) -> Self {
        Self { material }
    }

    pub const fn profile_id(&self) -> &'static str {
        STRUCTURAL_OPERATION_PROFILE_ID
    }

    pub const fn material(&self) -> &PrimaryTrunkIdentityMaterialV1 {
        &self.material
    }
}

fn append_component(
    output: &mut Vec<u8>,
    component: &[u8],
) -> Result<(), StructuralOperationErrorV1> {
    let length =
        u64::try_from(component.len()).map_err(|_| StructuralOperationErrorV1::LengthOverflow)?;

    output.extend_from_slice(&length.to_be_bytes());
    output.extend_from_slice(component);

    Ok(())
}

/// Encode the canonical prospective structural operation.
///
/// The complete sealed FMEI payload is retained without
/// reinterpretation, normalization, or additional hashing.
pub fn encode_structural_operation(
    operation: &StructuralOperationV1,
) -> Result<Vec<u8>, StructuralOperationErrorV1> {
    let material = encode_authority_identity_material(operation.material())
        .map_err(StructuralOperationErrorV1::IdentityMaterial)?;

    let mut output = Vec::new();

    output.extend_from_slice(&STRUCTURAL_OPERATION_MAGIC);
    output.push(STRUCTURAL_OPERATION_WIRE_VERSION);

    append_component(&mut output, STRUCTURAL_OPERATION_PROFILE_ID.as_bytes())?;

    output.push(PRIMARY_TRUNK_MATERIALIZATION);

    append_component(&mut output, &material)?;

    Ok(output)
}
