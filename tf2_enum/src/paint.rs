use repr_enum::repr_enum;
use crate::{
    Attribute,
    AttributeDef,
    Colored,
    DescriptionFormat,
    EffectType,
    HasItemDefindex,
    ItemAttribute,
    TryFromIntAttributeValue,
};
use crate::econ_attributes::SetItemTintRgb2;

repr_enum! {
    /// Paint. `repr` values are mapped to the corresponding hexadecimal color (represented as a u32).
    /// For team paints, this is the color for RED team.
    #[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[allow(missing_docs)]
    pub enum Paint: u32 {
        AColorSimilarToSlate = 0x2F4F4F => "A Color Similar to Slate",
        ADeepCommitmentToPurple = 0x7D4071 => "A Deep Commitment to Purple",
        ADistinctiveLackOfHue = 0x141414 => "A Distinctive Lack of Hue",
        AMannsMint = 0xBCDDB3 => "A Mann's Mint",
        AfterEight = 0x2D2D24 => "After Eight",
        AgedMoustacheGrey = 0x7E7E7E => "Aged Moustache Grey",
        AnExtraordinaryAbundanceOfTinge = 0xE6E6E6 => "An Extraordinary Abundance of Tinge",
        AustraliumGold = 0xE7B53B => "Australium Gold",
        ColorNo216190216 = 0xD8BED8 => "Color No. 216-190-216",
        DarkSalmonInjustice = 0xE9967A => "Dark Salmon Injustice",
        DrablyOlive = 0x808000 => "Drably Olive",
        IndubitablyGreen = 0x729E42 => "Indubitably Green",
        MannCoOrange = 0xCF7336 => "Mann Co. Orange",
        Muskelmannbraun = 0xA57545 => "Muskelmannbraun",
        NobleHattersViolet = 0x51384A => "Noble Hatter's Violet",
        PeculiarlyDrabTincture = 0xC5AF91 => "Peculiarly Drab Tincture",
        PinkAsHell = 0xFF69B4 => "Pink as Hell",
        RadiganConagherBrown = 0x694D3A => "Radigan Conagher Brown",
        TheBitterTasteOfDefeatAndLime = 0x32CD32 => "The Bitter Taste of Defeat and Lime",
        TheColorOfAGentlemannsBusinessPants = 0xF0E68C => "The Color of a Gentlemann's Business Pants",
        YeOldeRusticColour = 0x7C6C57 => "Ye Olde Rustic Colour",
        ZepheniahsGreed = 0x424F3B => "Zepheniah's Greed",
        AnAirOfDebonair = 0x654740 => "An Air of Debonair",
        BalaclavasAreForever = 0x3B1F23 => "Balaclavas Are Forever",
        CreamSpirit = 0xC36C2D => "Cream Spirit",
        OperatorsOveralls = 0x483838 => "Operator's Overalls",
        TeamSpirit = 0xB8383B => "Team Spirit",
        TheValueOfTeamwork = 0x803020 => "The Value of Teamwork",
        WaterloggedLabCoat = 0xA89A8C => "Waterlogged Lab Coat",
    }
}

