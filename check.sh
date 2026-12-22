#!/bin/bash
# Builds the six ports, and the crates of rattle-extras under them, and runs their unit and doc tests with stable rustc,
# without Cargo or any crate from outside. This says nothing about Rattle.
set -euo pipefail
ports=$(cd "$(dirname "$0")" && pwd)
extras=$(cd "$ports/../rattle-extras" && pwd)
cd "$(mktemp -d)"

# check FOLDER CRATE [DEPENDENCY..]
check() {
  local crate=$2 root=$1/$2/src/lib.rs dependency externs=()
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
check "$ports" nice_colors
check "$ports" tf2_price op_ex
check "$ports" tf2_enum repr_enum
check "$ports" tf2_sku repr_enum tf2_enum
check "$ports" steam_totp digest
check "$ports" steam_machine_id digest
