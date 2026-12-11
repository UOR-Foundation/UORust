#!/usr/bin/env bash
# Never dispatch bootstrap speculatively. The exact parent supplies the selector.
set -euo pipefail
base=$1
head=$2
ref=$3
: "${GITHUB_REPOSITORY:?GITHUB_REPOSITORY is required}"
[[ $base =~ ^[0-9a-f]{40}$ && $head =~ ^[0-9a-f]{40}$ ]] || exit 2
[[ $(git rev-parse "$head^1" 2>/dev/null) == "$base" ]] || exit 2
policy=$(mktemp)
trap 'rm -f "$policy"' EXIT
if ! git show "$base:scripts/ci/change_impact.py" > "$policy"; then
  echo "bootstrap: trusted selection unavailable; not dispatched" >&2
  exit 2
fi
if ! result=$(python3 -I "$policy" --repo "$PWD" --base "$base" --head "$head" --bootstrap-selection); then
  echo "bootstrap: selection failed; not dispatched" >&2
  exit 2
fi
if [[ $(jq -er '.route' <<<"$result") != native ]]; then
  echo "bootstrap: no positive native necessity; not dispatched" >&2
  exit 2
fi
# Existing main consumers require a full receipt only when a version is
# genuinely unreleased or new cadence growth warrants a release proposal.
if [[ $ref == main ]]; then
  purpose=$(python3 -I "$policy" --repo "$PWD" --base "$base" --head "$head" --bootstrap-main-purpose) || exit 2
  reason=$(jq -er '.purpose' <<<"$purpose") || exit 2
  case "$reason" in
    release|cadence) ;;
    *) echo "bootstrap: no new release or cadence necessity; not dispatched" >&2; exit 2 ;;
  esac
  version=$(jq -er '.version' <<<"$purpose") || exit 2
  [[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || exit 2
  tags=$(git ls-remote "https://github.com/$GITHUB_REPOSITORY.git" "refs/tags/v$version") || exit 2
  if [[ $reason == release && -n $tags || $reason == cadence && -z $tags ]]; then
    echo "bootstrap: release/cadence tag state does not justify this allocation" >&2
    exit 2
  fi
fi
# An exact revision already being verified must not be dispatched again.
if ! runs=$(gh api "repos/$GITHUB_REPOSITORY/actions/workflows/bootstrap.yml/runs?head_sha=$head&per_page=100"); then
  echo "bootstrap: existing-run evidence unavailable; not dispatched" >&2
  exit 2
fi
if ! jq -e '.total_count == (.workflow_runs | length)' <<<"$runs" >/dev/null; then
  echo "bootstrap: incomplete run evidence; not dispatched" >&2
  exit 2
fi
if jq -e --arg sha "$head" --arg ref "$ref" 'any(.workflow_runs[]; .head_sha == $sha and .head_branch == $ref and (.status != "completed" or .conclusion == "success"))' <<<"$runs" >/dev/null; then
  echo "bootstrap: an exact-revision run exists; not dispatched" >&2
  exit 2
fi
remote=$(git ls-remote "https://github.com/$GITHUB_REPOSITORY.git" "refs/heads/$ref" | awk -v r="refs/heads/$ref" '$2 == r {print $1}')
[[ $remote == "$head" ]] || { echo "bootstrap: ref moved; not dispatched" >&2; exit 2; }
gh workflow run bootstrap.yml --repo "$GITHUB_REPOSITORY" --ref "$ref" -f "base_sha=$base" -f "expected_sha=$head" -f "necessity=$(jq -cr '{reason,native_inputs,components,base_sha,head_sha}' <<<"$result")"
