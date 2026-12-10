"""Render the MIR path's CI workloads from the engine model, or refuse drift.

app/src/Engine.lex.tex holds, as LexLean data the kernel decides about, every
choice the core, std and crates workflows make: each workload's file, its
daily slot, its concurrency group, the stages a run goes through with their
budgets and which one writes, the runner, the one secret, the actions and
the commits they are pinned to, the paths whose change starts a run, and how
long each artifact is kept. Its theorems decide the invariants (only
GITHUB_TOKEN is read, the slots are distinct and in range, every budget fits
GitHub's job cap, each workload has exactly one writing stage). This script
reads those definitions and writes the workflows from them; nothing here
chooses a value. With --check it writes nothing and fails when a committed
workflow is not what the model renders.

    python3 -I scripts/self-model/engine.py ROOT [--check]
"""
import re, sys

root = sys.argv[1]
check = "--check" in sys.argv[2:]
MODEL = f"{root}/app/src/Engine.lex.tex"


# ---------------------------------------------------------------- the model
def definitions(text):
    """name -> body text of every definition with no parameters."""
    out = {}
    for m in re.finditer(r"definition\{\s*name: (\w+),\s*parameters: \[\],\s*result: ", text):
        at = text.index("body: ", m.end()) + len("body: ")
        depth, i = 0, at
        while True:
            c = text[i]
            if c == '"':
                i = text.index('"', i + 1)
            elif c in "({":
                depth += 1
            elif c in ")}":
                depth -= 1
            if depth == 0 and (c in ")}" or text[i + 1] in ",\n"):
                break
            i += 1
        out[m.group(1)] = text[at:i + 1].strip()
    return out


TOKEN = re.compile(r'\s*("(?:[^"\\]|\\.)*"|\(|\)|\{|\}|:=|,|[^\s(){},]+)')


def parse(src):
    """A LexLean data term: a string, a Nat, a Bool, a list or a record."""
    toks = [t for t in TOKEN.findall(src)]
    pos = 0

    def term():
        nonlocal pos
        t = toks[pos]
        pos += 1
        if t.startswith('"'):
            return t[1:-1].replace('\\"', '"').replace("\\\\", "\\")
        if t.isdigit():
            return int(t)
        if t in ("true", "false"):
            return t == "true"
        assert t == "(", f"unexpected {t}"
        head = toks[pos]
        pos += 1
        if head == "nil":
            pos += 1  # the type
            v = []
        elif head == "cons":
            first = term()
            v = [first] + term()
        elif head == "prim" and toks[pos] == "append":
            # A list written as balanced appends (the linker's nesting bound).
            pos += 1
            v = term() + term()
            assert toks[pos] == ":", f"expected : at {toks[pos]}"
            pos += 1
            depth = 0
            while depth or toks[pos] != ")":
                depth += {"(": 1, ")": -1}.get(toks[pos], 0)
                pos += 1
        elif head == "record":
            pos += 1  # the structure
            assert toks[pos] == "{"
            pos += 1
            v = {}
            while toks[pos] != "}":
                k = toks[pos]
                assert toks[pos + 1] == ":="
                pos += 2
                v[k] = term()
                if toks[pos] == ",":
                    pos += 1
            pos += 1
        else:
            raise AssertionError(f"not data: {head}")
        assert toks[pos] == ")", f"expected ) at {toks[pos]}"
        pos += 1
        return v

    return term()


defs = definitions(open(MODEL, encoding="utf-8").read())
data = {k: parse(v) for k, v in defs.items()
        if k in ("runner", "secrets", "workloads", "stages", "writeScopes", "pushPaths", "actions", "retentions",
                 "proposalWorkloads", "ledgerFixture", "idleAttemptsFixture", "movedAttemptsFixture", "crateShards", "matrixCap")}

# The ledger's adapter (scripts/mir/ledger.py) applies Engine::staleModules;
# on the model's own fixtures it must answer what the model's theorems
# decide (anIdleTickRetriesNothing, aNewTranslatorRetriesEveryModule).
sys.path.insert(0, f"{root}/scripts/mir")
_argv, sys.argv = sys.argv, ["ledger.py", "--library"]
import ledger  # noqa: E402
sys.argv = _argv
def _attempts(name):
    return [(a["module"], a["translator"], a["toolchain"]) for a in data[name]]
for fixture, decided in [("idleAttemptsFixture", []), ("movedAttemptsFixture", ["bool", "char"])]:
    got = [a[0] for a in ledger.stale(_attempts(fixture), set(_attempts("ledgerFixture")))]
    assert got == decided, f"ledger.py's stale rule answers {got} on {fixture}; the model decides {decided}"
RUNNER = data["runner"]
USES = {a["name"]: f'{a["name"]}@{a["revision"]}' for a in data["actions"]}
KEEP = {r["artifact"]: r["days"] for r in data["retentions"]}
WRITES = data["writeScopes"]
PROPOSALS = data['proposalWorkloads']
assert set(PROPOSALS) == {'core', 'std', 'crates', 'release'}, 'unrecognized proposal workload scope'


def stage(workload, sid):
    rows = [s for s in data["stages"] if s["workload"] == workload and s["id"] == sid]
    assert len(rows) == 1, f"{workload}/{sid}: {len(rows)} stages"
    return rows[0]


