//! Serialization utilities.

use crate::AttributeValue;

/// Container type for item attributes.
#[derive(Debug, Clone)]
pub struct ItemAttribute {
    /// The defindex of this attribute.
    pub defindex: u32,
    /// The attribute value.
    pub value: AttributeValue,
    /// The attribute float value. This is usually only `None` when value is a string.
    pub float_value: Option<f32>,
}
