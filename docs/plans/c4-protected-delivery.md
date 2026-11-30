# C4: protected PR delivery for automated writers (plan)

Status: **candidate adapter implemented; delivery not activated.**

- Planning and candidate development are recorded as authorized by the
  administrator on #47 (issuecomment-7267474236). That record grants no
  credentials, bypass, ruleset change, release authority or lock exception.
  #47's route decision stays with the owner.
- Implemented and qualified offline:
  - `scripts/ci/deliver.py`, with commands manifest, verify, plan, deliver
    and fixed-point;
  - its canonical policy, `model/delivery.toml`;
  - the modeled `DELIVERY_REFUSED` and `DELIVERY_RACED`
    (`model/ci-delivery-diagnostics.toml`);
  - hermetic suite `scripts/ci/test_deliver.py`, run by `ci_ci_04`.
- **The adapter never merges.** It opens or updates one pull request per
  producer, which then needs exact-head acceptance and the repository's human
  review. The auto-merge path in step 4 below is therefore not part of the
  candidate. It would need a separately approved admission policy.
- **Not yet done:** the workflows are not changed to call the adapter. Each
  producer's delivery job needs the App credential, which does not exist.
  Adding it now would make every run of those workflows fail. The rollout
  steps below add it producer by producer, once the administrative
  configuration listed at the end exists.
- The producer inventory is in `c4-producer-inventory.md`.

Baseline: `main` at `8ac55497d2523861ad159c8bdbb2c07b7cb211c0`, after C3. The
writer inventory and recursion graph cited below were taken there.

## Problem, as measured

Every automated writer pushes to `main` as `github-actions[bot]` with
`GITHUB_TOKEN`. The "Default Main" ruleset (27757277) requires a pull request
and lists no bypass actor, so every push is refused.

After C3 the refusal is visible. Generate job 141579753755 on `8ac55497` ran
its writers once, was refused at 02:13:31Z (GH013,
`[remote rejected] (push declined due to repository rule violations)`), and
ended with exit 4 after 24.88 minutes. Nothing generated has landed on `main`
since the ruleset took effect.

C4 is how outputs land without weakening that rule.

## Writers in scope

There are twelve write paths, cited from `.github/workflows/` and
`scripts/ci/` at `8ac55497`:

- **Push to `main` through `push.sh`:** generate (`generate-loop.sh`); core and
  std (`land-register.sh`); crates; certified (`land-certified.sh`);
  release-bump; translator-pin.
- **Push to `main` by other routes:** `upstream.py` frame_pin; the
  `release.yml` Homebrew formula, which uses a raw `git push` retry loop that
  bypasses C3's refusal handling.
- **Branch and PR routes:** repin.py, which pushes a PR branch and then runs
  `gh pr merge --squash`; template-update, through peter-evans with
  `GITHUB_TOKEN`; and the generate and certified branch modes
  (`push-branch.sh`).
- **Tags:** release-tag creates `refs/tags/v*`. That is #48's decision and is
  out of C4's scope.

## Design

### 1. Identity: a dedicated GitHub App, never a ruleset bypass

- One App, for example `uorust-delivery`, installed on `UOR-Foundation/UORust`
  only.
- Repository permissions: `contents: write`, `pull_requests: write`,
  `metadata: read`. No `workflows` permission, no administration, no
  `actions: write`, no organization permissions.
- Without `workflows`, GitHub refuses any commit by the App that touches
  `.github/workflows/`. That is a platform-enforced floor under the
  changed-path rule in step 3.
- The App is **not** added to the ruleset's bypass list. Its changes reach
  `main` only by merging a pull request that meets the ruleset, like anyone
  else's.
- Owner actions: create the App, install it, and store its credentials
  (settings changes; not done here).

### 2. Credential isolation: compute without credentials, deliver without foreign code

Each writer job is split in two.