impl Paint {
    /// Gets the colors for both teams. The RED team appears first. For non-team-color paints, the
    /// color will be the same.
    pub fn colors(&self) -> (u32, u32) {
        match self {
            Self::AColorSimilarToSlate => (0x2F4F4F, 0x2F4F4F),
            Self::ADeepCommitmentToPurple => (0x7D4071, 0x7D4071),
            Self::ADistinctiveLackOfHue => (0x141414, 0x141414),
            Self::AMannsMint => (0xBCDDB3, 0xBCDDB3),
            Self::AfterEight => (0x2D2D24, 0x2D2D24),
            Self::AgedMoustacheGrey => (0x7E7E7E, 0x7E7E7E),
            Self::AnExtraordinaryAbundanceOfTinge => (0xE6E6E6, 0xE6E6E6),
            Self::AustraliumGold => (0xE7B53B, 0xE7B53B),
            Self::ColorNo216190216 => (0xD8BED8, 0xD8BED8),
            Self::DarkSalmonInjustice => (0xE9967A, 0xE9967A),
            Self::DrablyOlive => (0x808000, 0x808000),
            Self::IndubitablyGreen => (0x729E42, 0x729E42),
            Self::MannCoOrange => (0xCF7336, 0xCF7336),
            Self::Muskelmannbraun => (0xA57545, 0xA57545),
            Self::NobleHattersViolet => (0x51384A, 0x51384A),
            Self::PeculiarlyDrabTincture => (0xC5AF91, 0xC5AF91),
            Self::PinkAsHell => (0xFF69B4, 0xFF69B4),
            Self::RadiganConagherBrown => (0x694D3A, 0x694D3A),
            Self::TheBitterTasteOfDefeatAndLime => (0x32CD32, 0x32CD32),
            Self::TheColorOfAGentlemannsBusinessPants => (0xF0E68C, 0xF0E68C),
            Self::YeOldeRusticColour => (0x7C6C57, 0x7C6C57),
            Self::ZepheniahsGreed => (0x424F3B, 0x424F3B),
            Self::AnAirOfDebonair => (0x654740, 0x28394D),
            Self::BalaclavasAreForever => (0x3B1F23, 0x18233D),
            Self::CreamSpirit => (0xC36C2D, 0xB88035),
            Self::OperatorsOveralls => (0x483838, 0x384248),
            Self::TeamSpirit => (0xB8383B, 0x5885A2),
            Self::TheValueOfTeamwork => (0x803020, 0x256D8D),
            Self::WaterloggedLabCoat => (0xA89A8C, 0x839FA3),
        }
    }
    
    /// Attempts to convert from the `set_item_tint_rgb_1` attribute value. This is color for team
    /// RED. Returns the same value as `TryFrom<u32> for Paint`.
    pub fn from_set_item_tint_rgb_1(color: u32) -> Option<Self> {
        Self::try_from(color).ok()
    }
    
    /// Attempts to convert from the `set_item_tint_rgb_2` attribute value. This is color for team
    /// BLU.
    pub fn from_set_item_tint_rgb_2(color: u32) -> Option<Self> {
        match color {
            0x2F4F4F => Some(Self::AColorSimilarToSlate),
            0x7D4071 => Some(Self::ADeepCommitmentToPurple),
            0x141414 => Some(Self::ADistinctiveLackOfHue),
            0xBCDDB3 => Some(Self::AMannsMint),
            0x2D2D24 => Some(Self::AfterEight),
            0x7E7E7E => Some(Self::AgedMoustacheGrey),
            0xE6E6E6 => Some(Self::AnExtraordinaryAbundanceOfTinge),
            0xE7B53B => Some(Self::AustraliumGold),
            0xD8BED8 => Some(Self::ColorNo216190216),
            0xE9967A => Some(Self::DarkSalmonInjustice),
            0x808000 => Some(Self::DrablyOlive),
            0x729E42 => Some(Self::IndubitablyGreen),
            0xCF7336 => Some(Self::MannCoOrange),
            0xA57545 => Some(Self::Muskelmannbraun),
            0x51384A => Some(Self::NobleHattersViolet),
            0xC5AF91 => Some(Self::PeculiarlyDrabTincture),
            0xFF69B4 => Some(Self::PinkAsHell),
            0x694D3A => Some(Self::RadiganConagherBrown),
            0x32CD32 => Some(Self::TheBitterTasteOfDefeatAndLime),
            0xF0E68C => Some(Self::TheColorOfAGentlemannsBusinessPants),
            0x7C6C57 => Some(Self::YeOldeRusticColour),
            0x424F3B => Some(Self::ZepheniahsGreed),
            0x28394D => Some(Self::AnAirOfDebonair),
            0x18233D => Some(Self::BalaclavasAreForever),
            0xB88035 => Some(Self::CreamSpirit),
            0x384248 => Some(Self::OperatorsOveralls),
            0x5885A2 => Some(Self::TeamSpirit),
            0x256D8D => Some(Self::TheValueOfTeamwork),
            0x839FA3 => Some(Self::WaterloggedLabCoat),
            _ => None,
        }
    }
    
