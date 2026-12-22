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
    /// Sheen.
    #[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[allow(missing_docs)]
    pub enum Sheen: u32 {
        TeamShine = 1 => "Team Shine",
        DeadlyDaffodil = 2 => "Deadly Daffodil",
        Manndarin = 3 => "Manndarin",
        MeanGreen = 4 => "Mean Green",
        AgonizingEmerald = 5 => "Agonizing Emerald",
        VillainousViolet = 6 => "Villainous Violet",
        HotRod = 7 => "Hot Rod",
    }
}

impl Attribute for Sheen {
    const DEFINDEX: u32 = 2014;
    const USES_FLOAT_VALUE: bool = true;
    /// Represents the "killstreak_idleeffect" attribute.
    const ATTRIBUTE: AttributeDef = AttributeDef {
        defindex: 2014,
        name: "killstreak idleeffect",
        attribute_class: Some("killstreak_idleeffect"),
        description_string: Some("Sheen: %s1"),
        description_format: Some(DescriptionFormat::ValueIsKillstreakIdleEffectIndex),
        effect_type: EffectType::Positive,
        hidden: false,
        stored_as_integer: false,
    };
    
    /// Gets the attribute float value.
    fn attribute_float_value(&self) -> Option<f32> {
        Some((*self as u32) as f32)
    }
}

impl TryFromIntAttributeValue for Sheen {
    fn try_from_integer(value: u32) -> Option<Self> {
        Self::try_from(value).ok()
    }
}

impl From<Sheen> for ItemAttribute {
    fn from(val: Sheen) -> Self {
        ItemAttribute {
            defindex: Sheen::DEFINDEX,
            value: val.attribute_value(),
            float_value: val.attribute_float_value(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_display_and_parse() {
        assert_eq!(Sheen::from_str("Hot Rod").unwrap(), Sheen::HotRod);
        assert_eq!(Sheen::HotRod.to_string(), "Hot Rod");
    }
    
    #[test]
    fn accepts_attibute_argument() {
        fn attribute_float_value<A: Attribute>(attribute: A) -> Option<f32> {
            attribute.attribute_float_value()
        }
        
        assert_eq!(attribute_float_value(Sheen::DeadlyDaffodil), Some(2.0));
    }
}
