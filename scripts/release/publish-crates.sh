# C50: publish only new versions; an existing version is not ownership evidence.
set -euo pipefail
if [[ -z ${CARGO_REGISTRY_TOKEN:-} ]]; then
  echo '::error title=crates.io refused::Missing registry credential; no crate was published.' >&2
  exit 1
fi
: "${REPOSITORY:?}" "${TAG:?}" "${EXPECTED_TAG_OBJECT:?}" "${RUNNER_TEMP:?}" "${GITHUB_STEP_SUMMARY:?}"
rustup show active-toolchain || rustup toolchain install
cargo metadata --locked --no-deps --format-version 1 >"$RUNNER_TEMP/metadata.json"
python3 -I scripts/release/crates.py <"$RUNNER_TEMP/metadata.json" >"$RUNNER_TEMP/order"
mapfile -t crates <"$RUNNER_TEMP/order"
if [[ ${#crates[@]} != 2 || ${crates[0]} != uorust-certified || ${crates[1]} != uorust ]]; then
  echo '::error title=crates.io refused::Unexpected publication scope or dependency order.' >&2
  exit 1
fi
version_of() {
  python3 -I -c 'import json, sys; print(next(p["version"] for p in json.load(open(sys.argv[1]))["packages"] if p["name"] == sys.argv[2]))' "$RUNNER_TEMP/metadata.json" "$1"
}
status_of() {
  curl --silent --show-error --max-time 30 --output "$RUNNER_TEMP/registry.json" --write-out '%{http_code}' \
    -A 'UOR-Foundation/UORust release workflow' "https://crates.io/api/v1/crates/$1/$2"
}
require_absent() {
  local status
  status=$(status_of "$1" "$2") || { echo "registry lookup failed: $1 $2" >&2; return 1; }
  if [[ $status != 404 ]]; then
    echo "registry publication refused: $1 $2 returned HTTP $status; expected absent version, not an ownership claim" >&2
    return 1
  fi
}
# Check every version before publishing anything. A partial release or an
# existing version requires an authorized recovery decision, not a green skip.
for crate in "${crates[@]}"; do
  require_absent "$crate" "$(version_of "$crate")"
done
for crate in "${crates[@]}"; do
  version=$(version_of "$crate")
  require_absent "$crate" "$version"
  python3 -I scripts/release/qualify_tag.py --repo "$REPOSITORY" --tag "$TAG" --expected-tag-object "$EXPECTED_TAG_OBJECT"
  cargo publish --locked -p "$crate"
  status=$(status_of "$crate" "$version")
  [[ $status == 200 ]] || { echo "registry readback failed: $crate $version HTTP $status" >&2; exit 1; }
  python3 -I -c 'import json, sys; v=json.load(open(sys.argv[1]))["version"]; sys.exit(0 if v["crate"] == sys.argv[2] and v["num"] == sys.argv[3] and v["yanked"] is False else 1)' "$RUNNER_TEMP/registry.json" "$crate" "$version"
  echo "- published and read back $crate $version" >>"$GITHUB_STEP_SUMMARY"
done
