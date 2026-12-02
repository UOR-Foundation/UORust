#!/usr/bin/env bash
# #66: a push the remote refuses fails visibly, even when main moves at the
# same moment, and generate never repeats its writers on a refusal; a main
# that really moved (git's own non-fast-forward rejection) keeps its
# recovery. Runs this checkout's scripts/ci/push.sh and
# scripts/ci/generate-loop.sh against a temporary bare remote (the GitHub URL
# rewritten to it), with a fake `gh`, a `git` wrapper that can land another
# writer's commit just before a push, and stub writers; no network.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
REALGIT=$(command -v git) || { echo "test-push: git is missing" >&2; exit 1; }
unset GIT_DIR GIT_INDEX_FILE GIT_WORK_TREE GIT_PREFIX GITHUB_STEP_SUMMARY
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL="$WORK/gitconfig"
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.invalid
export GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.invalid
export GITHUB_REPOSITORY=example/repo GH_TOKEN=fixture-token WORK REALGIT
git config --file "$GIT_CONFIG_GLOBAL" "url.file://$WORK/origin.git.insteadOf" "https://github.com/example/repo.git"
git config --file "$GIT_CONFIG_GLOBAL" "url.file://$WORK/gone.git.insteadOf" "https://github.com/example/gone.git"
git config --file "$GIT_CONFIG_GLOBAL" init.defaultBranch main
mkdir -p "$WORK/bin"
cat >"$WORK/bin/gh" <<'SH'
#!/usr/bin/env bash
printf '%s\n' "$*" >>"$GH_LOG"
SH
# land FILE: another writer commits a line to FILE on main.
cat >"$WORK/bin/land" <<'SH'
#!/usr/bin/env bash
set -e
unset GIT_DIR GIT_QUARANTINE_PATH GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES
cd "$WORK/other"
"$REALGIT" pull -q --rebase origin main
mkdir -p "$(dirname "$1")"
echo moved >>"$1"
"$REALGIT" add -A
"$REALGIT" commit -q -m other
touch "$WORK/landing"
"$REALGIT" push -q origin HEAD:main
rm -f "$WORK/landing"
SH
# Armed by $WORK/race-before (a file to land), the next push first lets
# another writer land: git then rejects it as behind, a genuine race. Armed
# by $WORK/fail-after, the next push lands and then reports failure.
cat >"$WORK/bin/git" <<'SH'
#!/usr/bin/env bash
for arg in "$@"; do
  [[ $arg == push ]] || continue
  if [[ -f $WORK/race-repeat ]]; then
    remaining=$(<"$WORK/race-repeat")
    if (( remaining > 0 )); then
      printf '%s\n' "$((remaining - 1))" >"$WORK/race-repeat"
      land notes >&2 || exit 1
      printf 'race\n' >>"$WORK/race.log"
    fi
  elif [[ -f $WORK/race-before ]]; then
    file=$(<"$WORK/race-before"); rm "$WORK/race-before"; land "$file" >&2
  elif [[ -f $WORK/fail-after ]]; then
    rm "$WORK/fail-after"; "$REALGIT" "$@" >/dev/null 2>&1; exit 1
  fi
  break
done
exec "$REALGIT" "$@"
SH
chmod +x "$WORK/bin/"*
export PATH="$WORK/bin:$PATH" GH_LOG="$WORK/gh.log"
fail() { echo "FAIL: $*" >&2; exit 1; }
passed=0
origin="$WORK/origin.git"
remote_main() { git --git-dir="$origin" rev-parse -q --verify refs/heads/main || true; }
subject_at() { git --git-dir="$origin" log -1 --format=%s "$1"; }

