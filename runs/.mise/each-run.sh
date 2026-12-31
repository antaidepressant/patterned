#!/usr/bin/env bash
# Runs the checks, the tests or `cargo clean` of each run, e.g. `each-run.sh
# check`, for the tasks check/runs, clean/runs and test/runs of mise.toml at the
# root. It leaves out gen0, whose sessions are never committed.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

failed=()

# Runs cargo with the arguments $2... in the run folder $1, in the sandbox of
# the run. CI has no sandbox: its runner exists only for one job and holds no
# secret.
run_cargo() {
  local dir="$1"
  shift
  if [ -n "${CI:-}" ]; then
    (cd "$dir" && cargo "$@")
  else
    in_sandbox "$dir" "$runs/claude-genN-profile.json" cargo "$@"
  fi || failed+=("$dir (cargo $1)")
}

for manifest in "$runs"/gen[1-9]*/*/run*/Cargo.toml; do
  dir="${manifest%/Cargo.toml}"
  echo "== $dir"
  case "${1:-}" in
    check)
      # Without its own config, a run gets the defaults: rustfmt also looks in
      # the parent folders, and the sandbox denies the rustfmt.toml at the root.
      config="$dir/rustfmt.toml"
      if [ ! -f "$config" ]; then config=/dev/null; fi
      run_cargo "$dir" fmt --all --check -- --config-path "$config"
      run_cargo "$dir" clippy --workspace --all-targets --locked -- -D warnings
      ;;
    # The Cargo caches in run<M>.sandbox/ stay.
    clean) run_cargo "$dir" clean ;;
    # No `cargo run`: it calls the live API, so CI would fail when the API is down.
    test) run_cargo "$dir" test --workspace --locked --quiet ;;
    *) echo "not check, clean or test: ${1:-}" >&2; exit 1 ;;
  esac
done

if [ "${#failed[@]}" -ne 0 ]; then
  printf 'failed: %s\n' "${failed[@]}"
  exit 1
fi
