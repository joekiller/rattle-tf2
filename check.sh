#!/bin/bash
# Builds the six ports, tf2_schema and tf2_item, and the crates of rattle-extras under them, and runs their unit and doc tests with stable rustc,
# without Cargo or any crate from outside. This says nothing about Rattle, nor about contracts, which Rust can't read.
# With the game's folder `tf`, as in `./check.sh ~/tf`, it also compares the tables of tf2_enum with the game's files,
# and checks what the proofs of tf2_item ask of them.
set -euo pipefail
ports=$(cd "$(dirname "$0")" && pwd)
extras=$(cd "$ports/../rattle-extras" && pwd)
game=${1:+$(cd "$1" && pwd)}
cd "$(mktemp -d)"

# rust FOLDER CRATE: prints the crate's root as stable Rust reads it. A crate with contracts is copied without them first: each
# clause is a line of its own, so this drops those lines, but keeps the `;` that ends a trait's method. Rust's own `Hash` takes the place
# of Rattle's native one, since unlike the other native traits it is not in Rust's prelude. Then it gives `.rt` files the
# name that Rust looks for.
rust() {
  if ! compgen -G "$1/$2/src/*.rt" > /dev/null; then echo "$1/$2/src/lib.rs"; return; fi
  mkdir -p "without_contracts/$2"
  cp -r "$1/$2/src" "without_contracts/$2/"
  local file
  for file in "without_contracts/$2"/src/*.rt; do
    sed -E -e 's/^ *(requires|ensures|panics_only_if|total_if)( [a-z_]+)? \{.*\};$/;/' -e 's/^use std::lang::rust::native::.*Hash.*;$/use std::hash::Hash;/' -e '/^ *((requires|ensures|panics_only_if|total_if|ghost)( [a-z_]+)?( =|:)? \{.*\}[;,]?|#!?\[(total|never_panics|dialect\(Rust\))\]|use std::lang::rust::native::.*;)$/d' \
      "$file" > "${file%.rt}.rs"
    rm "$file"
  done
  echo "without_contracts/$2/src/lib.rs"
}

# check FOLDER CRATE [DEPENDENCY..]
check() {
  local crate=$2 root dependency externs=()
  root=$(rust "$1" "$2")
  shift 2
  for dependency; do externs+=(--extern "$dependency"); done
  echo "== $crate"
  rustc --edition 2024 -L . --crate-type rlib --crate-name "$crate" "$root" "${externs[@]}"
  rustc --edition 2024 -L . -C debug-assertions --test --crate-name "$crate" "$root" "${externs[@]}" -o "$crate.tests"
  "./$crate.tests" --quiet | grep '^test result'
  rustdoc --edition 2024 -L . --test --crate-name "$crate" "$root" "${externs[@]}" --extern "$crate" | grep '^test result'
}

check "$extras" op_ex
check "$extras" repr_enum
check "$extras" digest
check "$extras" keyvalues
check "$ports" nice_colors
check "$ports" tf2_price op_ex
check "$ports" tf2_enum repr_enum
check "$ports" tf2_sku repr_enum tf2_enum
check "$ports" steam_totp digest
check "$ports" steam_machine_id digest
check "$ports" tf2_schema keyvalues
check "$ports" tf2_item keyvalues tf2_enum tf2_schema tf2_sku

if [ -n "$game" ]; then
  echo "== check_game"
  rustc -O --edition 2024 -L . "$ports/check_game.rs" --extern keyvalues --extern tf2_schema --extern tf2_enum --extern tf2_item
  ./check_game "$game"
fi