# A pre-receive hook that refuses as a protected branch does (GH013) and
# counts each push it refused. With a file argument, another writer lands a
# commit to that file during each refusal: main moves while the push is
# refused, which must still read as a refusal.
refuse() {
  cat >"$origin/hooks/pre-receive" <<SH
#!/bin/sh
[ -f "$WORK/landing" ] && exit 0
echo x >>"$WORK/received"
${1:+land "$1" >&2 || exit 1}
echo "remote: error: GH013: Repository rule violations found for refs/heads/main." >&2
exit 1
SH
  chmod +x "$origin/hooks/pre-receive"
}
race() { printf '%s\n' "$1" >"$WORK/race-before"; }
# Once, another writer lands a commit to FILE while the server holds the push
# (in pre-receive) and the hook accepts: the server's own ref update then
# fails, `[remote rejected] (failed to update ref)`, a race lost on the server.
lock_race() {
  printf '%s\n' "$1" >"$WORK/lock-once"
  cat >"$origin/hooks/pre-receive" <<SH
#!/bin/sh
[ -f "$WORK/landing" ] && exit 0
if [ -f "$WORK/lock-once" ]; then
  file=\$(cat "$WORK/lock-once"); rm "$WORK/lock-once"; land "\$file" >&2 || exit 1
fi
exit 0
SH
  chmod +x "$origin/hooks/pre-receive"
}

# A fresh remote whose main holds this checkout's push.sh and generate-loop.sh
# and stubs of the writers generate-loop.sh runs; $WORK/repo is a clone.
setup() {
  rm -rf "$origin" "$WORK/seed" "$WORK/repo" "$WORK/other"
  rm -f "$WORK/race-before" "$WORK/fail-after" "$WORK/landing" "$WORK/lock-once" "$WORK/race-repeat" "$WORK/race.log"
  git init -q --bare "$origin"
  git init -q "$WORK/seed"
  mkdir -p "$WORK/seed/scripts/ci" "$WORK/seed/scripts/experience" "$WORK/seed/brand" \
    "$WORK/seed/crates/uorust/tests/fixtures/mir-path" "$WORK/seed/out" "$WORK/seed/.github/workflows"
  cp -p "$ROOT/scripts/ci/push.sh" "$ROOT/scripts/ci/generate-loop.sh" "$WORK/seed/scripts/ci/"
  printf '#!/usr/bin/env bash\necho run >>"%s/writer.log"\ndate +%%s%%N >out/gen.txt\n' "$WORK" >"$WORK/seed/scripts/ci/sdk.sh"
  chmod +x "$WORK/seed/scripts/ci/sdk.sh"
  : >"$WORK/seed/scripts/experience/authority.py"
  : >"$WORK/seed/scripts/experience/experience.py"
  echo base >"$WORK/seed/out/gen.txt"
  echo ci >"$WORK/seed/.github/workflows/ci.yml"
  : >"$WORK/seed/brand/keep"
  : >"$WORK/seed/lift-verdicts.toml"
  : >"$WORK/seed/crates/uorust/tests/fixtures/mir-path/lift-verdicts.toml"
  git -C "$WORK/seed" add -A
  git -C "$WORK/seed" commit -q -m base
  git -C "$WORK/seed" push -q "$origin" HEAD:refs/heads/main
  git clone -q "$origin" "$WORK/repo"
  git clone -q "$origin" "$WORK/other"
  : >"$GH_LOG"; : >"$WORK/writer.log"; : >"$WORK/received"
}
write() { echo "$1" >"$WORK/repo/out/gen.txt"; }
# run [VAR=value ...]: push.sh in the clone; sets out and status.
run() {
  status=0
  : >"$WORK/summary"
  out=$(cd "$WORK/repo" && env GITHUB_STEP_SUMMARY="$WORK/summary" "$@" scripts/ci/push.sh "Regenerate" "out" generate.yml 2>&1) || status=$?
}
loop() {
  status=0
  : >"$WORK/summary"
  # A short budget, so a loop that repeats the writers fails here, not hangs.
  out=$(cd "$WORK/repo" && GITHUB_STEP_SUMMARY="$WORK/summary" GENERATE_BUDGET=5 scripts/ci/generate-loop.sh "Regenerate" "out" generate.yml 2>&1) || status=$?
}
count() { wc -l <"$1" | tr -d ' '; }
expect() { [ "$status" = "$1" ] || fail "$2: exit $status, expected $1: $out"; }
modes=("" "REBASE=1" "REBASE=any" "REBASE=1 INPUTS=out MOVED_EXIT=3")
# outcome_is TYPE LABEL: the run states exactly one delivery outcome, TYPE
# (#22); with TYPE "none", it states none (a caller's MOVED_EXIT retry).
outcome_is() {
  local lines
  lines=$(grep -c '^::notice title=uor-delivery-outcome::' <<<"$out" || true)
  if [ "$1" = none ]; then
    [ "$lines" = 0 ] || fail "$2: stated $lines outcomes, expected none: $out"
    ! grep -q '^delivery outcome (producer claim): ' "$WORK/summary" 2>/dev/null ||
      fail "$2: summarized an outcome, expected none"
  else
    [ "$lines" = 1 ] || fail "$2: stated $lines outcomes, expected one: $out"
    # CI-06: push.sh's record, its fields in order, and its summary line.
    grep -qE "^::notice title=uor-delivery-outcome::\\{\"outcome\":\"$1\",\"subject\":\"([^\"\\\\]|\\\\.)*\",\"base\":\"[0-9a-f]{40}\",\"head\":\"[0-9a-f]{40}\",\"remote\":\"([^\"\\\\]|\\\\.)*\",\"run\":\"([^\"\\\\]|\\\\.)*\",\"attempt\":\"([^\"\\\\]|\\\\.)*\",\"claim\":\"producer\"\\}$" <<<"$out" ||
      fail "$2: the record is not push.sh's modeled CI-06 record: $out"
    grep -qx "delivery outcome (producer claim): $1" "$WORK/summary" ||
      fail "$2: the step summary does not state $1: $(cat "$WORK/summary" 2>/dev/null)"
    grep -q "^::notice title=uor-delivery-outcome::{\"outcome\":\"$1\"," <<<"$out" || fail "$2: outcome is not $1: $out"
    grep -q '"claim":"producer"}$' <<<"$out" || fail "$2: outcome is not marked a producer claim"
    grep -qx "code = \"$1\"" "$OUTCOMES" || fail "$2: outcome $1 is not modeled in model/ci-delivery-outcomes.toml (CI-06)"
  fi
}
# The modeled outcomes (CI-06), and the codes a script states: every
# `outcome CODE` call in push.sh and land-register.sh.
OUTCOMES="$ROOT/model/ci-delivery-outcomes.toml"
modeled() { sed -n 's/^code = "\([A-Z_]*\)"$/\1/p' "$1" | sort -u; }
stated() { grep -ohE '(^|[^[:alnum:]_])outcome [A-Z][A-Z_]+' "$@" | sed -E 's/.*outcome //' | sort -u; }

