#!/usr/bin/env bash
# #66: a push the remote refuses fails visibly, and generate never repeats
# its writers on the head that refused them, while a main that really moved
# keeps its recovery. Runs this checkout's scripts/ci/push.sh and
# scripts/ci/generate-loop.sh against a temporary bare remote (the GitHub URL
# rewritten to it), with a fake `gh` and stub writers on PATH; no network.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
command -v git >/dev/null || { echo "test-push: git is missing" >&2; exit 1; }
unset GIT_DIR GIT_INDEX_FILE GIT_WORK_TREE GIT_PREFIX GITHUB_STEP_SUMMARY
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL="$WORK/gitconfig"
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.invalid
export GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.invalid
export GITHUB_REPOSITORY=example/repo GH_TOKEN=fixture-token
git config --file "$GIT_CONFIG_GLOBAL" "url.file://$WORK/origin.git.insteadOf" "https://github.com/example/repo.git"
git config --file "$GIT_CONFIG_GLOBAL" init.defaultBranch main
mkdir -p "$WORK/bin"
cat >"$WORK/bin/gh" <<'SH'
#!/usr/bin/env bash
printf '%s\n' "$*" >>"$GH_LOG"
SH
chmod +x "$WORK/bin/gh"
export PATH="$WORK/bin:$PATH" GH_LOG="$WORK/gh.log"
fail() { echo "FAIL: $*" >&2; exit 1; }
passed=0
origin="$WORK/origin.git"
remote_main() { git --git-dir="$origin" rev-parse -q --verify refs/heads/main || true; }

# A pre-receive hook that refuses as a protected branch does (GH013) and
# counts each push it saw.
refuse() {
  cat >"$origin/hooks/pre-receive" <<SH
#!/bin/sh
echo x >>"$WORK/received"
echo "remote: error: GH013: Repository rule violations found for refs/heads/main." >&2
exit 1
SH
  chmod +x "$origin/hooks/pre-receive"
  : >"$WORK/received"
}
# A hook that, once, lets another writer land a commit touching $1 and then
# refuses the push in flight: main really moved under it.
race() {
  cat >"$origin/hooks/pre-receive" <<SH
#!/bin/sh
echo x >>"$WORK/received"
if [ -f "$WORK/race-once" ]; then
  rm "$WORK/race-once"
  ( unset GIT_DIR GIT_QUARANTINE_PATH GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES
    cd "$WORK/other" && git pull -q --rebase origin main && mkdir -p "\$(dirname "$1")" &&
    echo moved >>"$1" && git add -A && git commit -q -m other && git push -q origin HEAD:main ) >&2 || exit 1
  exit 1
fi
exit 0
SH
  chmod +x "$origin/hooks/pre-receive"
  : >"$WORK/received"
  touch "$WORK/race-once"
}
accept() { rm -f "$origin/hooks/pre-receive" "$WORK/race-once"; : >"$WORK/received"; }

# A fresh remote whose main holds this checkout's push.sh and generate-loop.sh
# and stubs of the writers generate-loop.sh runs; $WORK/repo is a clone.
setup() {
  rm -rf "$origin" "$WORK/seed" "$WORK/repo" "$WORK/other"
  git init -q --bare "$origin"
  git init -q "$WORK/seed"
  mkdir -p "$WORK/seed/scripts/ci" "$WORK/seed/scripts/experience" \
    "$WORK/seed/crates/uorust/tests/fixtures/mir-path" "$WORK/seed/out" "$WORK/seed/.github/workflows"
  cp -p "$ROOT/scripts/ci/push.sh" "$ROOT/scripts/ci/generate-loop.sh" "$WORK/seed/scripts/ci/"
  printf '#!/usr/bin/env bash\necho run >>"%s/writer.log"\ndate +%%s%%N >out/gen.txt\n' "$WORK" >"$WORK/seed/scripts/ci/sdk.sh"
  chmod +x "$WORK/seed/scripts/ci/sdk.sh"
  : >"$WORK/seed/scripts/experience/authority.py"
  : >"$WORK/seed/scripts/experience/experience.py"
  echo base >"$WORK/seed/out/gen.txt"
  echo ci >"$WORK/seed/.github/workflows/ci.yml"
  : >"$WORK/seed/lift-verdicts.toml"
  : >"$WORK/seed/crates/uorust/tests/fixtures/mir-path/lift-verdicts.toml"
  mkdir -p "$WORK/seed/brand" && : >"$WORK/seed/brand/keep"
  git -C "$WORK/seed" add -A
  git -C "$WORK/seed" commit -q -m base
  git -C "$WORK/seed" push -q "$origin" HEAD:refs/heads/main
  git clone -q "$origin" "$WORK/repo"
  git clone -q "$origin" "$WORK/other"
  : >"$GH_LOG"; : >"$WORK/writer.log"; accept
}
write() { echo "$1" >"$WORK/repo/out/gen.txt"; }
push() { (cd "$WORK/repo" && scripts/ci/push.sh "Regenerate" "out" generate.yml); }
count() { wc -l <"$1" | tr -d ' '; }

# 1. A change lands on main and its workflow is dispatched.
setup; write one
out=$(push 2>&1) || fail "1: a clean push exited non-zero: $out"
[ "$(remote_main)" = "$(git -C "$WORK/repo" rev-parse HEAD)" ] || fail "1: main is not the commit"
grep -q "workflow run generate.yml" "$GH_LOG" || fail "1: generate.yml was not dispatched"
passed=$((passed + 1))