def stage_ids(workload):
    return [s["id"] for s in data["stages"] if s["workload"] == workload]


def writer_permissions():
    return "".join(f"      {scope}: write\n" for scope in WRITES)


def checkout():
    return f"""      - name: Check out the exact event revision
        uses: {USES['actions/checkout']}
        with:
          fetch-depth: 0
          persist-credentials: false
"""


def triggers(w):
    out = "on:\n"
    if w["onPush"]:
        paths = data["pushPaths"] + [w["file"]]
        out += "  push:\n    branches: [main]\n    paths:\n" + "".join(f"      - '{p}'\n" for p in paths)
    out += f"  schedule:\n    - cron: '{w['cronMinute']} {w['cronHour']} * * *'\n"
    return out


HEADER = "# Rendered from app/src/Engine.lex.tex by scripts/self-model/engine.py; do not edit.\n"


# ---------------------------------------------------------------- core, std
def library(w):
    krate = w["id"]
    assert krate in PROPOSALS, "library producer scope not modeled"
    first, shard, merge = stage_ids(krate)
    return HEADER + f"""# Keeps the {krate} register current: every body of Rust's `{krate}`, at the
# rust-src of the pinned toolchain, translated by the MIR path and recorded
# by κ (crates/uorust/{krate}). The run is sharded by {krate}'s own top-level
# modules, read from library/{krate}/src by the first stage
# (scripts/mir/dump-lib.sh {krate} --modules), never listed here; the attempt
# ledger (scripts/mir/ledger.py, Engine::staleModules) keeps only the modules
# whose (module, translator κ, toolchain κ) it has not seen, so a tick with
# nothing new is idle and settles. The first stage dumps every module's MIR
# in one build; each shard keeps its module's dump as an artifact keyed by
# (toolchain κ, dump-script digest), which `just core-mir` fetches, translates
# its module with the uorust the first stage built, linked against every
# module's bodies as a whole census is (`--only`), and refuses a body the
# register records as translated that is now residue. The writing stage
# merges the shards' module files (`uorust merge`, the same monotonicity over
# the whole register), records the attempts, pushes the register and
# dispatches the generate workflow, so the Quality facet's cause queue
# follows.
name: {krate}

{triggers(w)}  workflow_dispatch:

permissions:
  contents: read

concurrency:
  group: {w['group']}
  cancel-in-progress: {'true' if w['cancel'] else 'false'}

env:
  CRATE: {krate}

jobs:
  {first}:
    name: build uorust and find {krate}'s stale modules
    runs-on: {RUNNER}
    timeout-minutes: {stage(krate, first)['budget']}
    outputs:
      modules: ${{{{ steps.modules.outputs.modules }}}}
    steps:
{checkout()}      - name: Build uorust and list the modules through the locked SDK
        shell: bash
        run: |
          # The SDK's shell sees none of this job's environment: the crate is
          # expanded here.
          scripts/ci/sdk.sh "cargo build --locked -p uorust && mkdir -p target/bin && cp target/debug/uorust target/bin/ && scripts/mir/dump-lib.sh $CRATE --modules >target/modules.json"
      - name: Keep the modules the ledger has not attempted
        id: modules
        shell: bash
        run: |
          stale=$(python3 -I scripts/mir/ledger.py stale "crates/uorust/$CRATE" target/modules.json)
          echo "modules=$stale" >>"$GITHUB_OUTPUT"
          echo "$CRATE: stale module shards $stale" >>"$GITHUB_STEP_SUMMARY"
      # Every module, in one build: a shard links its module against all of
      # them, so its rows are a whole census's.
      - name: Dump every module through the locked SDK
        if: ${{{{ steps.modules.outputs.modules != '[]' }}}}
        shell: bash
        run: scripts/ci/sdk.sh "scripts/mir/dump-lib.sh $CRATE target/mir"
      - name: Keep every module's MIR for the shards
        if: ${{{{ steps.modules.outputs.modules != '[]' }}}}
        uses: {USES['actions/upload-artifact']}
        with:
          name: ${{{{ env.CRATE }}}}-mir-all
          path: target/mir
          retention-days: {KEEP['uorust']}
      - name: Keep the built uorust for the shards
        uses: {USES['actions/upload-artifact']}
        with:
          name: uorust-${{{{ env.CRATE }}}}
          path: target/bin/uorust
          retention-days: {KEEP['uorust']}

  {shard}:
    name: translate ${{{{ matrix.module }}}}
    needs: {first}
    if: ${{{{ needs.{first}.outputs.modules != '[]' }}}}
    runs-on: {RUNNER}
    timeout-minutes: {stage(krate, shard)['budget']}
    strategy:
      fail-fast: false
      matrix:
        module: ${{{{ fromJSON(needs.{first}.outputs.modules) }}}}
    steps:
{checkout()}      # When the job must end, which the bridge's step finishes within.
      - name: Note the job's deadline
        shell: bash
        run: echo "DEADLINE=$(( $(date +%s) + {stage(krate, shard)['budget']} * 60 ))" >>"$GITHUB_ENV"
      - name: Fetch the built uorust
        uses: {USES['actions/download-artifact']}
        with:
          name: uorust-${{{{ env.CRATE }}}}
          path: target/bin
      - name: Fetch every module's MIR
        uses: {USES['actions/download-artifact']}
        with:
          name: ${{{{ env.CRATE }}}}-mir-all
          path: target/mir
      - name: Key the module's MIR
        id: dump
        shell: bash
        run: echo "key=$(python3 -I scripts/mir/ledger.py mir-key)" >>"$GITHUB_OUTPUT"
      # The dump is kept whether or not the translation refuses it: it is the
      # MIR `just core-mir` fetches, keyed by (toolchain κ, dump-script
      # digest), so a lane's census reads the bytes CI's reads.
      - name: Keep the module's MIR under its key
        uses: {USES['actions/upload-artifact']}
        with:
          name: ${{{{ env.CRATE }}}}-mir-${{{{ steps.dump.outputs.key }}}}-${{{{ matrix.module }}}}
          path: |
            target/mir/target.toml
            target/mir/layouts.json
            target/mir/${{{{ matrix.module }}}}
          retention-days: {KEEP['mir']}
      - name: Translate the module through the locked SDK
        shell: bash
        env:
          MODULE: ${{{{ matrix.module }}}}
        run: |
          chmod +x target/bin/uorust
          channel=$(sed -n 's/^channel = "\\(.*\\)"/\\1/p' rust-toolchain.toml)
          # The sources the declarations are read from: dump-lib.sh fetches
          # the pinned rust-src (hash-checked) before it lists the modules.
          scripts/ci/sdk.sh "scripts/mir/dump-lib.sh $CRATE --modules >/dev/null && target/bin/uorust $CRATE --mir target/mir --only '$MODULE' --library target/rust-src-$channel/library --register crates/uorust/$CRATE --lexlean target/shallow"
          mkdir -p target/shard
          cp "crates/uorust/$CRATE/$MODULE.toml" target/shard/
      # The deep embedding (UE-19): every body of the module as a value of
      # the MIR datatype, which `lexlean verify` elaborates with the
      # evaluator, and the differential check: the module's sampled
      # functions run by rustc's build of core (scripts/mir/harness.sh) and
      # by the evaluator on their embedded bodies, a theorem per case that
      # the two agree. A disagreement fails verify, naming the theorem,
      # which differential.toml maps to its body. The embedding stamps each
      # row of the module's register file with its own census by κ
      # (`--register`), so the merge's count is the evaluator's.
      - name: Embed the module and check the embedding through the locked SDK
        shell: bash
        env:
          MODULE: ${{{{ matrix.module }}}}
        run: |
          channel=$(sed -n 's/^channel = "\\(.*\\)"/\\1/p' rust-toolchain.toml)
          embed="target/bin/uorust embed --crate $CRATE --mir target/mir --only '$MODULE' --library target/rust-src-$channel/library --out target/embed --register target/shard --shallow target/shallow --bridge target/bridge"
          scripts/ci/sdk.sh "$embed --harness target/harness"
          if [ -d target/harness ]; then
            scripts/ci/sdk.sh "scripts/mir/harness.sh target/harness target/observed.txt && $embed --observed target/observed.txt"
          fi
          scripts/ci/sdk.sh "cd target/embed && lexlean lock && lexlean verify"
          sed -n '/^bodies/,/^$/p' target/embed/census.toml >>"$GITHUB_STEP_SUMMARY"
      # The bridge (UE-19): for each translated body whose signature it
      # encodes, the theorem that the evaluator, run on the embedded body,
      # returns the shallow translation's result for every input. Lean
      # verifies the project; each theorem it refutes is set aside as
      # pending, with the shape that stopped it, and the rest verify again.
      # Each translated row of the module's register file is stamped
      # `bridged` or `pending`, which the merge counts. Its Lean processes
      # share the runner's memory, and what it could not finish before the
      # job's deadline is pending, so the bridge cannot stop the shard.
      - name: Bridge the module's translations to the evaluator through the locked SDK
        shell: bash
        run: |
          scripts/ci/sdk.sh "target/bin/uorust bridge --project target/bridge --register target/shard --until $DEADLINE" | tee -a "$GITHUB_STEP_SUMMARY"
      - name: Keep the module's register file
        uses: {USES['actions/upload-artifact']}
        with:
          name: ${{{{ env.CRATE }}}}-register-${{{{ matrix.module }}}}
          path: target/shard
          retention-days: {KEEP['register']}

  {merge}:
    name: merge the {krate} register and produce a proposal
    needs: [{first}, {shard}]
    if: ${{{{ always() && needs.{first}.result == 'success' && needs.{first}.outputs.modules != '[]' }}}}
    runs-on: {RUNNER}
    timeout-minutes: {stage(krate, merge)['budget']}
    permissions:
      contents: read
      actions: read
    steps:
{checkout()}      # A partial set of shards writes no row: a shard that failed may
      # have left others translating against what it lacked, so the
      # register is merged and pushed only when every shard succeeded.
      - name: Refuse a partial set of shards
        if: ${{{{ needs.{shard}.result != 'success' }}}}
        shell: bash
        run: |
          echo "a shard of $CRATE did not succeed; the register is left as it records" >&2
          exit 1
      - name: Fetch the built uorust
        uses: {USES['actions/download-artifact']}
        with:
          name: uorust-${{{{ env.CRATE }}}}
          path: target/bin
      - name: Fetch every shard's module file
        uses: {USES['actions/download-artifact']}
        with:
          pattern: ${{{{ env.CRATE }}}}-register-*
          merge-multiple: true
          path: target/shards
      # When the job must end, which landing the register finishes within.
      - name: Note the job's deadline
        shell: bash
        run: echo "DEADLINE=$(( $(date +%s) + {stage(krate, merge)['budget']} * 60 ))" >>"$GITHUB_ENV"
      # Every module's MIR, for the census taken again on a newer head.
      - name: Fetch every module's MIR
        uses: {USES['actions/download-artifact']}
        with:
          name: ${{{{ env.CRATE }}}}-mir-all
          path: target/mir
      - name: Merge the shards into the register through the locked SDK
        shell: bash
        run: |
          chmod +x target/bin/uorust
          mkdir -p target/shards
          scripts/ci/sdk.sh "target/bin/uorust merge --crate $CRATE --shards target/shards --register crates/uorust/$CRATE"
      - name: Record the attempts the shards made
        shell: bash
        run: python3 -I scripts/mir/ledger.py record "crates/uorust/$CRATE" target/shards
      - name: Publish the register's counts and ranked causes
        if: always()
        shell: bash
        run: |
          {{
            echo "## The $CRATE register"
            echo
            echo '```'
            cat "crates/uorust/$CRATE/frontier.toml" 2>/dev/null || echo "no register yet"
            echo '```'
          }} >>"$GITHUB_STEP_SUMMARY"
      - name: Package the entire register proposal at the exact event revision
        shell: bash
        run: |
          test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
          python3 -I scripts/ci/proposal_producer.py . "$GITHUB_SHA" "$GITHUB_SHA" "$RUNNER_TEMP/register-proposal" --worktree --writer {krate}
      - name: Keep the exact attempt's register proposal
        uses: {USES['actions/upload-artifact']}
        with:
          name: {krate}-proposal-${{{{ github.run_id }}}}-${{{{ github.run_attempt }}}}
          path: ${{{{ runner.temp }}}}/register-proposal
          if-no-files-found: error
          retention-days: {KEEP['proposal']}

  attest_proposal:
    name: Sign the exact attempt's register manifest
    needs: {merge}
    runs-on: {RUNNER}
    timeout-minutes: 10
    permissions:
      contents: read
      actions: read
      id-token: write
      attestations: write
    steps:
      - name: Download the exact attempt's register proposal
        uses: {USES['actions/download-artifact']}
        with:
          name: {krate}-proposal-${{{{ github.run_id }}}}-${{{{ github.run_attempt }}}}
          path: ${{{{ runner.temp }}}}/register-proposal
      - name: Attest the register manifest
        uses: {USES['actions/attest']}
        with:
          subject-path: ${{{{ runner.temp }}}}/register-proposal/manifest.json
"""


