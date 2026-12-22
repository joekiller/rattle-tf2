use repr_enum::repr_enum;
use crate::Colored;

repr_enum! {
    /// Quality.
    #[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[allow(missing_docs)]
    pub enum Quality: u32 {
        Normal = 0 => "Normal",
        Genuine = 1 => "Genuine",
        Rarity2 = 2 => "rarity2",
        Vintage = 3 => "Vintage",
        Rarity3 = 4 => "rarity3",
        Unusual = 5 => "Unusual",
        Unique = 6 => "Unique",
        Community = 7 => "Community",
        Valve = 8 => "Valve",
        SelfMade = 9 => "Self-Made",
        Customized = 10 => "Customized",
        Strange = 11 => "Strange",
        Completed = 12 => "Completed",
        Haunted = 13 => "Haunted",
        Collectors = 14 => "Collector's",
        DecoratedWeapon = 15 => "Decorated Weapon",
    }
}

impl Colored for Quality {
    /// Gets the related color of this quality as a hexadecimal color.
    fn color(&self) -> u32 {
        match self {
            Self::Normal => 0xB2B2B2,
            Self::Genuine => 0x4D7455,
            Self::Rarity2 => 0xFFFFFF,
            Self::Vintage => 0x476291,
            Self::Rarity3 => 0xFFFFFF,
            Self::Unusual => 0x8650AC,
            Self::Unique => 0xFFD700,
            Self::Community => 0x70B04A,
            Self::Valve => 0x56083F,
            Self::SelfMade => 0x70B04A,
            Self::Customized => 0xFFFFFF,
            Self::Strange => 0xCF6A32,
            Self::Completed => 0xFFFFFF,
            Self::Haunted => 0x38F3AB,
            Self::Collectors => 0xAA0000,
            Self::DecoratedWeapon => 0xFAFAFA,
        }
    }
    
    /// Converts a hexadecimal color into a [`Quality`].
    /// 
    /// # Examples
    /// ```
    /// use tf2_enum::{Quality, Colored};
    /// 
    /// assert_eq!(Quality::from_color(0x8650AC).unwrap(), Quality::Unusual);
    /// ```
    fn from_color(color: u32) -> Option<Self> {
        match color {
            0xB2B2B2 => Some(Self::Normal),
            0x4D7455 => Some(Self::Genuine),
            0x476291 => Some(Self::Vintage),
            0x8650AC => Some(Self::Unusual),
            0xFFD700 => Some(Self::Unique),
            0x56083F => Some(Self::Valve),
            0x70B04A => Some(Self::SelfMade),
            0xCF6A32 => Some(Self::Strange),
            0x38F3AB => Some(Self::Haunted),
            0xAA0000 => Some(Self::Collectors),
            0xFAFAFA => Some(Self::DecoratedWeapon),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Display;
    use std::str::FromStr;
    
    fn color_span<C: Colored + Display>(c: C) -> String {
        format!("<span style=\"color: {};\">{c}</span>", c.color_string())
    }
    
    #[test]
    fn get_html() {
        let quality = Quality::Strange;
        
        assert_eq!(color_span(quality), "<span style=\"color: #CF6A32;\">Strange</span>");
    }
    
    #[test]
    fn from_color() {
        assert_eq!(Some(Quality::Strange), Quality::from_color(0xCF6A32));
    }
    
    #[test]
    fn to_color() {
        assert_eq!(Quality::Strange.color(), 0xCF6A32);
    }

    #[test]
    fn converts_to_primitive() {
        assert_eq!(11_u32, Quality::Strange as u32);
    }
    
    #[test]
    fn converts_string_to_quality() {
        assert_eq!(Quality::DecoratedWeapon, Quality::from_str("Decorated Weapon").unwrap());
    }
    
    #[test]
    fn displays_as_string() {
        assert_eq!("Collector's", &format!("{}", Quality::Collectors));
    }
}
