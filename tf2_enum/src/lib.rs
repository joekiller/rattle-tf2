//! Provides enumerated types for attributes related to the Team Fortress 2 item schema.
//! 
//! Definitions are generally stable, though Valve occasionally changes spelling or adds new values.
//! Frequently updated values like items, skins, and particles are not included.
//! 
//! Includes some additional utilities, such as [`SpellSet`] and [`StrangePartSet`] or working with
//! sets of spells and strange parts respectively.
//! 
//! ## Usage
//! 
//! ```
//! use tf2_enum::{Quality, Spell, IntoEnumIterator};
//! use std::str::FromStr;
//! 
//! assert_eq!("Unusual".parse::<Quality>().unwrap(), Quality::Unusual);
//! assert_eq!(Quality::Unusual as u32, 5);
//! assert_eq!(Spell::HalloweenFire.to_string(), "Halloween Fire");
//! 
//! /// Iterate over all quality values.
//! for quality in Quality::iter() {
//!     println!("{quality}");
//! }
//! ```
//! 
//! This is a port of Julia Rose's [tf2-enum](https://github.com/juliarose/tf2-enum) 0.14.0, which is
//! under the MIT license (see `LICENSE`). It has no `serde` or `sqlx` support. The derives of `strum`
//! and `num_enum` are replaced by the `repr_enum` crate's macro. Its tests called `regression_..`
//! show where it differs on purpose.

#![warn(missing_docs)]

pub mod econ_attributes;
pub mod error;
pub mod prelude;

mod attribute_def;
mod attribute_value;
mod capability;
mod class;
mod craft_class;
mod craft_material_type;
mod description_format;
mod drop_type;
mod effect_type;
mod flags;
mod gc_item_sort;
mod grade;
mod holiday_restriction;
mod item_attribute;
mod item_level;
mod item_slot;
mod kill_eater_score_type;
mod killstreak_tier;
mod killstreaker;
mod origin;
mod paint;
mod quality;
mod rarity;
mod sheen;
mod spell;
mod spell_set;
mod stock_weapon;
mod strange_part;
mod strange_part_set;
mod traits;
mod wear;

// Traits and utility re-exports
// The names that strum and num_enum use, so that callers keep their imports.
pub use repr_enum::{Enumerated as EnumCount, Enumerated as IntoEnumIterator};
pub use repr_enum::Numbered as TryFromPrimitive;
pub use traits::{
    whole_number,
    Attribute,
    Attributes,
    AttributeSet,
    TryFromIntAttributeValue,
    Colored,
    HasItemDefindex
};

// Enum re-exports
pub use attribute_def::AttributeDef;
pub use attribute_value::AttributeValue;
pub use capability::Capability;
pub use class::Class;
pub use craft_class::CraftClass;
pub use craft_material_type::CraftMaterialType;
pub use description_format::DescriptionFormat;
pub use drop_type::DropType;
pub use effect_type::EffectType;
pub use flags::Flags;
pub use gc_item_sort::GCItemSort;
pub use grade::Grade;
pub use holiday_restriction::HolidayRestriction;
pub use item_attribute::ItemAttribute;
pub use item_level::{ItemLevel, Level};
pub use item_slot::ItemSlot;
pub use kill_eater_score_type::KillEaterScoreType;
pub use killstreak_tier::KillstreakTier;
pub use killstreaker::Killstreaker;
pub use origin::Origin;
pub use paint::Paint;
pub use quality::Quality;
pub use rarity::Rarity;
pub use sheen::Sheen;
pub use spell::{FootprintsSpell, PaintSpell, Spell};
pub use spell_set::{SpellSet, SpellSetIterator};
pub use stock_weapon::StockWeapon;
pub use strange_part::StrangePart;
pub use strange_part_set::{StrangePartSet, StrangePartSetIterator};
pub use wear::Wear;
