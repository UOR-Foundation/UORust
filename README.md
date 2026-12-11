<p align="center">
  <img src="assets/uorust-banner.webp" alt="UORust — Rust to Prism, approved Foundation Prism of Refraction artwork" width="100%">
</p>

<h1 align="center">UORust</h1>

<p align="center"><strong>Understand what your Rust code does, and what has actually been checked.</strong></p>

<p align="center">When Rust code changes, diagrams, documentation and proof evidence can fall out of date. UORust turns a Cargo workspace into a source-linked Prism model, records what it cannot translate, and checks whether the model still matches the source.</p>

**Choose a first step:** [try a routing decision](#try-routing-locally) to see how a Rust fact is classified, [generate and check the thermostat model](#quick-start) for a real source projection, or [inspect the proof boundary](#self-model-and-formal-verification) before evaluating formal claims. The pinned SDK is needed for formal verification; a projection check alone is not a proof.

<p align="center">
  <a href="https://github.com/UOR-Foundation/UORust/actions/workflows/bootstrap.yml"><img alt="Bootstrap acceptance" src="https://github.com/UOR-Foundation/UORust/actions/workflows/bootstrap.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/UOR-Foundation/UORust/actions/workflows/pages.yml"><img alt="Pages deployment" src="https://github.com/UOR-Foundation/UORust/actions/workflows/pages.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/UOR-Foundation/UORust/releases/latest"><img alt="Latest GitHub release" src="https://img.shields.io/github/v/release/UOR-Foundation/UORust?label=release"></a>
  <a href="https://github.com/UOR-Foundation/UORust/actions/workflows/install.yml"><img alt="Installation channel verification" src="https://github.com/UOR-Foundation/UORust/actions/workflows/install.yml/badge.svg?branch=main"></a>
  <a href="rust-toolchain.toml"><img alt="Pinned development Rust toolchain 1.97.1" src="https://img.shields.io/badge/Rust%20toolchain-1.97.1-3776ab"></a>
  <a href="LICENSE-MIT"><img alt="MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-667eea"></a>
</p>

<p align="center">
  <a href="https://uor-foundation.github.io/UORust/"><strong>Website / browser demo</strong></a> ·
  <a href="#try-routing-locally"><strong>Try routing locally</strong></a> ·
  <a href="#quick-start"><strong>Quick start</strong></a> ·
  <a href="https://github.com/UOR-Foundation/UORust/releases/latest"><strong>Releases</strong></a> ·
  <a href="#architecture"><strong>Architecture</strong></a> ·
  <a href="#documentation-and-repository-map"><strong>Documentation</strong></a> ·
  <a href="CONFORMANCE.md"><strong>Conformance evidence</strong></a>
</p>

> **Important limit:** UORust does **not** prove every Rust program correct. It records what was modeled and checked, and which parts still need review. See the [conformance evidence](CONFORMANCE.md) and [coverage register](frontier.toml).

## Contents

- [Why UORust](#why-uorust)
- [What UORust does](#what-uorust-does)
  - [Reading the engine's evidence](#reading-the-engines-evidence)
- [Try routing locally](#try-routing-locally)
- [Quick start](#quick-start)
- [Install and supported platforms](#install-and-supported-platforms)
- [Architecture](#architecture)
- [What the project contains](#what-the-project-contains)
- [Routing and explicit refusals](#routing-and-explicit-refusals)
- [Self-model and formal verification](#self-model-and-formal-verification)
- [Maturity, evidence, and limitations](#maturity-evidence-and-limitations)
- [Development and acceptance](#development-and-acceptance)
- [Releases and provenance](#releases-and-provenance)
- [Documentation and repository map](#documentation-and-repository-map)
- [Contributing and governance](#contributing-and-governance)
- [License](#license)

## Why UORust

When you join a software project or review unfamiliar code, you need to know what it really does. But diagrams, notes, and old test reports may not describe the latest version. That gap can lead to mistakes and false confidence.

**UORust connects software explanations to the source code.** It builds a reviewable model and makes unsupported behavior visible rather than pretending it has been verified.

For example, when it finds an `unsafe` block, its routing rules can record that block for security review. That does **not** prove the block safe or mean it contains a vulnerability. It gives reviewers a clear place to investigate.

This helps developers learn a codebase, maintainers check for drift, and reviewers separate verified claims from open questions. **It complements tests and audits; it does not replace them.**

## What UORust does

UORust is a Rust command-line tool that reads Cargo workspace metadata, manifests, the lockfile, and source syntax to create a [Prism](https://github.com/UOR-Foundation/PrismPM) project. The generated project describes software from multiple angles: architecture, design, features, behavior, security, quality, and release evidence.

Its core contract is **route, admit, or refuse**, not guess. A fact with a supported and unambiguous route becomes a model record. A fact that cannot be classified or translated is made visible in the resulting evidence. Generated files are designed to be reproducible: `uorust check` compares an existing projection against the source workspace.

| If you want to… | Start here |
| --- | --- |
| See how a Rust fact is categorized | [Try routing locally](#try-routing-locally) and [route definitions](model/routes.toml) |
| Generate a model from Rust | [Quick start](#quick-start) and `uorust project` |
| Check whether a projection is current | `uorust check` and the [locked SDK](prismpm.lock) |
| Understand what is actually proved | [Conformance evidence](CONFORMANCE.md), [lift register](frontier.toml), and [verification](#self-model-and-formal-verification) |
| Work on the engine or submit a fix | [Contributing and governance](#contributing-and-governance) |

**Key properties**

- **Multi-facet projection:** one output project containing architecture, design, features, behavior, security, quality, and release descriptions.
- **Source-linked findings:** the model and registers retain references to the facts, spans, and identities behind their claims.
- **Typed refusal instead of silent fallback:** unsupported or ambiguous inputs do not acquire an invented meaning.
- **Measured proof frontier:** lifted, unlifted, foreign, and effect-bound behavior is distinguished in the [frontier register](frontier.toml).
- **Locked verification:** the repository uses [PrismPM](https://github.com/UOR-Foundation/PrismPM) and [LexLean](https://github.com/UOR-Foundation/LexLean) through the SDK selected by [`prismpm.lock`](prismpm.lock).

### Reading the engine's evidence

The source tree includes compiler MIR (Rust's intermediate representation) translation, compiler-library linkage, typed state and ownership analysis, and proof-observation reuse. A supported translation is a candidate for formal verification, not an automatic proof. The engine records exact decisions and refuses unsupported cases. The [MIR implementation](crates/uorust/src/mir), [ownership reader](crates/uorust/src/ownership.rs), [proof verdict register](lift-verdicts.toml), and [frontier](frontier.toml) distinguish these stages. Consult the generated registers and revision-bound acceptance evidence for the actual supported cases; the released binary may precede changes in the source tree.

## Try routing locally

The [route table](model/routes.toml) lists recognized kinds of Rust code and where they belong in the generated model. To inspect it from a local checkout:

```sh
cargo run --locked -p uorust -- routes
```

The command prints tab-separated route rows. For example, the `error-enum` row identifies the route, Rust fact, Prism record and facet (spaces shown here for readability):

```text
UR-R12    error-enum    LexLean.inductive    behavior
```

The [route table](model/routes.toml) is shared by the [Rust router](crates/uorust/src/route.rs) and the [LexLean model](app/src/Routes.lex.tex). Both are checked against common acceptance examples.

**Important:** This demonstrates categorization, not full translation or verification of an arbitrary Rust project. The [UORust website and browser demo](https://uor-foundation.github.io/UORust/) provide the browser-facing routing experience. Consult the [Pages deployment workflow](https://github.com/UOR-Foundation/UORust/actions/workflows/pages.yml) for deployment status.

## Quick start

The walkthrough separates three tasks: obtain the CLI, generate a model and check it against source, then verify eligible model claims using the pinned SDK. The source-checkout thermostat example does not require installing the released CLI first.

### 1. Get the CLI

**Prerequisites:** Git, Cargo and the Rust toolchain selected by the checkout. Repository development pins Rust 1.97.1. A first build may need network access to fetch dependencies; workspace projection itself uses offline Cargo metadata.

The tagged source installation below is the preferred published entry point on Linux/macOS. The released Windows source build is affected by [#85](https://github.com/UOR-Foundation/UORust/issues/85); use Linux or WSL for that version.

```sh
cargo install --locked --git https://github.com/UOR-Foundation/UORust --tag v0.4.0 uorust
uorust --version
```

The tagged example intentionally pins a version. The release page is the source of truth for newer assets. Archive provenance for v0.4.0 has a known repository-transfer lookup failure; see [releases and provenance](#releases-and-provenance) before choosing a prebuilt binary.

### 2. Generate a Prism project

**Try the included thermostat workspace first.** From a repository checkout, with the pinned toolchain and fixture dependencies available, choose a new output directory (the commands below assume it does not already exist):

```sh
cargo run --locked -p uorust -- project crates/uorust/tests/fixtures/thermostat \
  --out target/readme-thermostat --name thermostat \
  --last-modified 2026-11-11T00:00:00Z
cargo run --locked -p uorust -- check crates/uorust/tests/fixtures/thermostat \
  --out target/readme-thermostat --name thermostat \
  --last-modified 2026-11-11T00:00:00Z
```

**What success looks like:** the first command reports `wrote ... files to target/readme-thermostat`. The second reports `target/readme-thermostat is the current projection` and exits successfully. Inspect the generated `frontier.toml` for lifted and open functions. The [CLI regression tests](crates/uorust/tests/cli.rs) exercise this fixture and its projection check; this walkthrough is source-derived, not a separately executed installation receipt.

For your own workspace, use a new output directory and substitute its path:

```sh
uorust project path/to/workspace --out path/to/prism-project
uorust check path/to/workspace --out path/to/prism-project
```

`project` writes the output; `check` verifies the output still matches the workspace. The engine uses offline Cargo metadata, so the workspace dependencies must be available locally.

### 3. Verify its model

From the [digest-pinned PrismPM SDK environment](prismpm.lock):

```sh
prismpm --project path/to/prism-project check
```

A Prism project can contain open claims or unlifted behavior. Successful validation of its structure is **not** a proof that all source behavior was translated or certified. Inspect its generated registers and verification results.

Use the matching pinned SDK, not an arbitrary newer compiler. The current Lean 4.32.1 projection pin is incompatible with the Lean 4.32.2 requirement in `prism-code` 0.11.x; [#84](https://github.com/UOR-Foundation/UORust/issues/84) tracks this upstream dependency. Do not hand-edit generated locks to work around it.

**Working from this repository instead of installing the CLI:**

```sh
git clone https://github.com/UOR-Foundation/UORust.git
cd UORust
cargo run --locked -p uorust -- routes
cargo run --locked -p uorust -- project path/to/workspace --out path/to/prism-project
```

The workspace declares **Rust 1.89** as its minimum version and pins **Rust 1.97.1** in [`rust-toolchain.toml`](rust-toolchain.toml) for repository development. The declared minimum is not an independent qualification receipt for every release or platform.

## Install and supported platforms

| Route | When to use it | Availability / qualification |
| --- | --- | --- |
| [GitHub release archives](https://github.com/UOR-Foundation/UORust/releases/latest) | Download a prebuilt binary and verify its digest and provenance | Check the exact assets on the release page |
| [Tagged Cargo source](https://github.com/UOR-Foundation/UORust/releases/tag/v0.4.0) | Reproduce a known source version | `cargo install --locked --git … --tag v0.4.0 uorust` |
| [Install scripts](install.sh) / [Windows script](install.ps1) | Scripted installation | Read the scripts before executing; they use published release assets |
| [Homebrew formula](Formula/uorust.rb) | macOS/Linux package management | Formula is generated from release checksums; verify it targets the desired release |
| [Nix flake](flake.nix) | Build from the pinned Nix configuration | `nix run github:UOR-Foundation/UORust -- --version` |
| Registry installation (`cargo install uorust` or `cargo binstall uorust`) | Not an established distribution channel | Do not install an unverified package by name. [#50](https://github.com/UOR-Foundation/UORust/issues/50) tracks publication and package ownership. Use tagged Git source instead. |

**Windows note:** The published [v0.4.0 assets](https://github.com/UOR-Foundation/UORust/releases/tag/v0.4.0) include Linux and macOS archives, **not** a Windows archive. The current [release workflow](.github/workflows/release.yml) requires all five platform builds, including Windows, before publication. This is a current source requirement, not evidence of a newly published Windows binary. Check the actual asset list for each version.

For implemented and conditional distribution checks (a green skipped publication step is not evidence of publication), see [`install.yml`](.github/workflows/install.yml) and [`release.yml`](.github/workflows/release.yml). Environment overrides for the install scripts include `UORUST_VERSION` and `UORUST_INSTALL_DIR`.

## Architecture

UORust follows the [Foundry](https://github.com/UOR-Foundation/foundry) pattern: propose a route, admit only supported evidence, then emit a checked projection.

```mermaid
flowchart TD
    A["Cargo workspace<br/>manifests · lockfile · source"] --> B["Ingest<br/>facts + source spans"]
    B --> C["Router<br/>model/routes.toml"]
    C --> D{"Admission"}
    D -->|"Supported and unambiguous"| E["Prism records<br/>multiple facets"]
    D -->|"Unknown / ambiguous / unsupported"| F["Typed refusals<br/>open claims / residue"]
    E --> G["Projected Prism project"]
    F --> G
    H["UORust's LexLean self-model<br/>app/"] --> I["Locked PrismPM SDK<br/>Lean verification"]
    G --> I
    I --> J["Verification evidence<br/>and explicit coverage frontier"]
```

| Boundary | Role | Authoritative sources |
| --- | --- | --- |
| Ingest and source identity | Read the workspace and preserve the origin of facts | [`ingest.rs`](crates/uorust/src/ingest.rs), [`facts.rs`](crates/uorust/src/facts.rs) |
| Routing | Determine the record kind and model facet | [`model/routes.toml`](model/routes.toml), [`route.rs`](crates/uorust/src/route.rs) |
| Admission and projection | Construct accepted records and expose refusal evidence | [`admit.rs`](crates/uorust/src/admit.rs), [`project.rs`](crates/uorust/src/project.rs) |
| Rust-to-LexLean behavior | Translate supported Rust behavior; retain residue for unsupported cases | [`lift.rs`](crates/uorust/src/lift.rs), [`frontier.toml`](frontier.toml) |
| Formal model | Define UORust's own model and route-table application | [`app/`](app), [`Routes.lex.tex`](app/src/Routes.lex.tex) |
| Acceptance | Validate locks, model, reproducibility, tests, proof and dependencies | [`Justfile`](Justfile), [`VERIFICATION.md`](VERIFICATION.md) |

The self-model and generated workspace projections are related, but distinct: proof of UORust's router does not automatically prove every program being modeled.

For behavior translation, the source-syntax path and the compiler's mid-level intermediate representation (MIR) path are distinct. The CLI exposes `mir`, `prove`, `embed`, `bridge` and `certify` operations; see the [CLI entrypoint](crates/uorust/src/main.rs) and [conformance contract](CONFORMANCE.md). A translated body, an independently verified theorem and an exported certified root are different evidence states.

## What the project contains

An output projection includes the Prism project configuration (`prismpm.toml` and `lexlean.toml`), facet modules and evidence describing admitted Rust facts. Depending on the source and selected workflow, the engine also reports lifted definitions and what remains outside the current proof frontier.

| Model facet | The questions it addresses |
| --- | --- |
| Architecture | What components, concerns, stakeholders, and dependencies exist? |
| Design | How do components, processes, calls, and states relate? |
| Features | What functions, interfaces, tests, and journeys are represented? |
| Behavior | Which functions are expressed as LexLean definitions, and which cannot yet be lifted? |
| Security | What capabilities, unsafe boundaries, threats, risks, and controls are observable? |
| Quality | Which quality requirements, lints, measurements, and portability constraints are present? |
| Release | Which packages, artifacts, and release properties are represented? |

These are modeling facets, **not promises that every real-world property can be inferred from source alone**. A generated model remains inspectable and its open claims remain visible.

## Routing and explicit refusals

The canonical [`model/routes.toml`](model/routes.toml) defines all route IDs, fact kinds, output record types, facets, and shared acceptance vectors. A few representative examples:

| Rust fact kind | Prism record | Facet |
| --- | --- | --- |
| `crate-bin-target` | `Foundation.Arch::Component` | Architecture |
| `pub-fn` | `Feature.calls` | Features |
| `error-enum` | `LexLean.inductive` | Behavior |
| `unsafe-block` | `Foundation.Sec::Threat` | Security |
| `lock-package` | `System.SpdxPackage` | Release |
| `state-enum` | `Foundation.Arch::UmlState` | Design |

Each request is a set of fact-classification tags, one per line. Two tags naming different routes are **ambiguous**, not silently assigned one route. Unknown kinds are refused; empty, oversized, invalid UTF-8, and blank-line requests return explicit errors.

The complete and up-to-date catalog belongs in the [route source](model/routes.toml), rather than a second manually maintained copy in this README. Both implementations are checked against that source by the conformance tests.

## Self-model and formal verification

UORust models its own architecture, feature journeys, behavior, security controls, quality requirements, design views, and release process in [`app/src/`](app/src). The browser-facing application uses the route table from that model. Visit the [UORust website](https://uor-foundation.github.io/UORust/) for the browser-facing application. Deployment availability is separate from source verification; consult the Pages workflow for deployment status.

The product documentation page is generated from the [application model](app/src) and the [experience configuration](model/experience.toml) by [the site generator](scripts/experience/site.py). The [Pages workflow](.github/workflows/pages.yml) checks repository identity, builds the pinned application, checks content and responsive rendering, and publishes only through its separate deployment job. Source inclusion is not a deployment receipt.

| Area | Model entrypoint |
| --- | --- |
| Architecture and relationships | [Architecture.lex.tex](app/src/Architecture.lex.tex) |
| Design and interactions | [Design.lex.tex](app/src/Design.lex.tex) |
| Features and journeys | [Features.lex.tex](app/src/Features.lex.tex) |
| Routing behavior and proofs | [Routes.lex.tex](app/src/Routes.lex.tex) |
| Security, threats, and controls | [Security.lex.tex](app/src/Security.lex.tex) |
| Quality requirements | [Quality.lex.tex](app/src/Quality.lex.tex) |
| Release and distribution | [Release.lex.tex](app/src/Release.lex.tex) |
| Page guide and response frame | [Guide.lex.tex](app/src/Guide.lex.tex), [Frame.lex.tex](app/src/Frame.lex.tex) |

The repository's [self-model generators](scripts/self-model) bind model records to source spans and identities. [Conformance tests](crates/conformance/tests/self_model.rs) reject drift. The locked SDK checks the applicable model, theorem, build and dependency contracts; generated projection coverage must still be assessed independently.

## Maturity, evidence, and limitations

| Boundary | What can be claimed | Where to verify |
| --- | --- | --- |
| Released | Versioned binaries and checksums exist for the platforms attached to a published release | [GitHub releases](https://github.com/UOR-Foundation/UORust/releases), [release workflow](.github/workflows/release.yml) |
| Required on PRs | The repository requires pinned-SDK acceptance; a missing or failed run does not establish acceptance | [Bootstrap workflow](.github/workflows/bootstrap.yml), [`just vv`](Justfile) |
| Modeled and checked | The registered routes, model facets, tests and specified proof claims have their corresponding verification paths | [CONFORMANCE.md](CONFORMANCE.md), [app/](app) |
| Measured, not complete | Not all source functions lift; residual, foreign and effect cases remain accounted for | [frontier.toml](frontier.toml), [lift verdicts](lift-verdicts.toml) |
| Under active development | More source constructs, foreign models, MIR semantics and certified translation are being integrated | [Open pull requests](https://github.com/UOR-Foundation/UORust/pulls), [open issues](https://github.com/UOR-Foundation/UORust/issues) |

A passing build or model check certifies **the checks it actually ran**, not an arbitrary Rust program's total correctness. There is no hidden fallback that upgrades a refusal into a verified claim.

## Development and acceptance

The acceptance boundary is **`just vv`**, executed inside the exact SDK image selected by [`prismpm.lock`](prismpm.lock). The [devcontainer](.devcontainer/devcontainer.json) and [bootstrap workflow](.github/workflows/bootstrap.yml) provide the canonical environments.

| Command | Purpose |
| --- | --- |
| `just vv` | Complete acceptance: formatting, model and template checks, self-model drift, Clippy, tests, dependency policy, app proof and UORust projection checks |
| `just app` | Check, build and verify UORust's LexLean model and application |
| `just model-write` | Regenerate [CONFORMANCE.md](CONFORMANCE.md) from the capability registers |
| `just self-model-write` | Regenerate the route-table and facet model outputs from their authoritative inputs |
| `just self-model-check` | Refuse drift in the committed self-model and generated artifacts |
| `just register` | Refresh the [lift frontier](frontier.toml) while refusing previously lifted functions that are no longer lifted |
| `just new-capability <ID> <level> <suite> "<statement>"` | Register a capability with its scenario and initial failing test |

For CI evidence see [Actions](https://github.com/UOR-Foundation/UORust/actions); for the precise contract, [VERIFICATION.md](VERIFICATION.md), [TEMPLATE-CONTRACT.md](TEMPLATE-CONTRACT.md), and [AGENTS.md](AGENTS.md).

**Do not** substitute a passing partial Rust test command for `just vv`. When an external SDK or platform dependency is unavailable, report that as a blocked verification leg, not as a successful full run.

## Releases and provenance

The published **[v0.4.0](https://github.com/UOR-Foundation/UORust/releases/tag/v0.4.0)** artifacts are the release discussed here. The release workflow builds archives, individual hashes and `SHA256SUMS`, and creates build-provenance attestations. A published archive is not automatically an independently verified installation. [#58](https://github.com/UOR-Foundation/UORust/issues/58) tracks the historical attestation lookup failure; do not treat v0.4.0 as newly verified under the Foundation signer.

### Release targets

The following is **generated by [`scripts/self-model/release.py`](scripts/self-model/release.py)** from the release workflow. Do not hand-edit this marked block; `just self-model-check` verifies its contents.

<!-- release-targets:begin (scripts/self-model/release.py) -->
| Target | Archive | Built on | Release waits for it |
| --- | --- | --- | --- |
| `x86_64-unknown-linux-gnu` | `uorust-x86_64-unknown-linux-gnu.tar.gz` | `ubuntu-24.04` | yes |
| `aarch64-unknown-linux-gnu` | `uorust-aarch64-unknown-linux-gnu.tar.gz` | `ubuntu-24.04-arm` | yes |
| `x86_64-apple-darwin` | `uorust-x86_64-apple-darwin.tar.gz` | `macos-15` | yes |
| `aarch64-apple-darwin` | `uorust-aarch64-apple-darwin.tar.gz` | `macos-15` | yes |
| `x86_64-pc-windows-msvc` | `uorust-x86_64-pc-windows-msvc.zip` | `windows-2025` | yes |
<!-- release-targets:end -->

This generated table describes the current workflow, not historical release availability. A target marked *no* would be non-blocking; all five rows currently say *yes*. Always consult the release's actual asset list.

### Verify an archive

For the historical Linux x86-64 archive, run these steps in a directory for downloaded artifacts. They describe the expected verification path, **not a currently successful provenance receipt**. GitHub has returned HTTP 404 for the historical attestation lookup. Stop if the digest or bundle retrieval fails; do not install the archive on the strength of a missing attestation.

```sh
gh release download v0.4.0 --repo UOR-Foundation/UORust \
  --pattern 'uorust-x86_64-unknown-linux-gnu.tar.gz' \
  --pattern SHA256SUMS

grep ' uorust-x86_64-unknown-linux-gnu.tar.gz$' SHA256SUMS | sha256sum --check

# Download the attestation bundle from the repository's current location.
gh attestation download uorust-x86_64-unknown-linux-gnu.tar.gz \
  --repo UOR-Foundation/UORust

# The downloaded bundle is named sha256:<archive digest>.jsonl on Linux.
archive_digest=$(sha256sum uorust-x86_64-unknown-linux-gnu.tar.gz | cut -d ' ' -f1)
gh attestation verify uorust-x86_64-unknown-linux-gnu.tar.gz \
  --bundle "sha256:${archive_digest}.jsonl" \
  --repo afflom/UORust \
  --signer-workflow afflom/UORust/.github/workflows/release.yml
```

The hash check compares the release archive with the published checksum list. The bundle is fetched using the repository's **current** location, but `--repo afflom/UORust` and `--signer-workflow afflom/UORust/.github/workflows/release.yml` deliberately verify the **historical signer identity recorded in the v0.4.0 certificate**. GitHub CLI checks `--repo` against the signed source repository identity, not just the download location. If GitHub no longer serves the historical attestation bundle after the transfer, report provenance verification as unavailable instead of silently weakening that identity check. Neither check replaces validation of the model generated from your own workspace.

The installation scripts in current main default to checksum verification; `UORUST_ATTESTATION=1` requests an additional provenance check. Inspect the exact installer revision and verify the intended release-workflow identity separately. The signer-binding correction is tracked in [#58](https://github.com/UOR-Foundation/UORust/issues/58). For a future Foundation-produced release, use its actual version, subject digest and verified Foundation signer, rather than applying the historical v0.4.0 identity to new artifacts.

## Documentation and repository map

| Where | What to find |
| --- | --- |
| [`crates/uorust/`](crates/uorust) | Rust CLI, ingest, routing, admission, behavior lifting, projection, tests |
| [`app/`](app) | UORust's own LexLean/Prism model and verified application |
| [`model/`](model) | Route table, capability IDs, authority, comparator and ledger registers |
| [`features/suites/`](features/suites) | Registered behavioral acceptance scenarios |
| [`crates/conformance/`](crates/conformance) | Repository and self-model conformance tests |
| [`crates/certified/`](crates/certified) | Generated/certified translator artifacts and manifests |
| [`site/`](site) and [`try/`](try) | Browser-facing route-table page and try experience |
| [`.github/workflows/`](.github/workflows) | Acceptance, Pages, release, installation, generation, certification workflows |

**Reference documents**

- [CONFORMANCE.md](CONFORMANCE.md): generated capability and acceptance evidence.
- [VERIFICATION.md](VERIFICATION.md): universal acceptance and SDK contract.
- [TEMPLATE-CONTRACT.md](TEMPLATE-CONTRACT.md): template-owned versus project-owned authority boundaries.
- [TEMPLATE-VERIFICATION.md](TEMPLATE-VERIFICATION.md): template's falsifiable verification evidence.
- [LANES.md](LANES.md): contributor and machine-lane workflow for evaluator development.
- [AGENTS.md](AGENTS.md): governing instructions for agents and contributors.
- [GOVERNANCE.md](GOVERNANCE.md): approval authority and policy amendment boundaries.
- [ARCHITECTURE_INDEX.md](ARCHITECTURE_INDEX.md): architecture ownership and accepted decision navigation.
- [Wayfinder roadmap](https://github.com/UOR-Foundation/UORust/issues/82): active implementation and admission tracking.
- [PrismPM documentation](https://github.com/UOR-Foundation/PrismPM/tree/main/docs/site): model format, facets and SDK.
- [LexLean](https://github.com/UOR-Foundation/LexLean): the model language and proof compilation toolchain.

## Contributing and governance

We welcome bug reports, reproduction cases, documentation improvements, and source-to-model coverage work. Start with [issues](https://github.com/UOR-Foundation/UORust/issues) and [pull requests](https://github.com/UOR-Foundation/UORust/pulls).

This repository follows [`uor/template-contract/1`](TEMPLATE-CONTRACT.md). Review [AGENTS.md](AGENTS.md) before changing behavior: new capabilities require registered IDs, acceptance scenarios and failing tests; generated evidence must be regenerated from its authoritative source; refusals must remain explicit. The full acceptance is `just vv` in the locked SDK. Do not modify the human-reviewed bootstrap trust root to make a proposed change pass.

Qortara Logic defines repository governance; UORust consumes its governed-work routing and lifecycle checks. Follow the managed instructions in [AGENTS.md](AGENTS.md), the accountable-owner approval rules in [GOVERNANCE.md](GOVERNANCE.md), and the [architecture owner register](docs/README.md). The product's model, tests and ratchets are acceptance evidence, not an alternate governance authority. Do not infer architecture approval where owner coverage is not established.

For security-sensitive discoveries, avoid posting exploit details or secrets in a public issue. Use an appropriate private maintainer contact or GitHub's private vulnerability-reporting surface if it is enabled.

## License

Dual licensed under [MIT](LICENSE-MIT) **or** [Apache-2.0](LICENSE-APACHE), at your option.
