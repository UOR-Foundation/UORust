#!/usr/bin/env bash
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
SOURCE="$ROOT/scripts/ci/land-register.sh"
# Fail when the real script loses exact child-status propagation.
grep -Fq 'exit "$census_status"' "$SOURCE" || { echo "missing nonzero census status propagation" >&2; exit 1; }
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/bin" "$WORK/scripts/ci" "$WORK/scripts/mir" "$WORK/crates/uorust/demo"
cat >"$WORK/bin/git" <<'SH'
#!/usr/bin/env bash
if [[ ${1:-} == rev-parse && ${2:-} == HEAD ]]; then echo aaaaaaaa; exit 0; fi
if [[ ${1:-} == checkout ]]; then exit 0; fi
printf 'unexpected git %s\n' "$*" >&2; exit 61
SH
cat >"$WORK/bin/python3" <<'SH'
#!/usr/bin/env bash
if [[ "${3:-}" == mir-key ]]; then
  counter=0; [[ ! -e .key-counter ]] || read -r counter < .key-counter
  counter=$((counter+1)); echo "$counter" > .key-counter
  # KEY_MOVED=2: the refreshed lookup itself fails (a prerequisite failure).
  if [[ ${KEY_MOVED:-0} == 2 && $counter -gt 1 ]]; then echo 'mir-key: no ledger' >&2; exit 42; fi
  if [[ ${KEY_MOVED:-0} == 1 && $counter -gt 1 ]]; then echo NEW; else echo OLD; fi
  exit 0
fi
# RECORD_EXIT: the refreshed ledger record fails (#22), recording nothing.
if [[ "${3:-}" == record ]]; then
  if [[ ${RECORD_EXIT:-0} != 0 ]]; then echo 'ledger: record refused' >&2; exit "$RECORD_EXIT"; fi
  echo "${4:-}" >> .recorded; exit 0
