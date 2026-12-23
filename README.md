# rattle-tf2

Ports of [Julia Rose's](https://github.com/juliarose) Rust crates for Team Fortress 2 to
[Rattle](https://github.com/anthropics/rattle), with some bugs fixed. The designs, the APIs and most of the code are Julia Rose's.
The ports are written in Rattle's Rust dialect, so stable Rust builds them too, once the contracts are taken out.

| Crate | Port of | At commit | Unit tests from the original | New tests |
|---|---|---|---|---|
| `tf2_price` | [tf2-price](https://github.com/juliarose/tf2-price) 0.14.0 | 7693be4 | 90 of 102 | 20 |
| `tf2_enum` | [tf2-enum](https://github.com/juliarose/tf2-enum) 0.14.0 | cb02a71 | 58 of 76 | 13 |
| `tf2_sku` | [tf2-sku](https://github.com/juliarose/tf2-sku) 0.7.0 | fdf3c22 | 14 of 17 | 4 |
| `nice_colors` | [nice-colors](https://github.com/juliarose/nice-colors) 0.1.0 | 5b104d4 | 23 of 26 | 13 |
| `steam_totp` | [another-steam-totp](https://github.com/juliarose/another-steam-totp) 0.4.2 | a50b3ef | 6 of 6 | 2 |
| `steam_machine_id` | [steam-machine-id](https://github.com/juliarose/steam-machine-id) 0.2.0 | faeacd5 | 10 of 10 | 1 |

The tests left out need `serde_json`, but for one of `nice_colors`, whose function Rust's own `strip_suffix` stands in for.

`tf2_metal` isn't a port. It splits a value into keys and weapons, and rounds it to a refined. `tf2_price` does the same sums in
code of its own.

`tf2_schema` isn't a port either. It reads the game's own `items_game.txt` and text files as types: items with their prefabs worked
out, effects, attributes, strange scores and their ranks. It builds on `keyvalues` from rattle-extras. None of the game's data is in this
repository.

`tf2_item` stands on `tf2_schema` and `tf2_sku`. It takes an item as Steam sends it, gives its item code, and from that its look on a market,
which is what buyers tell apart.

## What is checked

| Crate | Never undefined behavior | Right answers |
|---|---|---|
| `tf2_price` | Proved | Proved for the arithmetic, the texts and the conversions of decimals, as listed below. The rest is tested. |
| `tf2_metal` | Proved | Proved |
| `tf2_sku` | Proved | Proved for reading and writing item codes, as listed below. The rest is tested. |
| `tf2_schema` | Proved | Proved, as listed below |
| `tf2_item` | Proved | Proved, as listed below |
| `tf2_enum` | Proved | Proved for the tables, the sets, colors and most attribute values, as listed below. The rest is tested. |
| `steam_totp` | Proved | Proved, apart from the call that asks the system for the time, as listed below |
| `steam_machine_id` | Proved | Proved, apart from `random`, as listed below |
| `nice_colors` | Proved | Proved, with a bound on the rounding error where there is one, as listed below |

`float_facts` and `text_facts` have no code. They hold facts about `f32` and about reading numbers from text, for the proofs of the
others.

"Tested" means the tests above. The ports also gave the same results as the originals on random input, apart from the bugs fixed.
`bazel test //...` checks everything else here, with Rattle's compiler at commit 3237c14.

### What is proved of `tf2_price`

Each function has its contract in `src/`, beside the code. The words that the contracts use are defined in `specs/Lib.antt`. They hold
for every input, unless a limit is named.

- **Worth:** `to_weapons` is exactly `keys * price + weapons`, or the end of the range if that doesn't fit. `checked_to_weapons` is
  that too, or `None` just if it doesn't fit.
- **Splitting a value into keys and weapons:** `from_weapons`, `checked_from_weapons` and `neaten` lose nothing and gain nothing at
  any key price above 0, unless `neaten` is given more than fits. What stays in weapons is worth less than a key, and is a debt only
  if the whole value is.
- **Rounding:** `round` gives the right multiple of a scrap or a refined in all its modes, or the end of the range.
- **Operators:** `+`, `-`, `*` and `/` between currencies and whole numbers, their assigning forms and the `checked_` methods.
- **Comparing:** `can_afford` and `is_empty` are what their names say. The order is a lawful total order that agrees with `==`.
- **Refined as decimals:** the contracts of `get_metal_float_from_weapons` and `get_weapons_from_metal_float` bound how far off each
  one is. Together they say that weapons turned into refined and back are the same number, up to 2^20 weapons (58,254 refined) on
  either side of 0. `checked_get_weapons_from_metal_float` gives nothing for a NaN or an infinity.
- **Reading text:** `try_from` and `parse` read a text such as `2 keys, 23.44 ref` as `specs/Text.antt` says, for every text, and
  refuse any other. That holds for `Currencies` and for `FloatCurrencies`. Metal is read as the `f64` nearest to it, and up to 2^48
  weapons it is off by at most 9/16 of a weapon, of which rounding to a whole number takes 1/2.
- **Writing text, there and back:** `to_string` and a plain `{}` give exactly the text that `written` defines for `Currencies`. Reading that text gives the
  same currencies, for any keys and up to 2^47 weapons (7.8 trillion refined) on either side of 0.
- **Decimals to currencies:** `from_keys_f32`, `from_float_currencies_with`, `try_from_float_currencies_with`,
  `FloatCurrencies::to_weapons` and `checked_to_weapons` take the whole keys exactly, and round the fraction of a key and the metal to
  a weapon each. The contracts bound how far the result is from what the decimals are worth: 5/8 of a weapon where one thing is
  rounded, and 19/16 or 9/8 where two are. They hold up to 2^20 keys at up to 3,640 refined each, or 2^20 weapons in all for the last
  two, and up to 58,254 refined of metal.
- **Between the two types, there and back:** `Currencies` turned into `FloatCurrencies` and back are the same, up to 2^24 keys and 2^20
  weapons. `FloatCurrencies` with a fraction of a key, or with a NaN or an infinity, are refused.
- **`*` and `/` with a decimal:** each count is at most 9/16 from the exact result, up to 2^20 in and out, and `/` with 0 aside. So a result
  that is a whole number is exact.
- **Operators of `FloatCurrencies`:** in all 44 forms, each result is one IEEE 754 operation for the keys and one for the metal.
  `Currencies` and whole numbers are turned into floats first.
- **`FloatCurrencies` in order:** the order is a lawful total order, with NaN above every number and equal to itself, and `==` agrees
  with it. With a NaN on either side, `can_afford` is false.
- **`Price`, currencies with their key price:** `new` refuses a key price of 0 or below. `to_weapons` and `compare` are exact for every
  price, each at its own key price, and `lemmas/Prices.antt` proves that the prices of any three days are in order. `to_keys` is one division
  of two `f64`s. `checked_add` and `checked_sub` give a price just if both have the same key price and the sum fits. At one key price a sum
  is worth what its parts are, and that is false for two. `converted` keeps the whole keys, and makes the metal the same part of a key as
  before, to within half a weapon.
- **No panics:** the functions named here never panic or run forever. For the operators and the order, Rattle's traits leave no place
  to say that. `/` with 0 panics, as it does on numbers.

What no contract covers, so that only tests back it:

- How `FloatCurrencies` are written.
- `==` between `Currencies` and `FloatCurrencies`, and a `{}` with a width.
- Which error a bad text or a bad decimal gives, and the position in it.
- Decimals above the limits named here, beyond that nothing panics.
- The macro `ref_to_weps!`.

The order of `Currencies` goes by keys and then weapons, as in the original. It knows no key price, so it doesn't say which of two is worth
more. `Price::compare` does.

### What is proved of `tf2_sku`

An item code is a text such as `264;11;kt-3;ks-1;ke-2002`. The contracts are about its bytes. `specs/Writing.antt` says what the code
of an item is, `specs/Reading.antt` says what any text means as a code, and `specs/Names.antt` lists the names in one.

- **Writing:** `to_string`, `to_sku_string` and a plain `{}` give exactly the code that `written` defines.
- **In another library's order:** `in_order` writes the elements in the order of the Node.js or the Python library, as `parts_in` lists them.
- **Reading:** `parse`, `try_from` and `from_str` give the item that `read` defines, for every text. They give an error just if `read`
  has no item for it: the defindex or the quality is missing or no such number, or a known attribute lacks its number, or has one that
  is too large or stands for nothing. Unknown attributes are ignored.
- **There and back:** reading an item's own code, in any of the three orders, gives the same item, with the same spells and strange parts in the same order. It
  moves empty slots to the end, which `==` doesn't see. This needs that no two of the spells are of one type, and that no strange part is
  there twice. That holds of a set that `new` or `from` made and `insert` added to. `as_mut_slice` and `iter_mut` can break it.
- **Reading what can be read:** `parse_attributes` gives what `read_leniently` defines, for every text. If `parse` gives an item, it
  gives the same one.
- **Comparing:** `==` holds just if all the fields are the same, with the spells and the strange parts in any order of slots. The order is a
  lawful total order that agrees with it, and equal items have the same hash.
- **No panics:** none of these panics or runs forever, for any text or item.

What no contract covers, so that only tests back it:

- Which error a bad code gives, and what the errors say.
- A `{}` with a width, which changes nothing, as in the original.
- That the other two libraries write in these orders. On 19,643 random codes, `@tf2autobot/tf2-sku` 3.1.0 for Node.js, with and without
  `legacy`, and tf2-sku 2.1.0 for Python gave the same texts, for all the elements that each of them knows.

### What is proved of `tf2_enum`

The tables are data: a proof can't show that a number or a name is the one that the game uses. What it can show is that the tables fit
together, and four of the bugs in [BUGS.md](BUGS.md) turned up that way.

- **Names:** `to_string` and a plain `{}` write the name of each variant of the 27 enums, and `from_str` reads just these names, each as
  the variant that has it, and nothing else.
- **Numbers:** `try_from` and `u32::from`, for the 16 enums that have numbers. No two in a table share one, so each is read back as it
  was. Any other number is refused, with an error that holds it.
- **Colors:** `color`, `from_color` and `color_string` of qualities, grades and paints. A color's text is read as that color, and
  every color stands for the one that has it. Where qualities share one, it is the one that the original gives. Both colors of a
  paint are read back, and `is_team_paint` is whether they differ.
- **Items:** `defindex` and `from_defindex` of paints, strange parts and stock weapons, each read back as it was.
- **Stock weapons:** `Class::stock_weapons` lists a weapon just if `used_by_class` says so, but for the Engineer's `PDA`, which the
  game doesn't use and the original leaves out on purpose. `ItemSlot::stock_weapons` lists one just if `item_slot` is that slot. The
  Shotgun is in two. `econ_defindex` is the last of a weapon's items, if it has more than one.
- **Levels:** each rank's levels count up from 0, and `score_level` gives the first one whose required score is above the score, or the last.
- **Strange parts and kinds of scores:** each strange part has a kind of score, and back. `is_cosmetic_part` agrees with the part's own
  name, which `from_strange_part_name` reads back.
- **Spells:** which attribute and number each has, and the conversions between the kinds of spells.
- **Attribute values:** the float of each paint, sheen, killstreaker, killstreak tier, wear, paint spell and footprints spell, and of
  the numbers and flags in `econ_attributes`. `try_from_attribute_float_value` takes just the whole numbers from 0 up to 2^32 that stand for something, and
  reads each of the enums' own floats as the value that has it. A wear is read from the nearest fifth, of an `f32` or an `f64`.
  `Wear::in_game` reads it as the game does, which gives the same for the five floats that the game uses.
- **Sets of spells and strange parts:** `insert`, `try_insert`, `insert_or_replace_last`, `remove`, `take`, `replace`, `clear`,
  `contains`, `len`, `get`, `first`, `last`, `is_empty`, `difference`, `intersection`, `is_disjoint`, `is_subset` and `is_superset`, for every set.
  `==` holds just if both hold the same, in any order of slots, and the order and the hash agree with it. Of items that clash, `from`
  keeps the first spell but the last strange part, as the original does. Going through a set gives just the items in it, in the order of
  the slots, and so does turning it into a `Vec`.

What no contract covers, so that only tests back it:

- The sets' `iter`, `iter_mut`, `retain`, `extend` and `collect`, and how a set is written.
- The attribute definitions, `ItemAttribute`, and how an `AttributeValue` is written.

### What is proved of `tf2_schema`

`specs/` says what each function gives, in terms of the keys that `keyvalues::parse` read, whose own contract says what those are for any
text. The contracts hold for every file, also for one that makes no sense.

- **Items:** `Schema::read`, `defindexes` and `item`. An item lies on the prefabs that it names, and those on theirs. `specs/Merging.antt`
  says how blocks lie on each other: a text replaces the text below, a block goes on top of the block below, key by key, and `a` to `z` match
  `A` to `Z`.
- **The item's own keys win:** `lemmas/Layers.antt` proves it of that definition. What an item or a prefab says itself stands,
  whatever the prefabs say, and any other key is as the prefabs have it.
- **Circles:** an item is refused just if a prefab that it leads to leads back to itself, as `lemmas/Circles.antt` proves. So a file never
  makes this run forever.
- **Reading an item:** `get`, `text`, `inside` and `names` of `Merged`, and `can`, `attribute` and `number` of `Item`.
- **The other sections:** `effects`, `attributes`, `score_types`, `levels`, `values`, `string_lookup` and `section`.
- **Names:** `Texts::get` and `named` find the text that a name such as `#TF_Weapon_Bat` stands for, `effect` the name of an effect, and
  `war_paints` the war paints by number.
  `utf8` turns the text files' UTF-16 into UTF-8, for every file.
- **Comparing tables:** `differences` gives just the rows that only one of two tables has, and nothing if they have the same rows.
- **No panics:** none of these panics or runs forever, for any file.

What no contract says:

- That the game reads the file this way. The rules are those of Valve's public Source SDK, where `econ_item_schema.cpp` works prefabs out. They
  were compared with a second reader, written in Python: for all 11,615 items of build 11191711 the two agree on all 463,697 texts.
- How long an item takes. Prefabs that name two others, which name two others, and so on, double the work at each step. The real file goes
  a few steps deep, and all of its items take 30 milliseconds.

It differs from the game in two things. The game never comes back from prefabs in a circle, and this gives an error. The game takes `0.5` or
`-1` for a yes or no as C++'s `atoi` does, and this takes whole numbers alone. The real file has only `0` and `1`.

`check_game.rs` compares the tables of `tf2_enum` with the files. With build 11191711, qualities, rarities, grades, spells, sheens,
killstreakers, the kinds of score with their ranks, strange parts and paints are all the same. One thing differs: the Revolver is a
secondary weapon in the game, and `StockWeapon::item_slot` says primary, as the original does.

### What is proved of `tf2_item`

- **The code:** `Item::code` gives the code that `specs/Code.antt` defines, from the item's attributes and what the schema says of its
  defindex. It gives an error just if the item says something that no code can. `lemmas/Codes.antt` lists what each part of a code stands for.
- **Read back:** the text of an item's code is read as the same code. That needs no conditions here, unlike in `tf2_sku`.
- **The look:** `Names::look` gives the look that `specs/Look.antt` defines, from the code alone and the names in the files. So two items with
  one code have one look.
- **However it is worded:** `lemmas/Looks.antt` proves that a Strange item has one look whether a source calls it Strange or a Unique that counts
  something, that a painted weapon has one whatever quality it is said to be of, and that two numbers with one name are one. The look of a look is
  itself, as long as no number is in the files twice and no unpainted item shares its name with an earlier painted one. `check_game.rs`
  checks both, and they hold for build 11191711.
- **Problems:** `problems` gives just what `specs/Checking.antt` calls one: an item, effect, war paint, target or output that isn't in
  the files, or a paint on an item that can't be painted.
- **No panics:** none of these panics or runs forever, for any item, code or file.

What no contract says:

- That Steam sends items this way, or that buyers tell apart just these things. The attributes' numbers are those of `tf2_enum` and the files.
  The look is one choice of what matters: it leaves out paint, sheens, killstreakers, strange parts, Festivizers and numbers.
- That the game ever gave out an item with a code. `problems` only compares numbers with the files.

### What is proved of `steam_totp`

`specs/Lib.antt` says what a login code, a confirmation key and a device ID are. It builds on the contracts of `digest`, which say that
SHA-1, HMAC, Base64 and hexadecimal are what their standards define.

- **Secrets:** a secret is hexadecimal if it can be, and Base64 otherwise. If it is neither, or it is empty, the error says which.
- **Login codes:** for every secret and every time, the code is the one that `login_code` defines: RFC 6238's code with steps of 30
  seconds, written as five characters in Steam's alphabet.
- **Confirmation keys:** the key is the Base64 of the HMAC of the time and the tag.
- **Device IDs:** `get_device_id` and `get_device_id_with_salt` give the hash of the account's number and the salt, cut into groups.
- **The clock:** given what the clock says, the offset is added to it, or worked out from a server's time, with the right sign and
  without wrapping around. A clock before 1970 gives an error.
- **No panics:** none of the functions with a contract panics or runs forever.

`lemmas/Examples.antt` computes what the original's own tests expect from `specs/`, as a check that those say what Steam does.

What no contract covers:

- That `generate_auth_code`, `generate_confirmation_key` and `get_offset_from_server_time` ask the system for the time. Each is one line,
  which passes that time and its arguments to a function that has a contract. A contract about the clock would need one from every
  function that calls them.
- What the errors say.
- That Steam accepts the codes. The alphabet and the formats are the original's.

### What is proved of `steam_machine_id`

`specs/Lib.antt` says what a machine ID, its message and its text are, on top of `digest`'s contracts for SHA-1 and hexadecimal.

- **Hashes:** `from_account_name` gives the SHA-1 of `SteamUser Hash BB3 NAME`, and the same for `FF2` and `3B3`, for every name.
  `custom_format` gives the SHA-1 of each of the three texts.
- **The message:** for any three hashes, `to_message` and both conversions to `Vec<u8>` give one `MessageObject` in Valve's binary
  form of KeyValues, with the hashes in uppercase hexadecimal under their names.
- **The text:** `Display` writes `BB3.`, `FF2.` and `3B3.`, each before its hash, with a colon between them.
- **No panics:** no public function panics, and all but `random` are proved to end. The check for a null byte inside a text stays, but
  it never fails here, since neither the digits nor the fixed names have one.

`lemmas/Examples.antt` computes the three hashes that the original's own test expects from `specs/`, and proves that every message has
155 bytes.

What no contract covers:

- What `random` gives. It hashes 20 bytes of `/dev/urandom` for each value, and a test checks that two of them differ.
- That Steam accepts the message. Its layout is the original's.

### What is proved of `nice_colors`

`specs/` says what each function gives, in exact fractions where floats are used, and the contracts say how far off the floats may be.
Rounding to a whole number is off by up to 1/2 itself. The bounds below are what is added to that.

- **Hexadecimal and numbers:** writing `#RRGGBB` and `0xRRGGBB`, and reading RGB, RGBA, RRGGBB and RRGGBBAA in either case, for every
  text. Any other text is refused.
- **Names:** the 148 names of CSS Color Module Level 4, in any case, each to its color and back. Where two names have one color, the
  first is given.
- **Reading `rgb()`, `rgba()`, `hsl()` and `hsla()`:** `specs/Text.antt` says which texts are colors, and every other text is refused.
  Whole numbers are read exactly.
- **Darkening and blending:** each value is within 1/1024 of the exact one, for any amount.
- **HSL to RGB:** within 1/64, as CSS Color Module Level 3 defines it. RGB to HSL gives a hue, a saturation and a lightness that this
  definition takes back to within 1/16 of each value.
- **There and back:** a color turned into HSL and back is the same one, for all 16,777,216. So is one that is written in hexadecimal or
  as `rgb()` and read, or turned into a number and back.
- **Lightening, saturating, desaturating and turning the hue:** within 1/60 of what the exact change gives, for amounts up to 1,048,576, and within
  1/64 for turns of up to 32,768 degrees.
- **Writing `rgb()`, `rgba()`, `hsl()` and `hsla()`:** the text is the one that `specs/Lib.antt` defines. Hues are rounded to whole
  degrees, and percentages to three places.
- **Comparing:** the order of colors is a lawful total order that agrees with `==`, and so does the hash.
- **No panics:** none of these panics or runs forever.

What no contract covers, so that only tests back it:

- Changing a color by an amount that is infinite, isn't a number or is above those limits, except in `darken` and `blend`.
- That the text of `rgba()` is read back as the same color and alpha. The text of `hsl()` and `hsla()` needn't be: its hue is a whole
  number of degrees.
- What the errors say.

`specs/Text.antt` follows the original where CSS is stricter: commas and spaces are the same, `0.5` counts as `50%`, and a whole alpha
from 2 to 255 is out of 255.

### What can't be proved, and what isn't

Some things lie outside of the code, so no proof about the code can show them:

- **The game's data:** that the names, numbers and colors are the ones that the game uses. The proofs show that the tables fit together, and
  `check_game.rs` compares them with the game's files.
- **Steam's side:** that Steam accepts the login codes, the confirmation keys and the machine IDs. The proofs show that they are what RFC 6238,
  RFC 2104, FIPS 180-4 and the original's own formats define.
- **The system:** what the clock says, and that `/dev/urandom` is random.
- **Limits of floats:** a decimal price has no exact answer once the amounts are too large for a float. So those contracts name a limit.

Others could have a contract, but it would only repeat the code, or Rattle's library says too little to rest it on:

- What an error says, and the position in it.
- A `{}` with a width or with decimal places. The library's contract for writing covers a plain `{}` alone.
- `iter`, `iter_mut`, `retain`, `extend` and `collect` of the sets, which take or give a function or an iterator of the caller's.
- `==` between `Currencies` and `FloatCurrencies`, which is a conversion that has a contract and then an `==` that has one.

## What was changed

- **Bugs:** [BUGS.md](BUGS.md) lists the ones fixed. Some of the fixes change results.
- **No JSON:** Rattle has no `serde`.
- **`tf2_price`:** Reading and writing text, and turning keys into weapons, are split into more functions, so that each has its contract.
  `Price` is new.
- **`tf2_enum`:** `TryFromIntAttributeValue` has a method `try_from_integer`, and no longer asks for `TryFrom<u32>`. Rust derives
  that from `From<u32>`, and Rattle doesn't. `Wear::in_game` is new, and `whole_number` is public. The traits have a few members that only contracts use. The sets change their slots
  directly, not through an iterator.
- **`nice_colors`:** Reading text and the HSL conversions are split into more functions, so that each has its contract. RGB to HSL
  compares bytes, not floats, which gives the same results for all 16,777,216 colors.
- **`tf2_sku`:** Reading a code is split into more functions, so that each has its contract. The enums' numbers are read in
  `src/numbers.rt`. `SKU` has a field `tradable`, for the `untradable` in TF2Autobot's codes, which the original drops. `in_order` is new.
- **`steam_totp`:** The code is in `src/generate.rt`, and what depends on the clock is split from what asks for the time, so that it has
  a contract.
- **`steam_machine_id`:** `random` returns a `Result`, since the system can fail to give random bytes. The type is in
  `src/machine_id.rt`, so that it has contracts, and `from_account_name` asks for the name's text once, not three times.
- **Dependencies:** `op_ex`, `repr_enum` and `digest` from [rattle-extras](https://github.com/joekiller/rattle-extras) stand in
  for `auto_ops`, `strum`, `num_enum`, `sha-1`, `sha1_smol`, `hmac` and `base64`.

Julia Rose's web clients aren't here, since Rattle has no HTTP or JSON library to build them on.

## Building

Rattle has no releases, so first build its compiler, as [its README](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source)
says. Then put three folders side by side, with these names:

    rattle/           # the checkout of Rattle, with its compiler built
    rattle-extras/    # https://github.com/joekiller/rattle-extras
    rattle-tf2/       # this repository

In this one, run:

    bazel test //...    # proves every crate and runs its tests
    ./check.sh          # tests the ports, tf2_schema and tf2_item with stable Rust, without contracts, and proves nothing
    ./check.sh GAME     # also compares the tables of tf2_enum with the game's files, where GAME is its folder `tf`

## Licenses

Each port keeps Julia Rose's MIT license, in its `LICENSE`. `tf2_metal`, `tf2_schema` and `tf2_item` are under the MIT license in their own.
