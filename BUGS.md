# Bugs found and fixed

"Seen" means that the original code was run and showed the bug. "Latent" means that no public type can show it today.
Apart from these, the ports give the same results as the originals on every enum variant and on about 1.5 million random
inputs (prices, SKUs, colors, codes and machine IDs).

## another-steam-totp 0.4.2

| Where | What happens | Fix | |
|---|---|---|---|
| `lib.rs`, `get_offset_timestamp` | The offset is server time minus local time, and it is subtracted from local time. A clock that is 60 s slow ends up 120 s off, so codes are wrong whenever an offset is used. steam-tradeoffer-manager passes its `time_offset` through this. | Add it | Seen |
| `lib.rs`, `subtract_unsigned_signed` | Overflows for `i64::MIN` | Saturate | Seen |
| `lib.rs`, `get_hmac_msg` | An empty secret gives a code. `Error::EmptySecret` is never returned, since HMAC takes a key of any length. | Check for it | Seen |

## nice-colors 0.1.0

| Where | What happens | Fix | |
|---|---|---|---|
| `color.rs`, `to_decimal` | Swaps red and blue: `#FF0000` gives `0x0000FF`. The tests use only greys. | Big-endian bytes | Seen |
| `parse.rs`, `rgba` | `rgba(0 0 0 1)` has an alpha of 1/255, and that is what `to_rgba_string` writes for an opaque color | Read 0 and 1 as CSS does | Seen |
| `parse.rs`, `hsl` | `hsla(.. 1)` and `hsla(.. 0)` are refused, though `to_hsla_string` writes them | The same | Seen |
| `parse.rs`, `rgba` | `rgb(256 0 0)` is black | Clamp to 255 | Seen |
| `parse.rs`, `hex` | `+FFFFF` is a color | Digits only | Seen |
| `parse.rs`, `hsl` | A negative or fractional hue is refused | Read it as an angle | Seen |
| `html.rs` | `darkseagreen` is not a color. The table has it as `darksea_green`. | Its CSS name | Seen |
| `helpers.rs`, `parse_percent` | `rgb(nan% 0 0)` is a color, and so is `rgb(inf% 0 0)`, since Rust's parser takes these words | Numbers only | Seen |
| `parse.rs`, `rgba` | An alpha can be `nan` or `inf`, and `rgba(0 0 0 1.5)` has an alpha of 1.5 | Numbers only, from 0 to 1 | Seen |
| `parse.rs`, `rgba` | `rgb(-+5 0 0)` is a color | One sign at most | Seen |
| `color.rs`, `blend` | Gives black for an amount that is NaN, while `darken` leaves the color as it is | Leave it | Seen |
| `hsl_color.rs`, `rotate_hue` | Takes off one turn at most: 10 + 800 gives 450 | Take off every turn | Seen |

## tf2-price 0.14.0

| Where | What happens | Fix | |
|---|---|---|---|
| `currencies.rs`, `from_keys_f32` | Cuts off instead of rounding, so it is often one weapon short: 2.3 keys at 50 ref gives 269, not 270. That was so for 3,726 of 8,000 prices tried. | Round | Seen |
| `helpers.rs`, `to_metal`, `checked_to_metal` | Each step saturates or fails, not the total. Where the keys alone don't fit in 64 bits but the total does, `to_weapons` is off and `checked_to_weapons` gives `None`: 2^62 keys at 2 weapons, less 1 weapon. Found by writing the contract. | Compute in 128 bits | Seen |
| `currencies.rs`, `Display` | -6 weapons prints as `0.33 ref`, without its sign. `Currency::MIN` overflows. | Write the sign apart | Seen |
| `float_currencies.rs`, `Display` | -1.33 prints as `-1 ref`, and 1.999 as `1.100 ref` | Round first, write the sign apart | Seen |
| `currencies.rs`, `round` | `Rounding::Refined` is wrong below zero: -23.55 goes to -23, not -24 | Round away from zero on both sides | Seen |
| `currencies.rs`, `round` | Overflows near the ends of the range | Saturate | Seen |
| `currencies.rs`, `from_weapons`, `neaten` | Panic if the key price is 0, though documented as saturating | Leave the value in weapons | Seen |
| `helpers.rs`, `parse_currencies` | An error's span points at the first place where the word's text occurs, so in `2 keys, 3 ke` at `keys` | Track positions | Seen |
| `helpers.rs`, `parse_currency_from_string` | `nan ref` is 0, and `inf ref` is the largest value | New error `MetalOutOfBounds` | Seen |
| `helpers.rs`, `parse_currency_from_string` | Metal can be off by a weapon: from about 932,000 ref for whole weapons, and from 14,563.86 ref for any decimals | Parse as `f64` | Seen |
| `PartialEq` between the two types | Depends on the side: NaN metal equals 0 one way only | One comparison for both | Seen |
| `float_currencies.rs`, `Ord` | NaN is equal to everything, which isn't an order | NaN is above every number | Seen |

