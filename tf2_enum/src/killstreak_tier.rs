use repr_enum::repr_enum;
use crate::{
    Attribute,
    AttributeDef,
    DescriptionFormat,
    EffectType,
    ItemAttribute,
    TryFromIntAttributeValue,
};

repr_enum! {
    /// Killstreak tier.
    #[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[allow(missing_docs)]
    pub enum KillstreakTier: u32 {
        Killstreak = 1 => "Killstreak",
        Specialized = 2 => "Specialized Killstreak",
        Professional = 3 => "Professional Killstreak",
    }
}

impl Attribute for KillstreakTier {
    const DEFINDEX: u32 = 2025;
    const USES_FLOAT_VALUE: bool = true;
    /// Represents the "killstreak_tier" attribute.
    const ATTRIBUTE: AttributeDef = AttributeDef {
        defindex: 2025,
        name: "killstreak tier",
        attribute_class: Some("killstreak_tier"),
        description_string: Some("Killstreaks Active"),
        description_format: Some(DescriptionFormat::ValueIsAdditive),
        effect_type: EffectType::Positive,
        hidden: false,
        stored_as_integer: false,
    };
    
    /// Gets the attribute float value.
    fn attribute_float_value(&self) -> Option<f32> {
        Some((*self as u32) as f32)
    }
}

impl TryFromIntAttributeValue for KillstreakTier {
    fn try_from_integer(value: u32) -> Option<Self> {
        Self::try_from(value).ok()
    }
}

impl From<KillstreakTier> for ItemAttribute {
    fn from(val: KillstreakTier) -> Self {
        ItemAttribute {
            defindex: KillstreakTier::DEFINDEX,
            value: val.attribute_value(),
            float_value: val.attribute_float_value(),
        }
    }
}