# 1. A change lands on main and its workflow is dispatched.
setup; write one; run
expect 0 1
outcome_is LANDED 1
[ "$(remote_main)" = "$(git -C "$WORK/repo" rev-parse HEAD)" ] || fail "1: main is not the commit"
grep -q "workflow run generate.yml" "$GH_LOG" || fail "1: generate.yml was not dispatched"
passed=$((passed + 1))

# 2. Nothing changed: nothing is pushed and the run succeeds.
setup; main0=$(remote_main); run
expect 0 2
outcome_is NO_CHANGE 2
grep -q "^push: nothing changed" <<<"$out" || fail "2: no nothing-changed message"
[ "$(remote_main)" = "$main0" ] && [ ! -s "$GH_LOG" ] || fail "2: something was pushed or dispatched"
passed=$((passed + 1))

# 3-6. A refused push onto an unchanged main exits 4 with an error in every
# mode after one refusal: never 0, never MOVED_EXIT's 3, never a dispatch.
for mode in "${modes[@]}"; do
  setup; refuse; main0=$(remote_main); write "refused $mode"
  # shellcheck disable=SC2086
  run $mode
  expect 4 "refused ($mode)"
outcome_is REFUSED "refused ($mode)"
  grep -q "::error::push: the push of .* failed without losing a race" <<<"$out" || fail "refused ($mode): no error annotation"
  [ "$(remote_main)" = "$main0" ] || fail "refused ($mode): main moved"
  [ "$(count "$WORK/received")" = 1 ] || fail "refused ($mode): refused $(count "$WORK/received") times"
  [ ! -s "$GH_LOG" ] || fail "refused ($mode): a workflow was dispatched"
  passed=$((passed + 1))
done

