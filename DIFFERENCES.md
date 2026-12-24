# How the ports differ from the originals

This is for anyone who moves from one of Julia Rose's crates to its port: where the two give different results, and what each gives. The versions
are the ones in the [README](README.md), and later ones may differ. Apart from what is listed here, the ports gave the same results on every enum
variant and on about 1.5 million random inputs (prices, SKUs, colors, codes and machine IDs).

What the ports add, leave out or arrange in another way is in the README, under "What was changed".

## `steam_totp` and another-steam-totp 0.4.2

| Where | The original | The port |
|---|---|---|
| `lib.rs`, `get_offset_timestamp` | Subtracts the time offset from local time | Adds it. The offset is server time minus local time, so the sum is the server's time. |
| `lib.rs`, `subtract_unsigned_signed` | Overflows for `i64::MIN` | Stops at the end of the range |
| `lib.rs`, `get_hmac_msg` | Gives a code for an empty secret | Gives `Error::EmptySecret` |

Code that passes an offset with its sign turned around, to suit the original, has to pass it as server time minus local time here.

## `nice_colors` and nice-colors 0.1.0

| Where | The original | The port |
|---|---|---|
| `color.rs`, `to_decimal` | `#FF0000` gives `0x0000FF` | `0xFF0000` |
| `parse.rs`, `rgba` | An alpha of `1` is 1 out of 255 | 0 and 1 are transparent and opaque, as in CSS and as `to_rgba_string` writes them. Whole numbers from 2 to 255 stay out of 255. |
| `parse.rs`, `hsl` | Refuses an alpha of `0` or `1` | Reads them in the same way |
| `parse.rs`, `rgba` | `rgb(256 0 0)` is black | Values above 255 count as 255 |
| `parse.rs`, `hex` | Reads `+FFFFF` as a color | Takes digits only |
| `parse.rs`, `hsl` | Refuses a negative or fractional hue | Reads it as an angle |
| `html.rs` | Has the name `darksea_green` | Has `darkseagreen`, the name in CSS |
| `helpers.rs`, `parse_percent` | Takes `nan%` and `inf%` | Takes numbers only |
| `parse.rs`, `rgba` | An alpha can be `nan`, `inf` or 1.5 | It is a number, and one above the range counts as its end: 1.5 is 1 |
| `parse.rs`, `rgba` | Reads `rgb(-+5 0 0)` | Takes one sign at most |
| `color.rs`, `blend` | Gives black for an amount that is NaN | Leaves the color as it is, like `darken` |
| `hsl_color.rs`, `rotate_hue` | Takes off one turn at most: 10 + 800 gives 450 | Takes off every turn: 90 |

## `tf2_price` and tf2-price 0.14.0

| Where | The original | The port |
|---|---|---|
| `currencies.rs`, `from_keys_f32` | Cuts off to whole weapons: 2.3 keys at 50 ref gives 269 | Rounds: 270 |
| `helpers.rs`, `to_metal`, `checked_to_metal` | Each step has to fit in 64 bits | Only the total has to. This matters where the keys alone don't fit, as for 2^62 keys at 2 weapons, less 1 weapon. |
| `currencies.rs`, `Display` | -6 weapons is `0.33 ref`, and `Currency::MIN` overflows | `-0.33 ref`, and every value has a text |
| `float_currencies.rs`, `Display` | -1.33 is `-1 ref`, and 1.999 is `1.100 ref` | `-1.33 ref` and `2 ref` |
| `currencies.rs`, `round` | `Rounding::Refined` takes -23.55 to -23 | To -24, away from zero on both sides |
| `currencies.rs`, `round` | Overflows near the ends of the range | Stops at the end of the range |
| `currencies.rs`, `from_weapons`, `neaten` | Panic if the key price is 0 | Leave the value in weapons |
| `helpers.rs`, `parse_currencies` | An error's span is the first place where the word's text occurs | It is the place of the word itself, as in `2 keys, 3 ke` |
| `helpers.rs`, `parse_currency_from_string` | `nan ref` is 0, and `inf ref` is the largest value | Both give a new error, `MetalOutOfBounds` |
| `helpers.rs`, `parse_currency_from_string` | Reads metal as `f32`, which can be off by a weapon: from about 932,000 ref for whole weapons, and from 14,563.86 ref for any decimals | Reads it as `f64` |
| `PartialEq` between the two types | NaN metal equals 0 on one side of `==` only | The same on both sides |
| `float_currencies.rs`, `Ord` | NaN is equal to every number | NaN is above every number |

## `tf2_enum` and tf2-enum 0.14.0

| Where | The original | The port |
|---|---|---|
| `spell.rs`, `From<FootprintsSpell> for ItemAttribute` | Gives 1004, the defindex of the paint spells | Gives 1005, `FootprintsSpell::DEFINDEX` |
| `spell_set.rs`, `insert_or_replace_last`, `replace` | Can leave two spells of one type in a set | Replace the one of that type, or refuse |
| `strange_part_set.rs`, `replace` | Can leave one strange part in a set twice | Refuses |
| Both sets, `Ord` | Goes by the order of the items, so two equal sets can compare as different | Compares them sorted, as `==` does |
| `item_slot.rs`, `stock_weapons` | Lists the Bottle twice for melee | Once |
| `stock_weapon.rs`, `item_slot` | The Bottle is a secondary weapon | Melee |
| `stock_weapon.rs`, `econ_defindex` | `None` for the Medi Gun, the Invis Watch and the Construction PDA | 211, 212 and 737, the last of each one's `defindexes` |
| `item_level.rs`, `levels` | The Duck Badge has no level 11, and has the scores and names of the Halloween ranks after level 12 | The scores 1 to 21 of `Journal_DuckBadge` in `items_game.txt`, with the names in `tf_english.txt` |
| `item_level.rs`, `levels` | The last four scores of `KillEaterOperationContractRank` are 2500, 5000, 6840 and 6840, as for `KillEaterContractPointsEarnedRank` | 1000, 2000, 3000 and 3000, as in `items_game.txt` |
| `strange_part.rs`, `is_cosmetic_part` | Yes for Full Health Kills, and no for Fires Survived | The other way round, as their items are named in the game |
| `traits.rs`, `extract_color` | Takes `+` for a digit. No named color can be reached that way. | Takes digits only |
| `traits.rs`, `try_from_attribute_float_value` | 2^32 becomes `u32::MAX` | Refuses it |

## `tf2_sku` and tf2-sku 0.7.0

| Where | The original | The port |
|---|---|---|
| `sku.rs`, `parse_sku_element` | A flag with a number after it counts, so `uncraftable7` is uncraftable | It is ignored, like any unknown attribute |

## `steam_machine_id` and steam-machine-id 0.2.0

| Where | The original | The port |
|---|---|---|
| `helpers.rs`, `create_random_str` | Makes random IDs from an `f32`, of which there are 2^24 | Makes them from 20 random bytes. `random` returns a `Result`. |

## The same in both

These may be unexpected, and the ports keep them:

- `tf2_sku` leaves out strange parts and spells that don't fit in their sets, without an error.
- `KillEaterScoreType` has three variants called "Kills", and reading that name gives the first.
- `try_from_attribute_value` of `tf2_enum` gives `None` for every attribute.
- `tf2_price` takes 2^63 as a float in range.
