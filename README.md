# rattle-tf2

Ports of [Julia Rose's](https://github.com/juliarose) Rust crates for Team Fortress 2 to
[Rattle](https://github.com/anthropics/rattle), with some bugs fixed. The designs, the APIs and most of the code are Julia Rose's.
The ports are written in Rattle's Rust dialect, so stable Rust builds them too.

| Crate | Port of | At commit | Unit tests from the original | New tests |
|---|---|---|---|---|
| `tf2_price` | [tf2-price](https://github.com/juliarose/tf2-price) 0.14.0 | 7693be4 | 90 of 102 | 11 |
| `tf2_enum` | [tf2-enum](https://github.com/juliarose/tf2-enum) 0.14.0 | cb02a71 | 58 of 76 | 8 |
| `tf2_sku` | [tf2-sku](https://github.com/juliarose/tf2-sku) 0.7.0 | fdf3c22 | 14 of 17 | 1 |
| `nice_colors` | [nice-colors](https://github.com/juliarose/nice-colors) 0.1.0 | 5b104d4 | 24 of 26 | 6 |
| `steam_totp` | [another-steam-totp](https://github.com/juliarose/another-steam-totp) 0.4.2 | a50b3ef | 6 of 6 | 2 |
| `steam_machine_id` | [steam-machine-id](https://github.com/juliarose/steam-machine-id) 0.2.0 | faeacd5 | 10 of 10 | 1 |

The tests left out need `serde_json`.

`tf2_metal` isn't a port. It splits a value into keys and weapons, and rounds it to a refined. `tf2_price` does the same sums in
code of its own.

## What is checked

- **The six ports are proved safe, and their answers are only tested.** Rattle proved that no input leads to undefined behavior,
  such as a read out of bounds. They may still panic, or be wrong. The tests above are what backs their answers. The ports also
  gave the same results as the originals on about 1.5 million random inputs, apart from the bugs fixed.
- **`tf2_metal` is proved correct.** It has contracts, and Rattle proved that the code meets them for every input.

`bazel test //...` checks this, apart from the comparison, with Rattle's compiler at commit 3237c14.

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
    ./check.sh          # tests the six ports with stable Rust, and proves nothing

## Licenses

Each port keeps Julia Rose's MIT license, in its `LICENSE`. `tf2_metal` is under the MIT license in its own.