# 7-10. A refusal while another writer moves main (in workflow files, which
# every mode would rebase over) is still a refusal: exit 4 after one push.
for mode in "${modes[@]}"; do
  setup; refuse .github/workflows/ci.yml; write "refused while moving $mode"
  # shellcheck disable=SC2086
  run $mode
  expect 4 "refused while moving ($mode)"
outcome_is REFUSED "refused while moving ($mode)"
  [ "$(count "$WORK/received")" = 1 ] || fail "refused while moving ($mode): refused $(count "$WORK/received") times"
  [ "$(subject_at main)" = other ] && [ ! -s "$GH_LOG" ] || fail "refused while moving ($mode): landed or dispatched"
  passed=$((passed + 1))
done

# 11. Main moved before the push: nothing is pushed, the newer run regenerates.
setup; land notes; moved=$(remote_main); write stale; run
expect 0 11
outcome_is DEFERRED_MOVED 11
grep -q "^push: main moved from" <<<"$out" || fail "11: no moved message"
[ "$(remote_main)" = "$moved" ] && [ ! -s "$GH_LOG" ] || fail "11: a stale commit was pushed or dispatched"
passed=$((passed + 1))

# 12. Main moved between the read and the push (no rebase): git rejects it as
# behind; superseded, exit 0, nothing pushed.
setup; race notes; write racing; run
expect 0 12
outcome_is DEFERRED_MOVED 12
grep -q "^push: main moved while pushing" <<<"$out" || fail "12: no moved-while-pushing message"
[ "$(subject_at main)" = other ] && [ ! -s "$GH_LOG" ] || fail "12: landed or dispatched"
passed=$((passed + 1))

# 13. With REBASE=1, a race in workflow files only is rebased over and lands.
setup; race .github/workflows/ci.yml; write rebased; run REBASE=1
expect 0 13
outcome_is LANDED 13
[ "$(subject_at main)" = Regenerate ] && [ "$(subject_at main~1)" = other ] || fail "13: not rebased onto the race and landed"
passed=$((passed + 1))

# 14. With REBASE=any, a race over any commit is rebased over and lands.
setup; race notes; write any; run REBASE=any
expect 0 14
outcome_is LANDED 14
[ "$(subject_at main)" = Regenerate ] && [ "$(subject_at main~1)" = other ] || fail "14: not rebased onto the race and landed"
passed=$((passed + 1))

# 15. A move under INPUTS asks the caller to retake its census: MOVED_EXIT.
setup; land out/other.txt; write census; run REBASE=1 INPUTS=out MOVED_EXIT=3
expect 3 15
outcome_is none 15
[ "$(subject_at main)" = other ] || fail "15: a stale census landed"
passed=$((passed + 1))

# 16. A rebase that conflicts pushes nothing and leaves it to the next run.
setup; land out/gen.txt; write conflict; run REBASE=any
expect 0 16
outcome_is DEFERRED_CONFLICT 16
grep -q "^push: the rebase onto main conflicts" <<<"$out" || fail "16: no conflict message"
[ "$(subject_at main)" = other ] || fail "16: something landed"
passed=$((passed + 1))

# 17. A refusal after a successful rebase compares against the new base.
setup; land .github/workflows/ci.yml; refuse; write rebased-refused; run REBASE=1
expect 4 17
outcome_is REFUSED 17
grep -q "rebased onto" <<<"$out" || fail "17: did not rebase first"
[ "$(subject_at main)" = other ] || fail "17: something landed"
passed=$((passed + 1))

# 18. A push that lands but reports failure is landed: dispatched, exit 0.
setup; touch "$WORK/fail-after"; write flaky; run
expect 0 18
outcome_is LANDED 18
[ "$(remote_main)" = "$(git -C "$WORK/repo" rev-parse HEAD)" ] || fail "18: did not land"
grep -q "workflow run generate.yml" "$GH_LOG" || fail "18: a landed commit was not dispatched"
passed=$((passed + 1))