fi
echo "unexpected python3 $*" >&2; exit 62
SH
cat >"$WORK/scripts/ci/push.sh" <<'SH'
#!/usr/bin/env bash
counter=0; [[ ! -e .push-counter ]] || read -r counter < .push-counter
counter=$((counter+1)); echo "$counter" >.push-counter
if [[ $counter == 1 ]]; then exit 3; else exit "${PUSH_EXIT:-0}"; fi
SH
cat >"$WORK/scripts/ci/sdk.sh" <<'SH'
#!/usr/bin/env bash
printf 'sdk invoked\n' >> .sdk-log
exit "${SDK_EXIT:-0}"
SH
chmod +x "$WORK/bin"/* "$WORK/scripts/ci/"*.sh
printf 'channel = "1.97.1"\n' >"$WORK/rust-toolchain.toml"
printf 'sample = 1\n' >"$WORK/crates/uorust/demo/a.toml"
pass=0
case_test(){
  local name=$1 script=$2 sdk_exit=$3 key_moved=$4 expected=$5 deadline=$6 push_exit=${7:-0} said=${8:-none} record_exit=${9:-0}
  rm -rf "$WORK/target"; rm -f "$WORK/.key-counter" "$WORK/.push-counter" "$WORK/.recorded" "$WORK/.sdk-log"
  cp "$SOURCE" "$WORK/scripts/ci/land-register.sh"
  if [[ $script == original ]]; then
    sed -i 's/exit "\$census_status"/exit 0/' "$WORK/scripts/ci/land-register.sh"
  fi
  if [[ $script == original-key ]]; then
    # The pre-#22 lookup, a command substitution inside the comparison.
    python3 -I - "$WORK/scripts/ci/land-register.sh" <<'PY'
import re, sys
p = sys.argv[1]; s = open(p).read()
s, n = re.subn(r'  key_status=0\n.*?  if \[\[ \$current_key != "\$key" \]\]; then\n',
               '  if [[ $(python3 -I scripts/mir/ledger.py mir-key) != "$key" ]]; then\n', s, flags=re.S)
assert n == 1, "plant site not found"
open(p, "w").write(s)
PY
  fi
  if [[ $script == original-ledger ]]; then
    # The pre-correction bare record call: set -e propagates its status but
    # states no outcome.
    python3 -I - "$WORK/scripts/ci/land-register.sh" <<'PY'
import re, sys
p = sys.argv[1]; s = open(p).read()
s, n = re.subn(r'  ledger_status=0\n.*?\n  fi\n(  took=)',
               r'  python3 -I scripts/mir/ledger.py record "$register" target/shards\n\1', s, flags=re.S)
assert n == 1, "plant site not found"
open(p, "w").write(s)
PY
  fi
  chmod +x "$WORK/scripts/ci/land-register.sh"
  local status=0 output=""
  : >"$WORK/summary"
  output=$(cd "$WORK" && PATH="$WORK/bin:$PATH" SDK_EXIT="$sdk_exit" KEY_MOVED="$key_moved" PUSH_EXIT="$push_exit" RECORD_EXIT="$record_exit" \
    GITHUB_STEP_SUMMARY="$WORK/summary" GITHUB_RUN_ID=77 GITHUB_RUN_ATTEMPT=2 \
    bash scripts/ci/land-register.sh demo "$deadline" 2>&1) || status=$?
  if [[ $status != "$expected" ]]; then
    printf 'FAIL %-34s expected exit %s; got %s; output=%s\n' "$name" "$expected" "$status" "$output"
    exit 1
  fi
  if [[ $key_moved == 2 ]]; then
    [[ ! -e "$WORK/.sdk-log" ]] || { echo 'FAIL ran census after a failed key lookup'; exit 1; }
    [[ ! -e "$WORK/.recorded" ]] || { echo 'FAIL recorded after a failed key lookup'; exit 1; }
  fi
  if [[ $expected == 42 ]]; then
    [[ ! -e "$WORK/.recorded" ]] || { echo 'FAIL recorded a refused census'; exit 1; }
    [[ $output == *'failed with exit 42'* ]] || { echo 'FAIL missing intended error'; exit 1; }
  elif [[ $key_moved != 0 || $deadline == 0 ]]; then
    [[ ! -e "$WORK/.sdk-log" ]] || { echo 'FAIL ran census after deferral'; exit 1; }
  elif [[ $record_exit != 0 ]]; then
    [[ ! -e "$WORK/.recorded" ]] || { echo 'FAIL recorded after a refused record'; exit 1; }
    [[ $(cat "$WORK/.push-counter") == 1 ]] || { echo 'FAIL pushed after a failed ledger record'; exit 1; }
    [[ $script != repaired || $output == *'refreshed ledger record on aaaaaaaa failed with exit 43'* ]] ||
      { echo 'FAIL missing ledger record diagnostic'; exit 1; }
  elif [[ $sdk_exit == 0 ]]; then
    [[ -e "$WORK/.recorded" ]] || { echo 'FAIL did not retain a valid census'; exit 1; }
  fi
  # #22: the outcome land-register.sh states itself, exactly one, or none
  # where push.sh (stubbed here) states it.
  local lines
  lines=$(grep -c '^::notice title=uor-delivery-outcome::' <<<"$output" || true)
  if [[ $said == none ]]; then
    [[ $lines == 0 ]] || { printf 'FAIL %s stated %s outcomes, expected none\n' "$name" "$lines"; exit 1; }
    ! grep -q '^delivery outcome (producer claim): ' "$WORK/summary" ||
      { printf 'FAIL %s summarized an outcome, expected none\n' "$name"; exit 1; }
  else
    # CI-06: land-register.sh's record, exactly, and its summary line.
    [[ $lines == 1 && $output == *'::notice title=uor-delivery-outcome::{"outcome":"'"$said"'","crate":"demo","measured":"aaaaaaaa","head":"aaaaaaaa","key":"OLD","run":"77","attempt":"2","claim":"producer"}'* ]] ||
      { printf 'FAIL %s did not state %s as the modeled record: %s\n' "$name" "$said" "$output"; exit 1; }
    grep -qx "delivery outcome (producer claim): $said" "$WORK/summary" ||
      { printf 'FAIL %s step summary does not state %s\n' "$name" "$said"; exit 1; }
  fi
  pass=$((pass+1))
  printf 'PASS %-34s exit %s\n' "$name" "$status"
}
case_test 'negative control: old failure swallowed' original 42 0 0 9999999999 0 FAILED
case_test 'new failure propagates exact status' repaired 42 0 42 9999999999 0 FAILED
case_test 'new positive census records' repaired 0 0 0 9999999999
case_test 'new moved key remains benign deferral' repaired 0 1 0 9999999999 0 DEFERRED_STALE_KEY
case_test 'new deadline remains benign deferral' repaired 0 0 0 0 0 DEFERRED_DEADLINE
# #22: a failed refreshed key lookup is a prerequisite failure, never a deferral.
case_test 'negative control: key failure as deferral' original-key 0 2 0 9999999999 0 DEFERRED_STALE_KEY
case_test 'failed key lookup fails, exact status' repaired 0 2 42 9999999999 0 FAILED
# #66: a push refused after the census (push.sh's 4) fails the job.
case_test 'refused push after census fails' repaired 0 0 4 9999999999 4
# #22: a failed refreshed ledger record after a good census fails, stated as
# modeled FAILED, its exact status kept, and nothing pushed again.
case_test 'negative control: ledger failure unstated' original-ledger 0 0 43 9999999999 0 none 43
case_test 'failed ledger record fails, exact status' repaired 0 0 43 9999999999 0 FAILED 43
printf '%s isolated shell scenarios passed\n' "$pass"
