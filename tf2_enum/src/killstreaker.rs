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
    /// Killstreaker.
    #[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[allow(missing_docs)]
    pub enum Killstreaker: u32 {
        FireHorns = 2002 => "Fire Horns",
        CerebralDischarge = 2003 => "Cerebral Discharge",
        Tornado = 2004 => "Tornado",
        Flames = 2005 => "Flames",
        Singularity = 2006 => "Singularity",
        Incinerator = 2007 => "Incinerator",
        HypnoBeam = 2008 => "Hypno-Beam",
    }
}

impl Attribute for Killstreaker {
    const DEFINDEX: u32 = 2013;
    const USES_FLOAT_VALUE: bool = true;
    /// Represents the "killstreak_effect" attribute.
    const ATTRIBUTE: AttributeDef = AttributeDef {
        defindex: 2013,
        name: "killstreak effect",
        attribute_class: Some("killstreak_effect"),
        description_string: Some("Killstreaker: %s1"),
        description_format: Some(DescriptionFormat::ValueIsKillstreakEffectIndex),
        effect_type: EffectType::Positive,
        hidden: false,
        stored_as_integer: false,
    };
    
    /// Gets the attribute float value.
    fn attribute_float_value(&self) -> Option<f32> {
        Some((*self as u32) as f32)
    }
}

impl TryFromIntAttributeValue for Killstreaker {
    fn try_from_integer(value: u32) -> Option<Self> {
        Self::try_from(value).ok()
    }
}

impl From<Killstreaker> for ItemAttribute {
    fn from(val: Killstreaker) -> Self {
        ItemAttribute {
            defindex: Killstreaker::DEFINDEX,
            value: val.attribute_value(),
            float_value: val.attribute_float_value(),
        }
    }
}