# 19. A remote without main, or that cannot be read, is a failure, never a
# superseded push.
setup; write orphan; git --git-dir="$origin" update-ref -d refs/heads/main; run
expect 4 "19 (no main)"
outcome_is REFUSED "19 (no main)"
grep -q "has no main" <<<"$out" || fail "19: no missing-main message"
setup; write unreadable; run GITHUB_REPOSITORY=example/gone
expect 4 "19 (unreadable)"
outcome_is REFUSED "19 (unreadable)"
grep -q "cannot be read" <<<"$out" || fail "19: no unreadable-main message"
passed=$((passed + 1))

# 23. A race lost on the server (no rebase) is superseded, exit 0.
setup; lock_race notes; write server-race; run
expect 0 23
outcome_is DEFERRED_MOVED 23
grep -q "failed to update ref" <<<"$out" || fail "23: not a server-side race"
grep -q "^push: main moved while pushing" <<<"$out" || fail "23: not read as superseded"
[ "$(subject_at main)" = other ] && [ ! -s "$GH_LOG" ] || fail "23: landed or dispatched"
passed=$((passed + 1))

# 24. With REBASE=1, a race lost on the server in workflow files is rebased
# over and lands.
setup; lock_race .github/workflows/ci.yml; write server-rebase; run REBASE=1
expect 0 24
outcome_is LANDED 24
[ "$(subject_at main)" = Regenerate ] && [ "$(subject_at main~1)" = other ] || fail "24: not rebased onto the race and landed"
passed=$((passed + 1))

# 20. generate-loop: a refusal ends the job with 4 after the writers ran once,
# with push.sh's report shown.
setup; refuse; loop
expect 4 20
[ "$(count "$WORK/writer.log")" = 1 ] || fail "20: the writers ran $(count "$WORK/writer.log") times on a refused head"
grep -q "\[remote rejected\]" <<<"$out" || fail "20: push.sh's report is not shown"
passed=$((passed + 1))

# 21. generate-loop: a refusal while main moves is still a refusal.
setup; refuse notes; loop
expect 4 21
[ "$(count "$WORK/writer.log")" = 1 ] || fail "21: the writers ran $(count "$WORK/writer.log") times"
[ "$(count "$WORK/received")" = 1 ] || fail "21: refused $(count "$WORK/received") times"
passed=$((passed + 1))

# 22. generate-loop: a main that really moved is regenerated on and lands.
setup; race notes; loop
expect 0 22
[ "$(count "$WORK/writer.log")" = 2 ] || fail "22: the writers ran $(count "$WORK/writer.log") times, expected 2"
[ "$(subject_at main)" = Regenerate ] && [ "$(subject_at main~1)" = other ] || fail "22: not computed on the moved main"
passed=$((passed + 1))

# 25. A subject is the caller's text: escaped, it cannot end the outcome's
# line or start another workflow command (#22).
setup; write injected
status=0
out=$(cd "$WORK/repo" && : >"$WORK/summary" && GITHUB_STEP_SUMMARY="$WORK/summary" scripts/ci/push.sh $'Regen%0A::error::forged\n::warning::x "q"' "out" generate.yml 2>&1) || status=$?
expect 0 25
outcome_is LANDED 25
! grep -q '^::error::forged' <<<"$out" && ! grep -q '^::warning::x' <<<"$out" || fail "25: the subject started a workflow command"
grep -q 'Regen%250A::error::forged' <<<"$out" || fail "25: the subject's percent sign is not escaped"
passed=$((passed + 1))

# 26. CI-06: the outcomes the scripts state are exactly the modeled ones, both
# ways, and the parity check refuses a script stating an unmodeled code and a
# modeled code no script states.
scripts=("$ROOT/scripts/ci/push.sh" "$ROOT/scripts/ci/land-register.sh")
grep -q '^schema = "uor/ci-delivery-outcomes/1"$' "$OUTCOMES" || fail "26: the outcome register's schema"
[ -n "$(modeled "$OUTCOMES")" ] || fail "26: the outcome register is empty"
[ "$(stated "${scripts[@]}")" = "$(modeled "$OUTCOMES")" ] || fail "26: stated outcomes $(stated "${scripts[@]}" | tr '\n' ' ')differ from modeled $(modeled "$OUTCOMES" | tr '\n' ' ')"
cp "${scripts[0]}" "$WORK/planted.sh"; echo 'outcome UNMODELED' >>"$WORK/planted.sh"
[ "$(stated "$WORK/planted.sh" "${scripts[1]}")" != "$(modeled "$OUTCOMES")" ] || fail "26: an unmodeled stated outcome passes"
{ cat "$OUTCOMES"; printf '\n[[outcome]]\ncode = "UNSTATED"\nkind = "deferred"\nmessage = "planted"\n'; } >"$WORK/planted.toml"
[ "$(stated "${scripts[@]}")" != "$(modeled "$WORK/planted.toml")" ] || fail "26: a modeled outcome no script states passes"
passed=$((passed + 1))

