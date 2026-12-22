# rattle-tf2

Ports of [Julia Rose's](https://github.com/juliarose) Rust crates for Team Fortress 2 to
[Rattle](https://github.com/anthropics/rattle), with some bugs fixed. The designs, the APIs and most of the code are Julia Rose's.
The ports are written in Rattle's Rust dialect, so stable Rust builds them too, once the contracts are taken out.

| Crate | Port of | At commit | Unit tests from the original | New tests |
|---|---|---|---|---|
| `tf2_price` | [tf2-price](https://github.com/juliarose/tf2-price) 0.14.0 | 7693be4 | 90 of 102 | 12 |
| `tf2_enum` | [tf2-enum](https://github.com/juliarose/tf2-enum) 0.14.0 | cb02a71 | 58 of 76 | 8 |
| `tf2_sku` | [tf2-sku](https://github.com/juliarose/tf2-sku) 0.7.0 | fdf3c22 | 14 of 17 | 1 |
| `nice_colors` | [nice-colors](https://github.com/juliarose/nice-colors) 0.1.0 | 5b104d4 | 24 of 26 | 6 |
| `steam_totp` | [another-steam-totp](https://github.com/juliarose/another-steam-totp) 0.4.2 | a50b3ef | 6 of 6 | 2 |
| `steam_machine_id` | [steam-machine-id](https://github.com/juliarose/steam-machine-id) 0.2.0 | faeacd5 | 10 of 10 | 1 |

The tests left out need `serde_json`.

`tf2_metal` isn't a port. It splits a value into keys and weapons, and rounds it to a refined. `tf2_price` does the same sums in
code of its own.

## What is checked

| Crate | Never undefined behavior | Right answers |
|---|---|---|
| `tf2_price` | Proved | Proved for the arithmetic, as listed below. The rest is tested. |
| `tf2_metal` | Proved | Proved |
| The other five | Proved | Tested |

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
  either side of 0.
- **No panics:** the functions named here never panic or run forever. For the operators and the order, Rattle's traits leave no place
  to say that. `/` with 0 panics, as it does on numbers.

What no contract covers, so that only tests back it:

- Reading and writing text, such as "2 keys, 23.44 ref".
- `FloatCurrencies`, the conversions between it and `Currencies`, and `*` and `/` with a decimal.
- `checked_get_weapons_from_metal_float`.
- The macro `ref_to_weps!`.

The order goes by keys and then weapons, as in the original. It knows no key price, so it doesn't say which of two is worth more.

## What was changed

- **Bugs:** [BUGS.md](BUGS.md) lists the ones fixed. Some of the fixes change results.
- **No JSON:** Rattle has no `serde`.
- **`tf2_enum`:** `TryFromIntAttributeValue` has a method `try_from_integer`, and no longer asks for `TryFrom<u32>`. Rust derives
  that from `From<u32>`, and Rattle doesn't.
- **`steam_machine_id`:** `random` returns a `Result`, since the system can fail to give random bytes.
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
    ./check.sh          # tests the six ports with stable Rust, without contracts, and proves nothing

## Licenses

Each port keeps Julia Rose's MIT license, in its `LICENSE`. `tf2_metal` is under the MIT license in its own.