    /// Determines if this paint is a team-colored paint.
    pub fn is_team_paint(&self) -> bool {
        matches!(
            self,
            Self::AnAirOfDebonair |
            Self::BalaclavasAreForever |
            Self::CreamSpirit |
            Self::OperatorsOveralls |
            Self::TeamSpirit |
            Self::TheValueOfTeamwork |
            Self::WaterloggedLabCoat
        )
    }
}

impl Attribute for Paint {
    const DEFINDEX: u32 = 142;
    const USES_FLOAT_VALUE: bool = true;
    /// Represents the "set_item_tint_rgb" attribute.
    const ATTRIBUTE: AttributeDef = AttributeDef {
        defindex: 142,
        name: "set item tint RGB",
        attribute_class: Some("set_item_tint_rgb"),
        description_string: Some("Item tint color code: %s1"),
        description_format: Some(DescriptionFormat::ValueIsAdditive),
        effect_type: EffectType::Neutral,
        hidden: true,
        stored_as_integer: false,
    };
    
    /// Gets the attribute float value.
    fn attribute_float_value(&self) -> Option<f32> {
        Some((*self as u32) as f32)
    }
}

impl TryFromIntAttributeValue for Paint {
    fn try_from_integer(value: u32) -> Option<Self> {
        Self::try_from(value).ok()
    }
}

impl From<Paint> for ItemAttribute {
    fn from(val: Paint) -> Self {
        ItemAttribute {
            defindex: Paint::DEFINDEX,
            value: val.attribute_value(),
            float_value: val.attribute_float_value(),
        }
    }
}

impl TryFrom<SetItemTintRgb2> for Paint {
    type Error = ();

    fn try_from(attr: SetItemTintRgb2) -> Result<Self, Self::Error> {
        Self::from_set_item_tint_rgb_2(attr.0).ok_or(())
    }
}

impl Colored for Paint {
    /// Gets the color of the [`Paint`].
    fn color(&self) -> u32 {
        u32::from(*self)
    }
    
    /// Converts a hexadecimal color into a [`Paint`].
    /// 
    /// # Examples
    /// ```
    /// use tf2_enum::{Paint, Colored};
    /// 
    /// assert_eq!(Paint::from_color(0x7D4071).unwrap(), Paint::ADeepCommitmentToPurple);
    /// ```
    fn from_color(color: u32) -> Option<Self> {
        Self::try_from(color).ok()
    }
}

impl HasItemDefindex for Paint {
    /// Gets the `defindex` related to this [`Paint`].
    fn defindex(&self) -> u32 {
        match self {
            Self::AColorSimilarToSlate => 5052,
            Self::ADeepCommitmentToPurple => 5031,
            Self::ADistinctiveLackOfHue => 5040,
            Self::AMannsMint => 5076,
            Self::AfterEight => 5077,
            Self::AgedMoustacheGrey => 5038,
            Self::AnExtraordinaryAbundanceOfTinge => 5039,
            Self::AustraliumGold => 5037,
            Self::ColorNo216190216 => 5030,
            Self::DarkSalmonInjustice => 5056,
            Self::DrablyOlive => 5053,
            Self::IndubitablyGreen => 5027,
            Self::MannCoOrange => 5032,
            Self::Muskelmannbraun => 5033,
            Self::NobleHattersViolet => 5029,
            Self::PeculiarlyDrabTincture => 5034,
            Self::PinkAsHell => 5051,
            Self::RadiganConagherBrown => 5035,
            Self::TheBitterTasteOfDefeatAndLime => 5054,
            Self::TheColorOfAGentlemannsBusinessPants => 5055,
            Self::YeOldeRusticColour => 5036,
            Self::ZepheniahsGreed => 5028,
            Self::AnAirOfDebonair => 5063,
            Self::BalaclavasAreForever => 5062,
            Self::CreamSpirit => 5065,
            Self::OperatorsOveralls => 5060,
            Self::TeamSpirit => 5046,
            Self::TheValueOfTeamwork => 5064,
            Self::WaterloggedLabCoat => 5061,
        }
    }
    