# 27. Five consecutive real non-fast-forward races consume the retry
# budget. No sixth attempt, no local commit on main, no dispatch.
setup; main0=$(remote_main); write exhausted; printf '5\n' >"$WORK/race-repeat"
run REBASE=any
expect 0 27
outcome_is DEFERRED_RETRY_LIMIT 27
[ "$(count "$WORK/race.log")" = 5 ] || fail "27: expected exactly five races"
[ "$(git --git-dir="$origin" rev-list --count "$main0..main")" = 5 ] || fail "27: unexpected remote commit count"
[ "$(subject_at main)" = other ] || fail "27: writer landed despite exhaustion"
[ "$(git --git-dir="$origin" show main:out/gen.txt)" = base ] || fail "27: stale generated output landed"
[ "$(git -C "$WORK/repo" show HEAD:out/gen.txt)" = exhausted ] || fail "27: local output lost"
[ ! -s "$GH_LOG" ] || fail "27: deferred delivery dispatched a workflow"
passed=$((passed + 1))

# 28. Four races leave one attempt: the fifth push succeeds and dispatches
# once. This distinguishes the limit from a prematurely shortened budget.
setup; main0=$(remote_main); write recovered; printf '4\n' >"$WORK/race-repeat"
run REBASE=any
expect 0 28
outcome_is LANDED 28
[ "$(count "$WORK/race.log")" = 4 ] || fail "28: expected four races"
[ "$(git --git-dir="$origin" rev-list --count "$main0..main")" = 5 ] || fail "28: expected four races and one landing"
[ "$(remote_main)" = "$(git -C "$WORK/repo" rev-parse HEAD)" ] || fail "28: writer did not land"
[ "$(git --git-dir="$origin" show main:out/gen.txt)" = recovered ] || fail "28: generated output missing"
[ "$(count "$GH_LOG")" = 1 ] && grep -q 'workflow run generate.yml' "$GH_LOG" || fail "28: expected one dispatch"
passed=$((passed + 1))

# 29. A no-op at a stale census checkout is NOT a terminal no-op.
# The previous implementation exits 0 and emits NO_CHANGE here.
setup; land out/other.txt; moved=$(remote_main)
run REBASE=1 INPUTS=out MOVED_EXIT=3
expect 3 29
outcome_is none 29
[ "$(git -C "$WORK/repo" rev-parse upstream/main)" = "$moved" ] || fail "29: no refreshed head"
[ "$(remote_main)" = "$moved" ] && [ ! -s "$GH_LOG" ] || fail "29: unexpected landing or dispatch"
passed=$((passed + 1))

# 30. A current no-op census remains a no-op, without a push or dispatch.
setup; main0=$(remote_main)
run REBASE=1 INPUTS=out MOVED_EXIT=3
expect 0 30
outcome_is NO_CHANGE 30
[ "$(remote_main)" = "$main0" ] && [ ! -s "$GH_LOG" ] || fail "30: no-op wrote remotely"
passed=$((passed + 1))

# 31. An unreadable or absent main is a failed prerequisite even on a no-op.
setup; git --git-dir="$origin" update-ref -d refs/heads/main
run REBASE=1 INPUTS=out MOVED_EXIT=3
expect 4 31
outcome_is REFUSED 31
[ ! -s "$GH_LOG" ] || fail "31: dispatched with absent main"
passed=$((passed + 1))

echo "$passed isolated shell scenarios passed"

# CI-06: exercise the real census caller and delivery script together.
python3 -I "$ROOT/scripts/ci/test-census-delivery.py"
