use repr_enum::repr_enum;
use crate::Grade;

repr_enum! {
    /// Kill eater score type. Conversion from strings is not supported due to multiple variants
    /// having the same string representation. They can still be formatted into strings.
    #[derive(Debug, Hash, Eq, PartialEq, Ord, PartialOrd, Clone, Copy)]
    #[allow(missing_docs)]
    pub enum Rarity: u32 {
        Common = 17 => "common",
        Uncommon = 18 => "uncommon",
        Rare = 19 => "rare",
        Mythical = 20 => "mythical",
        Legendary = 21 => "legendary",
        Ancient = 22 => "ancient",
    }
}

impl From<Grade> for Rarity {
    fn from(grade: Grade) -> Self {
        match grade {
            Grade::Civilian => Self::Common,
            Grade::Freelance => Self::Uncommon,
            Grade::Mercenary => Self::Rare,
            Grade::Commando => Self::Mythical,
            Grade::Assassin => Self::Legendary,
            Grade::Elite => Self::Ancient,
        }
    }
}