# ---------------------------------------------------------------- crates
def crates(w):
    wid = w["id"]
    first, shard, merge = stage_ids(wid)
    budget = stage(wid, shard)["budget"]
    return HEADER + f"""# Keeps a register for each of crates.io's most-downloaded crates, so the MIR
# path grows against the code Rust developers depend on, as it does against
# core and std. The first stage reads the ranking from crates.io's own API
# (scripts/mir/top-crates.py, `sort=downloads`), each crate at its newest
# stable version, and plans the run (scripts/mir/ledger.py plan-crates): the
# held crates whose (crate@version, translator κ, toolchain κ) the attempt
# ledger has not seen first, then, on a tick, the ranking's crates it has not
# attempted, in rank order, as many as the expected seconds of them all fit
# the run's budget: {data['crateShards']} shards at once (Engine::crateShards), each
# a shard stage's ({budget} minutes) of runner time, so the run takes about
# a stage, and no more shards than GitHub's matrix holds (Engine::matrixCap). A
# crate's expected seconds are its own last measured attempt, else the mean
# of the attempts the ledger measured, as the differential check's modules
# are split by their measured cost per fuel; a shard's seconds are its
# runner time, its checkout and fetches included. A push (a new translator or
# evaluator) takes no new crate. Each crate is a shard, which runs `uorust
# crate <name>@<version> --library`: it fetches the crate, checks it against
# crates.io's checksum, dumps its library's MIR on the pinned toolchain,
# translates every body, refuses a body the register records as translated
# that is now residue, and embeds every body in LexLean beside the pinned
# rust-src's core, alloc and std, as core's and std's shards do, stamping each
# row with its embedding and the register with its `[embedding]` totals and
# blocked constructs, and checks the embedding against rustc's build of the
# crate as core's shards do (`--differential`): each of its functions over
# scalars run by the build and by the evaluator, a theorem per case that the
# two agree, the theorems split into modules by their cost and verified by
# `lexlean`, which a disagreement fails; each sampled row is stamped with its
# theorems and the register with its `[differential]` totals. It measures
# the seconds that took. The writing stage
# copies each crate's register into crates/uorust/crates/<name>, records each
# attempt with its seconds, pushes and dispatches the generate workflow. A
# crate that does not build here (one that needs a system library, say) is
# reported in the summary, recorded as attempted and made again when its κ
# moves.
name: {wid}

{triggers(w)}  workflow_dispatch:
    inputs:
      count:
        description: How many of crates.io's most-downloaded crates to plan from; empty for as many as the budget could hold
        required: false
        default: ''

permissions:
  contents: read

concurrency:
  group: {w['group']}
  cancel-in-progress: {'true' if w['cancel'] else 'false'}

env:
  # A shard's budget, in seconds: one shard stage of runner time.
  BUDGET: '{budget * 60}'
  # How many shards run at once, and how many a run holds at most.
  SHARDS: '{data['crateShards']}'
  JOBS: '{data['matrixCap']}'

jobs:
  {first}:
    name: build uorust and plan the crates
    runs-on: {RUNNER}
    timeout-minutes: {stage(wid, first)['budget']}
    outputs:
      crates: ${{{{ steps.crates.outputs.crates }}}}
    steps:
{checkout()}      - name: Rank the crates by downloads and plan those that fit the budget
        id: crates
        shell: bash
        env:
          COUNT: ${{{{ inputs.count }}}}
          EVENT: ${{{{ github.event_name }}}}
        run: |
          if [ "$EVENT" = push ]; then
            echo '[]' >"$RUNNER_TEMP/ranked.json"
          else
            count=${{COUNT:-$(python3 -I scripts/mir/ledger.py rank-count crates/uorust/crates "$BUDGET" "$SHARDS" "$JOBS")}}
            python3 -I scripts/mir/top-crates.py crates/uorust/crates "$count" >"$RUNNER_TEMP/ranked.json"
          fi
          crates=$(python3 -I scripts/mir/ledger.py plan-crates crates/uorust/crates "$RUNNER_TEMP/ranked.json" "$EVENT" "$BUDGET" "$SHARDS" "$JOBS")
          echo "crates=$crates" >>"$GITHUB_OUTPUT"
          echo "crates: $crates" >>"$GITHUB_STEP_SUMMARY"
      - name: Build uorust through the locked SDK
        shell: bash
        run: scripts/ci/sdk.sh 'cargo build --locked -p uorust && mkdir -p target/bin && cp target/debug/uorust target/bin/'
      - name: Keep the built uorust for the shards
        uses: {USES['actions/upload-artifact']}
        with:
          name: uorust-crates
          path: target/bin/uorust
          retention-days: {KEEP['uorust']}
      # Core's and alloc's MIR, which each crate's program links, so a
      # crate's call into core is evaluated through core's body: dumped
      # once, as core's own workflow dumps it, for every shard.
      - name: Dump core's and alloc's MIR through the locked SDK
        if: ${{{{ steps.crates.outputs.crates != '[]' }}}}
        shell: bash
        run: scripts/ci/sdk.sh "scripts/mir/dump-lib.sh core target/library-mir/core && scripts/mir/dump-lib.sh alloc target/library-mir/alloc"
      - name: Keep core's and alloc's MIR for the shards
        if: ${{{{ steps.crates.outputs.crates != '[]' }}}}
        uses: {USES['actions/upload-artifact']}
        with:
          name: library-mir-crates
          path: target/library-mir
          retention-days: {KEEP['uorust']}
      # The merge's pattern download always matches this artifact too, so
      # its layout never depends on how many shards uploaded: download-
      # artifact puts a lone match at the top of its path, where contents
      # rather than names would say which crate an artifact is (CI-03). No
      # crate is named `-plan`: a crates.io name starts with a letter.
      - name: Write the plan as the merge's sentinel
        if: ${{{{ steps.crates.outputs.crates != '[]' }}}}
        shell: bash
        env:
          CRATES: ${{{{ steps.crates.outputs.crates }}}}
        run: mkdir -p target/sentinel && printf '%s' "$CRATES" >target/sentinel/plan-sentinel.json
      - name: Keep the plan's sentinel for the merge
        if: ${{{{ steps.crates.outputs.crates != '[]' }}}}
        uses: {USES['actions/upload-artifact']}
        with:
          name: crate-register--plan
          path: target/sentinel
          retention-days: {KEEP['register']}

  {shard}:
    name: lift ${{{{ matrix.crate.name }}}}@${{{{ matrix.crate.version }}}}
    needs: {first}
    if: ${{{{ needs.{first}.outputs.crates != '[]' }}}}
    runs-on: {RUNNER}
    timeout-minutes: {budget}
    strategy:
      fail-fast: false
      max-parallel: {data['crateShards']}
      matrix:
        crate: ${{{{ fromJSON(needs.{first}.outputs.crates) }}}}
    steps:
      # The crate's seconds are the shard's runner time, from here: its
      # checkout and the rust-src it fetches count as its lift does.
      - name: Note when the shard started
        shell: bash
        run: echo "STARTED=$(date +%s)" >>"$GITHUB_ENV"
{checkout()}      - name: Fetch the built uorust
        uses: {USES['actions/download-artifact']}
        with:
          name: uorust-crates
          path: target/bin
      - name: Fetch core's and alloc's MIR
        uses: {USES['actions/download-artifact']}
        with:
          name: library-mir-crates
          path: target/library-mir
      # The library the crate is embedded beside: dump-lib.sh fetches the
      # pinned rust-src (hash-checked) before it lists core's modules.
      - name: Fetch the pinned rust-src through the locked SDK
        shell: bash
        run: scripts/ci/sdk.sh "scripts/mir/dump-lib.sh core --modules >/dev/null"
      - name: Fetch, dump, translate and embed the crate through the locked SDK
        shell: bash
        env:
          SPEC: ${{{{ matrix.crate.name }}}}@${{{{ matrix.crate.version }}}}
          NAME: ${{{{ matrix.crate.name }}}}
        run: |
          chmod +x target/bin/uorust
          mkdir -p target/tmp target/times
          channel=$(sed -n 's/^channel = "\\(.*\\)"/\\1/p' rust-toolchain.toml)
          status=0
          scripts/ci/sdk.sh "TMPDIR=$PWD/target/tmp target/bin/uorust crate '$SPEC' --library target/rust-src-$channel/library --differential --link core=target/library-mir/core --link alloc=target/library-mir/alloc" | tee -a "$GITHUB_STEP_SUMMARY" || status=$?
          # The attempt's seconds, which plan the next run, whether or not
          # the crate built.
          echo $(( $(date +%s) - STARTED )) >"target/times/$SPEC"
          mkdir -p "target/register/$NAME"
          if [ "$status" -eq 0 ]; then
            cp -r "crates/uorust/crates/$NAME/." "target/register/$NAME/"
          fi
          cp "target/times/$SPEC" target/register/
          exit "$status"
      - name: Keep the crate's register and its seconds
        if: always()
        uses: {USES['actions/upload-artifact']}
        with:
          name: crate-register-${{{{ matrix.crate.name }}}}
          path: target/register
          retention-days: {KEEP['register']}

  {merge}:
    name: Prepare crates proposal
    needs: [{first}, {shard}]
    if: ${{{{ always() && needs.{first}.result == 'success' && needs.{first}.outputs.crates != '[]' }}}}
    runs-on: {RUNNER}
    timeout-minutes: {stage(wid, merge)['budget']}
    permissions:
      contents: read
      actions: read
    outputs:
      admission: ${{{{ steps.admission.outputs.verdict }}}}
    steps:
{checkout()}      # A shard runs a crate's own build, so its artifact is admitted only
      # for the crate its name designates, by the exact inventory
      # (scripts/ci/admit_crates.py, CI-03), and only the admitted bytes
      # reach the merge. One download fetches every artifact, each into its
      # own directory beside the plan's sentinel.
      - name: Fetch every crate's artifact beside the plan's sentinel
        uses: {USES['actions/download-artifact']}
        with:
          pattern: crate-register-*
          path: target/artifacts
      # What each shard job of this attempt concluded, in one paginated
      # read: a shard that succeeded must have uploaded, so its missing
      # artifact is refused rather than read as a crate that did not build.
      - name: Read every shard job's conclusion and steps
        shell: bash
        env:
          GH_TOKEN: ${{{{ github.token }}}}
          CRATES: ${{{{ needs.{first}.outputs.crates }}}}
        run: |
          printf '%s' "$CRATES" >"$RUNNER_TEMP/plan.json"
          # The latest execution of each job, so a re-run of failed jobs
          # still sees the shards it did not run again; every page whole,
          # its total, job IDs, run, head and attempts kept for admission.
          jobs="repos/$GITHUB_REPOSITORY/actions/runs/$GITHUB_RUN_ID/jobs?filter=latest&per_page=100"
          gh api --paginate --slurp "$jobs" >"$RUNNER_TEMP/jobs.json"
      - name: Admit each planned crate's register and attempt
        shell: bash
        run: python3 -I scripts/ci/admit_crates.py admit "$RUNNER_TEMP/plan.json" target/artifacts target/registers target/admission.json "$RUNNER_TEMP/jobs.json" | tee -a "$GITHUB_STEP_SUMMARY"
      - name: Replace each lifted crate's register and record its attempt
        shell: bash
        env:
          CRATES: ${{{{ needs.{first}.outputs.crates }}}}
        run: |
          mkdir -p crates/uorust/crates target/registers
          {{
            echo '## Crate registers'
            echo
          }} >>"$GITHUB_STEP_SUMMARY"
          for name in $(python3 -I -c 'import json, sys; print(" ".join(c["name"] for c in json.loads(sys.argv[1])))' "$CRATES"); do
            if [ -f "target/registers/$name/frontier.toml" ]; then
              rm -rf "crates/uorust/crates/$name"
              cp -r "target/registers/$name" "crates/uorust/crates/$name"
              python3 -I scripts/mir/ledger.py crate-line crates/uorust/crates "$name" >>"$GITHUB_STEP_SUMMARY"
            else
              echo "- $name: not lifted in this run (see its shard)" >>"$GITHUB_STEP_SUMMARY"
            fi
          done
          python3 -I scripts/mir/ledger.py record-crates crates/uorust/crates target/registers
      # Validate the complete receipt before producing any proposal. A malformed
      # receipt fails this job. A well-formed refusal is reported separately
      # so independently admitted shards can still be proposed, never merged.
      - name: Classify the admission receipt
        id: admission
        shell: bash
        run: |
          verdict=$(python3 -I scripts/ci/admit_crates.py classify target/admission.json "$RUNNER_TEMP/plan.json")
          echo "verdict=$verdict" >>"$GITHUB_OUTPUT"
      - name: Keep the admission receipt
        uses: {USES['actions/upload-artifact']}
        with:
          name: crate-admission-${{{{ github.run_id }}}}-${{{{ github.run_attempt }}}}
          path: |
            target/admission.json
            ${{{{ runner.temp }}}}/plan.json
          if-no-files-found: error
          retention-days: {KEEP['proposal']}
      - name: Package the independently admitted registers
        shell: bash
        run: |
          test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
          python3 -I scripts/ci/proposal_producer.py . "$GITHUB_SHA" "$GITHUB_SHA" "$RUNNER_TEMP/register-proposal" --worktree --writer crates
      - name: Keep the exact attempt's crates proposal
        uses: {USES['actions/upload-artifact']}
        with:
          name: crates-proposal-${{{{ github.run_id }}}}-${{{{ github.run_attempt }}}}
          path: ${{{{ runner.temp }}}}/register-proposal
          if-no-files-found: error
          retention-days: {KEEP['proposal']}

  attest_proposal:
    name: Sign crates proposal
    needs: {merge}
    if: ${{{{ always() && needs.{merge}.result == 'success' }}}}
    runs-on: {RUNNER}
    timeout-minutes: 10
    permissions:
      contents: read
      actions: read
      id-token: write
      attestations: write
    steps:
      - name: Download the exact attempt's crates proposal
        uses: {USES['actions/download-artifact']}
        with:
          name: crates-proposal-${{{{ github.run_id }}}}-${{{{ github.run_attempt }}}}
          path: ${{{{ runner.temp }}}}/register-proposal
      - name: Attest the crates manifest
        uses: {USES['actions/attest']}
        with:
          subject-path: ${{{{ runner.temp }}}}/register-proposal/manifest.json

  admission_verdict:
    name: Report crates admission verdict
    needs: {merge}
    if: ${{{{ always() && needs.{merge}.result == 'success' }}}}
    runs-on: {RUNNER}
    timeout-minutes: 5
    permissions:
      contents: read
    steps:
      - name: Preserve the actual refusal verdict
        shell: bash
        env:
          VERDICT: ${{{{ needs.{merge}.outputs.admission }}}}
        run: |
          case "$VERDICT" in
            CLEAR) exit 0 ;;
            REFUSED) echo "::error::CI_ARTIFACT_REFUSED: one or more shard artifacts were refused"; exit 1 ;;
            *) echo "::error::unknown admission verdict"; exit 2 ;;
          esac
"""