- **Compute job.**
  - Unchanged writers.
  - `permissions: contents: read` and no delivery secret.
  - It produces a git bundle of one commit on top of `github.sha`, plus a
    manifest: writer, base SHA, output tree hash, and the changed paths with
    their blob SHA-256.
  - It uploads both as an artifact.
  - Shards that build untrusted crates (CI-03's threat) stay here.
- **Delivery job.**
  - `environment: delivery`, whose deployment branch policy is `main` only.
    The App's private key is an environment secret, so no other job, branch
    or pull request can read it.
  - It checks out the trusted delivery script at `github.sha`, with
    `persist-credentials: false`, and runs none of the writer's code.
  - It fetches the artifact by exact name, as CI-03 does, and verifies the
    manifest against the bundle.
  - It mints an installation token with `actions/create-github-app-token`,
    pinned by commit, limited to this repository and
    `contents: write, pull-requests: write`. The token expires within an
    hour.
  - The token is passed only to the push and `gh` calls, as push.sh passes
    `GITHUB_TOKEN` today, and is never written to disk.

### 3. Changed-path enforcement: per-writer allowlists from the factory graph

- A pathspec union would admit hand-maintained source. The inventory shows
  generate's `crates`, `app`, `model` and `xtask` are whole directories, and
  `cargo fmt --all` touches `crates/uorust/src/**`.
- So each writer's allowlist is the exact set it is declared to write:
  - for factory writers, the obligation's `writes` in
    `prism-factory/graph.toml`, the existing canonical source;
  - for the others, a per-writer list added to the same graph.
- The delivery script refuses, with a modeled diagnostic, a candidate whose
  diff from the base:
  - touches a path outside the writer's declaration;
  - touches `.github/**`, any `template.lock` universal path, `GOVERNANCE.md`,
    `SECURITY.md` or `.qortara/**`, unconditionally;
  - adds a symlink, a submodule or an executable bit, or deletes a file the
    writer does not own;
  - differs from the manifest computed without credentials.
- generate's whole-directory pathspecs are narrowed to its declared outputs
  before generate joins C4.

### 4. Exact-head acceptance

- The delivery job pushes the commit to `delivery/<writer>`, owned by the App,
  and opens or updates exactly one pull request for that writer.
- App-authored pull requests start `pull_request` workflows. `GITHUB_TOKEN`
  ones do not.
- Merge happens only through GitHub auto-merge with
  `--match-head-commit <sha>`. It never uses `--admin`, and the App can't
  bypass anyway.
- The ruleset therefore needs required status checks first. The
  reconciliation found it has none today. The checks are
  `acceptance / ubuntu-24.04` and `acceptance / ubuntu-24.04-arm` from
  `bootstrap.yml`, which runs the full pinned-SDK `just vv`. That is an owner
  settings action and a precondition of C4.
- GOVERNANCE.md requires owner approval of every PR. Either the owner approves
  each delivery PR, or the owner amends GOVERNANCE.md to record the narrow
  exception for App-authored PRs that pass the allowlist and exact-head
  checks. That is an owner decision; this plan does not assume it.

### 5. Recursion prevention

Today's cycles are generate↔certified, certified→certified, and
generate→gated→release-bump→generate. Once deliveries merge as real pushes,
`on: push` workflows fire too, so:

- Every delivery commit carries `Delivered-by: <writer>` and
  `Delivered-from: <base sha> <input tree hash>` trailers.
- A writer skips its writers when `HEAD` is a delivery commit of its own
  whose recorded input tree equals the current one: a fixed point. Its
  outputs are then already the delivered ones, so the outcome is the same
  "nothing changed".
- Explicit `gh workflow run` dispatches and `gated.yml` exist only because
  `GITHUB_TOKEN` pushes start nothing. They are removed in the same change
  that moves a writer to C4, so no workflow runs twice per merge.
- Each writer keeps its non-cancelling concurrency group, and a new delivery
  replaces that writer's open pull request instead of adding one. So
  `delivery/<writer>` never has more than one open pull request.

### 6. Failure recovery

Each delivery records one state in the run summary and on the pull request,
keyed by `<writer, base sha, output tree hash>`:

| State | Meaning | Recovery |
| --- | --- | --- |
| `computed` | Outputs differ and the manifest is admitted | The delivery job proposes it |
| `proposed` | A pull request is open at the exact head | It waits for the required checks |
| `landed` | Merged at that head | Done; the trailers stop recursion |
| `superseded` | `main` moved under the producer's `inputs` (its trigger paths) or a delivered path, or no longer descends from the base | Nothing is pushed. An open delivery pull request stays as it is, and the next run on `main` updates it |
| `refused` | Allowlist or check failure | The pull request stays open, labelled, and the job ends red; no retry loop (C3's rule) |
| `unknown` | API or transport failure | The next run reconciles by looking up `delivery/<writer>` and its open pull request; the idempotency key makes a repeat a no-op |

### 7. Rollout, smallest blast radius first

1. **translator-pin.** One file, `TRANSLATOR_REV`, with no `on: push`
   consumer loop.
2. **Registers: core, std, crates.** These are data paths only, and CI-03
   admission is already in front of crates.
3. **certified.** It has a self-cycle; step 5's fixed-point rule is proven
   here.
4. **generate,** once its pathspecs are narrowed.
5. **release-bump and the formula.** These follow #48's tag decision.
   repin.py and template-update stay with the template process (#69).

Each step is its own pull request, qualified the way C3 was:

- exact-head `just vv` in the pinned SDK;
- Qortara `check all`;
- independent review;
- owner approval.

## Planted defects each step must reject

- A delivery commit touching a path outside the writer's declaration.
- A delivery commit touching `.github/workflows/`, which must be refused both
  by the script and by GitHub for a token without `workflows`.
- A manifest that differs from the bundle.
- A delivery secret reachable from the compute job or from a `pull_request`
  run.
- A merge attempted without green required checks at the exact head.
- A second open pull request for the same writer.
- A fixed-point delivery that starts its writer again.
- A delivery whose push fails with `unknown` and is then repeated, which must
  not open a duplicate.

## Cost, projected and not measured

- Each landed delivery adds one pull-request bootstrap (amd64 and arm64
  acceptance). The post-merge `8ac55497` run took 35.3 and 37.6 minutes.
- It removes the writers' repeated runs on a refused head, which C3 already
  stopped, and the explicit dispatches.
- Net cost depends on delivery frequency and must be measured on the pilot
  writer before the next writer joins.

## Minimum administrative configuration to activate delivery

1. **Create the GitHub App.** Install it on `UOR-Foundation/UORust` only.
   Repository permissions are `contents: write`, `pull_requests: write` and
   `metadata: read`; no `workflows`, administration or organization
   permissions.
2. **Create the `delivery` environment.**
   - Its deployment branch policy is `main` only.
   - It holds the App ID (a variable) and the private key (a secret).
   - Nothing else holds the key.
3. **Leave the ruleset as it is.** Add no bypass actor; the App merges
   nothing.
4. **Optional:** add `acceptance / ubuntu-24.04` and
   `acceptance / ubuntu-24.04-arm` as required checks. That changes nothing
   for delivery, which waits for human review either way, but it makes the
   ruleset enforce exact-head acceptance that today is only convention.
5. **Approve each producer's workflow change** as its own pull request, in
   the rollout order above.

## Owner decisions this plan needs

1. Choose this route for #47, or another.
2. Create the App with the permissions above. Create the `delivery`
   environment, with its branch policy and secret.
3. Add the two `acceptance` checks as required status checks on `main`.
4. Decide how GOVERNANCE.md's per-PR owner approval applies to delivery pull
   requests.
5. Approve each workflow change as its rollout step's pull request.
