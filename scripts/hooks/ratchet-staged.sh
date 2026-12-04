#!/usr/bin/env bash
# The ratchet before a commit, on what is staged: the index's register and
# certified manifest against HEAD's (`just ratchet-staged`, and the
# pre-commit hook). CI's `ratchet` decides on registers generated from both
# commits. Arguments go to cargo (a lane's `--config` flags).
# usage: scripts/hooks/ratchet-staged.sh [CARGO_ARG...]
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"
out=target/ratchet-staged
# Emptied first, so a manifest an earlier run wrote is never read as this one's.
rm -rf "$out" && mkdir -p "$out"
git show :frontier.toml >"$out/head.toml"
git show HEAD:frontier.toml >"$out/base.toml"
# An absent manifest stays absent, and `certify ratchet` refuses it by name.
if git cat-file -e :crates/certified/manifest.toml 2>/dev/null; then
  git show :crates/certified/manifest.toml >"$out/head-manifest.toml"
fi
if git cat-file -e HEAD:crates/certified/manifest.toml 2>/dev/null; then
  git show HEAD:crates/certified/manifest.toml >"$out/base-manifest.toml"
fi
# UE-18's owner-authorized exceptions: the index's inventory, held to the
# index's committed register (an entry it lacks is owed to the generate only
# when its source line declares it) and to HEAD's inventory, leaves the
# functions it lists out of both registers (scripts/ci/ratchet_exceptions.py).
git show :model/ratchet-exceptions.toml >"$out/exceptions.toml" 2>/dev/null || rm -f "$out/exceptions.toml"
base_exceptions=()
if git show HEAD:model/ratchet-exceptions.toml >"$out/base-exceptions.toml" 2>/dev/null; then
  base_exceptions=(--base-exceptions "$out/base-exceptions.toml")
fi
python3 -I scripts/ci/ratchet_exceptions.py ue-18 --register "$out/head.toml" --manifest "$out/head-manifest.toml" \
  --base-register "$out/base.toml" --base-manifest "$out/base-manifest.toml" --exceptions "$out/exceptions.toml" \
  "${base_exceptions[@]}" --committed "$root" --out "$out/ue-18"
cargo run -q --locked -p uorust "$@" -- certify ratchet --register "$out/ue-18/head.toml" --manifest "$out/head-manifest.toml" \
  --base-register "$out/ue-18/base.toml" --base-manifest "$out/base-manifest.toml"