## tf2-enum 0.14.0

| Where | What happens | Fix | |
|---|---|---|---|
| `spell.rs`, `From<FootprintsSpell> for ItemAttribute` | Gives footprints the paint spells' defindex, 1004, not 1005 | `FootprintsSpell::DEFINDEX` | Seen |
| `spell_set.rs`, `insert_or_replace_last`, `replace` | A set can hold two spells of one type, which its docs rule out | Replace the one of that type, or refuse | Seen |
| `strange_part_set.rs`, `replace` | A set can hold one strange part twice | Refuse | Seen |
| Both sets, `Ord` | Two equal sets can compare as different | Compare sorted, as `==` does | Seen |
| `item_slot.rs`, `stock_weapons` | Melee lists the Bottle twice | Once | Seen |
| `stock_weapon.rs`, `item_slot` | The Bottle is a secondary weapon, though `ItemSlot::Melee` lists it | Melee | Seen |
| `stock_weapon.rs`, `econ_defindex` | `None` for the Medi Gun, the Invis Watch and the Construction PDA, which have one. The docs name just three others that don't. | 211, 212 and 737, the last of each one's `defindexes` | Seen |
| `item_level.rs`, `levels` | The Duck Badge has no level 11, and after 12 it goes on with levels 6 to 20 of the Halloween ranks, so 10,000 is "Cheerful" and 38,000 is "Merasmus's Own" | The scores and names of the game: `Journal_DuckBadge` in items_game.txt has the scores 1 to 21, and tf_english.txt has the names | Seen |
| `item_level.rs`, `levels` | `KillEaterOperationContractRank` has the scores of `KillEaterContractPointsEarnedRank`: 2500, 5000, 6840 and 6840. So 3,000 contract points are "Bronze", not "Australium". | 1000, 2000, 3000 and 3000, as in the game's items_game.txt | Seen |
| `strange_part.rs`, `is_cosmetic_part` | Says yes for Full Health Kills and no for Fires Survived. Their items are called "Strange Part: Full Health Kills" and "Strange Cosmetic Part: Fires Survived". | The other way round | Seen |
| `traits.rs`, `extract_color` | Takes `+` for a digit, but no named color is small enough to be reached that way | Digits only | Latent |
| `traits.rs`, `try_from_attribute_float_value` | 2^32 passes the range check and becomes `u32::MAX` | `>=` | Seen |

## tf2-sku 0.7.0

| Where | What happens | Fix | |
|---|---|---|---|
| `sku.rs`, `parse_sku_element` | A flag with a number still counts, so `uncraftable7` is uncraftable | Ignore it, like any unknown attribute | Seen |

## steam-machine-id 0.2.0

| Where | What happens | Fix | |
|---|---|---|---|
| `helpers.rs`, `create_random_str` | Random IDs hash an `f32`, of which `rand` gives 2^24, so they repeat across machines: 15 repeats in 20,000 IDs | Hash 20 random bytes. `random` now returns a `Result`. | Seen |

## Left as they are

- `tf2-sku` silently drops strange parts and spells that don't fit in their sets.
- `KillEaterScoreType` has three variants called "Kills", so reading that name gives the first.
- `tf2-enum`'s `try_from_attribute_value` gives `None` for every attribute. No type says what else it should give.
- `tf2-enum` has `serde` aliases on `StrangePart`, which do nothing, since it is stored as a number.
- `tf2-price` accepts 2^63 as an in-range float. One of its tests asks for this.