# ---------------------------------------------------------------- release
def release(w):
    wid = w["id"]
    assert wid in PROPOSALS, "release proposal scope not modeled"
    (cut,) = stage_ids(wid)
    return HEADER + f"""# Observes an exact successful Bootstrap attempt and proposes the release
# the existing cadence model decides. The producer is read-only. The
# complete base-bound version and regenerated model are verified before a
# separate signing job. A separately authorized adapter may create a PR;
# no tag, release publication, or protected-main write is granted here.
name: {wid}

on:
  workflow_run:
    workflows: [bootstrap]
    types: [completed]
    branches: [main]
  schedule:
    - cron: '{w['cronMinute']} {w['cronHour']} * * *'
  workflow_dispatch:

permissions:
  contents: read
  actions: read

concurrency:
  group: {w['group']}
  cancel-in-progress: {'true' if w['cancel'] else 'false'}

jobs:
  {cut}:
    name: Prepare release-bump proposal
    if: github.ref == 'refs/heads/main'
    runs-on: {RUNNER}
    timeout-minutes: {stage(wid, cut)['budget']}
    permissions:
      contents: read
      actions: read
    outputs:
      version: ${{{{ steps.cadence.outputs.version }}}}
      digest: ${{{{ steps.package.outputs.digest }}}}
    steps:
{checkout()}      - name: Observe the exact green Bootstrap attempt and apply cadence
        id: cadence
        shell: bash
        env:
          GH_TOKEN: ${{{{ github.token }}}}
          EVENT: ${{{{ github.event_name }}}}
          TRIGGER_RUN: ${{{{ github.event.workflow_run.id }}}}
          TRIGGER_ATTEMPT: ${{{{ github.event.workflow_run.run_attempt }}}}
          TRIGGER_CONCLUSION: ${{{{ github.event.workflow_run.conclusion }}}}
        run: |
          set -euo pipefail
          test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
          if [[ $EVENT == workflow_run ]]; then
            if [[ $TRIGGER_CONCLUSION != success ]]; then
              echo "DEFERRED: triggering bootstrap is not green" >>"$GITHUB_STEP_SUMMARY"
              exit 0
            fi
            run=$TRIGGER_RUN
          else
            run=$(gh api "repos/$GITHUB_REPOSITORY/actions/workflows/bootstrap.yml/runs?branch=main&status=success&per_page=1" --jq '.workflow_runs[0].id // empty')
            if [[ -z $run ]]; then
              echo "DEFERRED: no successful bootstrap observation" >>"$GITHUB_STEP_SUMMARY"
              exit 0
            fi
          fi
          [[ $run =~ ^[1-9][0-9]*$ ]]
          gh api "repos/$GITHUB_REPOSITORY/actions/runs/$run" >"$RUNNER_TEMP/green-run.json"
          attempt=$(jq -er .run_attempt "$RUNNER_TEMP/green-run.json")
          [[ $attempt =~ ^[1-9][0-9]*$ ]]
          if [[ $EVENT == workflow_run && $attempt != "$TRIGGER_ATTEMPT" ]]; then
            echo "DEFERRED: triggering bootstrap attempt superseded" >>"$GITHUB_STEP_SUMMARY"
            exit 0
          fi
          gh api "repos/$GITHUB_REPOSITORY/actions/runs/$run/attempts/$attempt" >"$RUNNER_TEMP/green-attempt.json"
          python3 -I scripts/ci/proposal_release.py "$RUNNER_TEMP/green-run.json" "$RUNNER_TEMP/green-attempt.json" >"$RUNNER_TEMP/release-observation.json"
          sha=$(jq -er .head "$RUNNER_TEMP/release-observation.json")
          if ! git merge-base --is-ancestor "$sha" "$GITHUB_SHA"; then
            echo "DEFERRED: green observation is not an ancestor of event base" >>"$GITHUB_STEP_SUMMARY"
            exit 0
          fi
          observed="$RUNNER_TEMP/observed"
          git worktree add -q --detach "$observed" "$sha"
          cp model/cadence.toml "$observed/model/cadence.toml"
          version=$(python3 -I scripts/self-model/cadence.py "$observed" --propose 1)
          cp "$observed/model/cadence.toml" model/cadence.toml
          git worktree remove --force "$observed"
          if [[ -z $version ]]; then
            echo "NO_CHANGE: no release growth at $sha" >>"$GITHUB_STEP_SUMMARY"
            exit 0
          fi
          [[ $version =~ ^[0-9]+\\.[0-9]+\\.[0-9]+$ ]]
          echo "version=$version" >>"$GITHUB_OUTPUT"
          echo "release proposal $version from $sha, bootstrap $run attempt $attempt" >>"$GITHUB_STEP_SUMMARY"
      - name: Generate and verify the complete release candidate in the locked SDK
        if: steps.cadence.outputs.version != ''
        shell: bash
        env:
          VERSION: ${{{{ steps.cadence.outputs.version }}}}
        run: |
          set -euo pipefail
          [[ $VERSION =~ ^[0-9]+\\.[0-9]+\\.[0-9]+$ ]]
          scripts/ci/sdk.sh "python3 -I scripts/release/bump.py . $VERSION && cargo update -q -w --offline && bash scripts/self-model/write.sh && just self-model-check && cd app && lexlean verify src/Engine.lex.tex src/Cadence.lex.tex"
      - name: Package and independently check the exact release proposal
        id: package
        if: steps.cadence.outputs.version != ''
        shell: bash
        run: |
          set -euo pipefail
          python3 -I scripts/ci/proposal_producer.py . "$GITHUB_SHA" "$GITHUB_SHA" "$RUNNER_TEMP/release-proposal" --worktree --writer release-bump --observation "$RUNNER_TEMP/release-observation.json"
          digest=$(sha256sum "$RUNNER_TEMP/release-proposal/manifest.json")
          digest=${{digest%% *}}
          python3 -I scripts/ci/proposal_qualify.py . "$GITHUB_SHA" "$RUNNER_TEMP/release-proposal" "$digest" release-bump
          echo "digest=$digest" >>"$GITHUB_OUTPUT"
      - name: Keep the exact release attempt's proposal
        if: steps.cadence.outputs.version != ''
        uses: {USES['actions/upload-artifact']}
        with:
          name: release-bump-proposal-${{{{ github.run_id }}}}-${{{{ github.run_attempt }}}}
          path: ${{{{ runner.temp }}}}/release-proposal
          if-no-files-found: error
          retention-days: {KEEP['proposal']}

  attest_proposal:
    name: Sign the verified release-bump manifest
    needs: {cut}
    if: github.ref == 'refs/heads/main' && needs.{cut}.outputs.version != ''
    runs-on: {RUNNER}
    timeout-minutes: 10
    permissions:
      contents: read
      actions: read
      id-token: write
      attestations: write
    steps:
      - name: Download the exact release attempt's proposal
        uses: {USES['actions/download-artifact']}
        with:
          name: release-bump-proposal-${{{{ github.run_id }}}}-${{{{ github.run_attempt }}}}
          path: ${{{{ runner.temp }}}}/release-proposal
      - name: Confirm the verified manifest digest
        shell: bash
        env:
          MANIFEST_DIGEST: ${{{{ needs.{cut}.outputs.digest }}}}
        run: |
          set -euo pipefail
          [[ "$MANIFEST_DIGEST" =~ ^[0-9a-f]{{64}}$ ]]
          printf '%s  %s\\n' "$MANIFEST_DIGEST" "$RUNNER_TEMP/release-proposal/manifest.json" | sha256sum --check -
      - name: Attest the verified release proposal
        uses: {USES['actions/attest']}
        with:
          subject-path: ${{{{ runner.temp }}}}/release-proposal/manifest.json
"""


RENDER = {"core": library, "std": library, "crates": crates, "release": release}
drift = []
for w in data["workloads"]:
    text = RENDER[w["id"]](w)
    path = f"{root}/{w['file']}"
    if check:
        try:
            now = open(path, encoding="utf-8").read()
        except FileNotFoundError:
            now = None
        if now != text:
            drift.append(w["file"])
    else:
        open(path, "w", encoding="utf-8").write(text)
if drift:
    for f in drift:
        print(f"engine: {f} is not what app/src/Engine.lex.tex renders; run just self-model-write", file=sys.stderr)
    sys.exit(1)
print(f"engine: {len(data['workloads'])} workloads, {len(data['stages'])} stages")