# 2. Nothing changed: nothing is pushed and the run succeeds.
setup; main0=$(remote_main)
out=$(push 2>&1) || fail "2: a no-op exited non-zero"
grep -q "^push: nothing changed" <<<"$out" || fail "2: no nothing-changed message"
[ "$(remote_main)" = "$main0" ] && [ ! -s "$GH_LOG" ] || fail "2: something was pushed or dispatched"
passed=$((passed + 1))

# 3-6. A refused push onto an unchanged main exits 4 with an error, in every
# mode, after one refusal: never 0, never MOVED_EXIT's 3, never a dispatch.
for mode in "" 1 any "1 INPUTS=out MOVED_EXIT=3"; do
  setup; refuse; main0=$(remote_main); write "refused $mode"
  status=0
  out=$(cd "$WORK/repo" && env ${mode:+REBASE=$mode} scripts/ci/push.sh "Regenerate" "out" generate.yml 2>&1) || status=$?
  [ "$status" = 4 ] || fail "refused (REBASE=$mode): exit $status, expected 4: $out"
  grep -q "::error::push: the remote refused" <<<"$out" || fail "refused (REBASE=$mode): no error annotation"
  [ "$(remote_main)" = "$main0" ] || fail "refused (REBASE=$mode): main moved"
  [ "$(count "$WORK/received")" = 1 ] || fail "refused (REBASE=$mode): pushed $(count "$WORK/received") times"
  [ ! -s "$GH_LOG" ] || fail "refused (REBASE=$mode): a workflow was dispatched"
  passed=$((passed + 1))
done

# 7. Main moved before the push: nothing is pushed, the newer run regenerates.
setup; (cd "$WORK/other" && echo x >>notes && git add notes && git commit -q -m other && git push -q origin HEAD:main)
moved=$(remote_main); write stale
out=$(push 2>&1) || fail "7: a superseded push exited non-zero"
grep -q "^push: main moved from" <<<"$out" || fail "7: no moved message"
[ "$(remote_main)" = "$moved" ] && [ ! -s "$GH_LOG" ] || fail "7: a stale commit was pushed or dispatched"
passed=$((passed + 1))

# 8. Main moved while pushing (no rebase): superseded, exit 0, nothing pushed.
setup; race notes; write racing
out=$(push 2>&1) || fail "8: a raced push exited non-zero: $out"
grep -q "^push: main moved while pushing" <<<"$out" || fail "8: no moved-while-pushing message"
[ "$(git --git-dir="$origin" log -1 --format=%s main)" = other ] || fail "8: the race's commit is not main"
passed=$((passed + 1))

# 9. With REBASE=1, a race in workflow files only is rebased over and lands.
setup; race .github/workflows/ci.yml; write rebased
out=$(cd "$WORK/repo" && REBASE=1 scripts/ci/push.sh "Regenerate" "out" generate.yml 2>&1) || fail "9: exit non-zero: $out"
[ "$(git --git-dir="$origin" log -1 --format=%s main)" = Regenerate ] || fail "9: the commit did not land"
[ "$(git --git-dir="$origin" log -1 --format=%s main~1)" = other ] || fail "9: not rebased onto the race"
# The refused push, the racing writer's, and the rebased retry.
[ "$(count "$WORK/received")" = 3 ] || fail "9: expected three pushes, saw $(count "$WORK/received")"
passed=$((passed + 1))

# 10. A remote without main is a failure, never a superseded push.
setup; write orphan; git --git-dir="$origin" update-ref -d refs/heads/main
status=0; out=$(push 2>&1) || status=$?
[ "$status" = 4 ] || fail "10: exit $status without a remote main"
grep -q "has no main" <<<"$out" || fail "10: no missing-main message"
passed=$((passed + 1))

# 11. generate-loop: a refusal ends the job with 4 after the writers ran once.
setup; refuse
# A short budget, so a loop that repeats the writers fails here, not hangs.
status=0; out=$(cd "$WORK/repo" && GENERATE_BUDGET=5 scripts/ci/generate-loop.sh "Regenerate" "out" generate.yml 2>&1) || status=$?
[ "$status" = 4 ] || fail "11: generate-loop exit $status after a refusal: $out"
[ "$(count "$WORK/writer.log")" = 1 ] || fail "11: the writers ran $(count "$WORK/writer.log") times on a refused head"
[ "$(count "$WORK/received")" = 1 ] || fail "11: pushed $(count "$WORK/received") times"
passed=$((passed + 1))

# 12. generate-loop: a main that really moved is regenerated on and lands.
setup; race notes
out=$(cd "$WORK/repo" && scripts/ci/generate-loop.sh "Regenerate" "out" generate.yml 2>&1) || fail "12: exit non-zero: $out"
[ "$(count "$WORK/writer.log")" = 2 ] || fail "12: the writers ran $(count "$WORK/writer.log") times, expected 2"
[ "$(git --git-dir="$origin" log -1 --format=%s main)" = Regenerate ] || fail "12: the regeneration did not land"
[ "$(git --git-dir="$origin" log -1 --format=%s main~1)" = other ] || fail "12: not computed on the moved main"
passed=$((passed + 1))

echo "$passed isolated shell scenarios passed"
