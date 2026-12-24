//! A Team Fortress 2 item as Steam sends it, its item code, and its look on a market.
//!
//! ```text
//! Item  --code-->  SKU  --look-->  Look
//! all that Steam says      `264;11;kt-3`      what buyers tell apart
//! ```
//!
//! Each is worked out from the one before and from the game's files, which [`tf2_schema`] reads. So two items with one code have one look.
//!
//! ```
//! use tf2_item::{Attribute, Item, Names, Value};
//! use tf2_schema::{Schema, Texts};
//!
//! // Two items called Launcher, as the game has two Rocket Launchers. The file is made up.
//! let file = br##"
//! "items_game"
//! {
//!     "items" { "18" { "item_name" "#Launcher" }  "205" { "item_name" "#Launcher" } }
//!     "attribute_controlled_attached_particles" { "weapon_unusual_effects" { "701" { "system" "hot" } } }
//! }"##;
//! let texts = br##""lang" { "Tokens" { "Launcher" "Launcher"  "Attrib_Particle701" "Hot" } }"##;
//! let file = keyvalues::parse(file, false).ok().unwrap();
//! let texts = keyvalues::parse(texts, true).ok().unwrap();
//! let schema = Schema::read(&file).ok().unwrap();
//! let texts = Texts::read(&texts).unwrap();
//! // The war paints' names stand in a file of their own. Here the same one will do.
//! let names = Names::read(&schema, texts, texts).ok().unwrap();
//!
//! // A Strange one with a Professional Killstreak. The tier is stored as the float 3.0.
//! let item = Item {
//!     defindex: 205,
//!     quality: 11,
//!     attributes: vec![Attribute { defindex: 2025, value: Value::Bits(3.0f32.to_bits()) }],
//!     ..Item::new(1)
//! };
//! let kind = schema.item(item.defindex).ok().unwrap().unwrap();
//! let code = item.code(&kind).unwrap();
//!
//! assert_eq!(code.to_string(), "205;11;kt-3");
//! assert_eq!(names.look(&code).item, 18);
//! assert!(tf2_item::problems(&code, &schema, &names).ok().unwrap().is_empty());
//! ```
//!
//! # How it works
//!
//! 1. [`Item`] has a field for each thing that Steam says, and works out nothing.
//! 2. [`Item::code`] looks up the attributes that a code has a place for. Most are stored as the bits of an `f32`, which has to be a
//!    whole number. A value that no code can hold is an error, since leaving it out would give two different items one code.
//! 3. [`Names::read`] lists the names of all items, effects and war paints once. [`Names::look`] takes the first number with the same
//!    name for each of them, and folds the quality.
//! 4. [`problems`] says what in a code isn't in the game's files, and which spells can't be on one item, for codes that come from elsewhere. It only
//!    warns, and leaves the code as it is.
//!
//! `specs/` says what each function returns. `lemmas/Codes.antt` proves that a code says all that it should and that its text is read
//! back as the same code, and `lemmas/Looks.antt` that a look doesn't depend on how a source words the item.

mod check;
mod code;
mod item;
mod look;
#[cfg(test)]
mod tests;

pub use check::{can_have, can_meet, problems, Problem};
pub use code::Unreadable;
pub use item::{Attribute, Component, Item, Value};
pub use look::{Look, Names};