    /// Converts a `defindex` into its related [`Paint`], if it exists.
    fn from_defindex(defindex: u32) -> Option<Self> {
        match defindex {
            5052 => Some(Self::AColorSimilarToSlate),
            5031 => Some(Self::ADeepCommitmentToPurple),
            5040 => Some(Self::ADistinctiveLackOfHue),
            5076 => Some(Self::AMannsMint),
            5077 => Some(Self::AfterEight),
            5038 => Some(Self::AgedMoustacheGrey),
            5039 => Some(Self::AnExtraordinaryAbundanceOfTinge),
            5037 => Some(Self::AustraliumGold),
            5030 => Some(Self::ColorNo216190216),
            5056 => Some(Self::DarkSalmonInjustice),
            5053 => Some(Self::DrablyOlive),
            5027 => Some(Self::IndubitablyGreen),
            5032 => Some(Self::MannCoOrange),
            5033 => Some(Self::Muskelmannbraun),
            5029 => Some(Self::NobleHattersViolet),
            5034 => Some(Self::PeculiarlyDrabTincture),
            5051 => Some(Self::PinkAsHell),
            5035 => Some(Self::RadiganConagherBrown),
            5054 => Some(Self::TheBitterTasteOfDefeatAndLime),
            5055 => Some(Self::TheColorOfAGentlemannsBusinessPants),
            5036 => Some(Self::YeOldeRusticColour),
            5028 => Some(Self::ZepheniahsGreed),
            5063 => Some(Self::AnAirOfDebonair),
            5062 => Some(Self::BalaclavasAreForever),
            5065 => Some(Self::CreamSpirit),
            5060 => Some(Self::OperatorsOveralls),
            5046 => Some(Self::TeamSpirit),
            5064 => Some(Self::TheValueOfTeamwork),
            5061 => Some(Self::WaterloggedLabCoat),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn string_conversions() {
        assert_eq!(Paint::AColorSimilarToSlate.to_string(), "A Color Similar to Slate");
        assert_eq!(Paint::ADeepCommitmentToPurple.to_string(), "A Deep Commitment to Purple");
    }
    
    #[test]
    fn converts_to_primitive() {
        assert_eq!(16738740_u32, Paint::PinkAsHell as u32);
    }
    
    #[test]
    fn gets_defindex() {
        assert_eq!(5051_u32, Paint::PinkAsHell.defindex());
    }
    
    #[test]
    fn displays_as_string() {
        assert_eq!("Pink as Hell", &format!("{}", Paint::PinkAsHell));
    }
    
    #[test]
    fn converts_to_hex() {
        assert_eq!(0xFF69B4, Paint::PinkAsHell.color());
    }
    
    #[test]
    fn converts_from_hex_str() {
        assert_eq!(Paint::from_color_str("FF69B4").unwrap(), Paint::PinkAsHell);
    }
    
    #[test]
    fn converts_from_hex_str_lowercase() {
        assert_eq!(Paint::from_color_str("ff69b4").unwrap(), Paint::PinkAsHell);
    }
    
    #[test]
    fn converts_from_hex_str_lowercase_with_pound() {
        assert_eq!(Paint::from_color_str("#FF69B4").unwrap(), Paint::PinkAsHell);
    }
}
