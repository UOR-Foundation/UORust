#!/usr/bin/env bash
# Land a library's merged register on main while other commits keep moving
# it (UE-19):
#
#     scripts/ci/land-register.sh <crate> <deadline>
#
# The merge's register is a census of the commit its shards checked out,
# plus the verified columns (the bridge's stamps) measured there. When main
# has moved under one of the writers' inputs, push.sh refuses it: the
# census of a newer translator can differ, and a stale census on main is
# not this workspace's register. So the census, which is cheap, is taken
# again on main's new head, whole: translated, residue, embedded, blocked.
# The verified columns, which take the shards their hour, are carried onto
# it (`uorust carry`), each row's only while its κ, embedded term and
# translation's digest are those they were measured on, and marked with the
# commit they were measured at; every other translated row is pending. Then
# it is pushed again. Nothing lands when the census refuses (a translated
# row now residue), when the MIR's key moved (the dump is not the head's),
# or when main keeps moving until another census would outrun the job's
# deadline (seconds since the epoch), timed by the census before it: the
# next run regenerates.
set -euo pipefail
crate=$1
deadline=$2
register="crates/uorust/$crate"
measured=$(git rev-parse HEAD)
key=$(python3 -I scripts/mir/ledger.py mir-key)
# The typed outcome of a landing push.sh did not state (#22): the same
# producer claim as push.sh's, never authenticated evidence, beside an exit
# status it does not change. Every value is a fixed word, a commit, a crate
# name or a key, so none can end the annotation's line.
outcome() {
  echo "::notice title=uor-delivery-outcome::{\"outcome\":\"$1\",\"crate\":\"$crate\",\"measured\":\"$measured\",\"head\":\"$(git rev-parse HEAD)\",\"key\":\"$key\",\"run\":\"${GITHUB_RUN_ID:-}\",\"attempt\":\"${GITHUB_RUN_ATTEMPT:-}\",\"claim\":\"producer\"}" >&2
  printf 'delivery outcome (producer claim): %s\n' "$1" >>"${GITHUB_STEP_SUMMARY:-/dev/null}"
}
rm -rf target/measured && mkdir -p target/measured && cp "$register"/*.toml target/measured/
push() {
  MOVED_EXIT=3 scripts/ci/push.sh "Regenerate the $crate register" "$register crates/uorust/ledger" generate.yml
}
took=0
for attempt in $(seq 1 1000000); do
  status=0
  push || status=$?
  if [[ $status != 3 ]]; then
    exit "$status"
  fi
  if (( $(date +%s) + took > deadline )); then
    echo "land: another census would outrun the job; the next run regenerates"
    outcome DEFERRED_DEADLINE
    exit 0
  fi
  started=$(date +%s)
  # push.sh fetched main's head into upstream/main.
  git checkout -q --detach upstream/main
  # A failed lookup is a prerequisite failure, not a moved key (#22): a
  # command substitution inside the comparison would read it as empty.
  key_status=0
  current_key=$(python3 -I scripts/mir/ledger.py mir-key) || key_status=$?
  if (( key_status != 0 )); then
    echo "land: refreshed MIR key lookup on $(git rev-parse HEAD) failed with exit $key_status; no acceptance can be claimed" >&2
    outcome FAILED
    exit "$key_status"
  fi
  if [[ $current_key != "$key" ]]; then
    echo "land: the MIR's key moved at $(git rev-parse HEAD); its own run regenerates"
    outcome DEFERRED_STALE_KEY
    exit 0
  fi
  echo "land: attempt $attempt takes the census again on $(git rev-parse HEAD)"
  channel=$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)
  library="target/rust-src-$channel/library"
  # The census against main's own register, which it refuses to regress;
  # the embedding's census stamps each row; the verified columns are
  # carried; an empty merge rewrites the summary over them.
  rm -rf target/embed-head target/no-shards && mkdir -p target/no-shards
  census_status=0
  scripts/ci/sdk.sh "cargo build --locked -p uorust && scripts/mir/dump-lib.sh $crate --modules >/dev/null && target/debug/uorust $crate --mir target/mir --library $library --register $register && target/debug/uorust embed --crate $crate --mir target/mir --library $library --out target/embed-head --register $register && target/debug/uorust carry --from target/measured --register $register --measured $measured && target/debug/uorust merge --crate $crate --shards target/no-shards --register $register" || census_status=$?
  if (( census_status != 0 )); then
    echo "land: refreshed census on $(git rev-parse HEAD) failed with exit $census_status; no acceptance can be claimed" >&2
    outcome FAILED
    exit "$census_status"
  fi
  # A failed record of the refreshed census is a failure, stated as one;
  # set -e alone would keep its status but state no outcome (#22). Nothing
  # it wrote is rolled back.
  ledger_status=0
  python3 -I scripts/mir/ledger.py record "$register" target/shards || ledger_status=$?
  if (( ledger_status != 0 )); then
    echo "land: refreshed ledger record on $(git rev-parse HEAD) failed with exit $ledger_status; no acceptance can be claimed" >&2
    outcome FAILED
    exit "$ledger_status"
  fi
  took=$(( $(date +%s) - started ))
done
