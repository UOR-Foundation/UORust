# Template contract 2: migration impact assessment

Status: **assessment only.**

- UORust stays on contract 1 (`uor/template-contract/1`).
- No locked file is changed.
- #69 has no explicit owner decision on either the migration or the narrower
  contract-1 lock exception.

The two revisions compared:

- **UORust:** `8ac55497`. Its `template.lock` pins template
  `6f50ae5c2e690ae3327d1ec003168a47b56da62a`, schema `uor/template-lock/1`.
- **Template:** `UOR-Foundation/template` main at
  `7bac617a78a1f8cf8a855409400baa0d76dd3f7d`, a shallow read.

## What contract 2 is

The definitions are in these template files at `7bac617`:

- `template-contract.json`: schema `uor/template-contract/2`, version 2.0.0.
- `TEMPLATE-CONTRACT.md` (blob `3bd39949`).
- `AGENTS.md` (blob `ad03351af0474bddb606ad56e97b9bc0f18b2238`).
- `VERIFICATION.md` (blob `830b656d`).
- `template.lock`, schema `uor/template-lock/2`, BLAKE3.

> Contract 2 is the standalone frame: a repository made from this template
> needs only `prism-code` to check, build and verify it. It carries no SDK
> container lock, no devcontainer, no GitHub workflow and no Rust tooling.
> (TEMPLATE-CONTRACT.md:8-10)

| Universal file | Contract 1 (today) | Contract 2 |
| --- | --- | --- |
| `.devcontainer/devcontainer.json` | locked | dropped from policy; no repository-owned replacement offered |
| `.github/workflows/bootstrap.yml` | locked | dropped; the template carries no workflow |
| `prismpm.lock` (SDK image digest) | locked | dropped |
| `AGENTS.md` | locked, contract-1 text | locked, new text: R3/R5 reworded for theorems and vectors; `prism-code check` is the acceptance boundary |
| `VERIFICATION.md` | locked | locked, new text: one command, no container |
| `template-contract.json` | schema /1 | schema /2 |
| `template.lock` | sha256, with `sdk_image` and `template_revision` | BLAKE3; no SDK image, no template revision |

Registers can keep `spec = "template/1"`. Contract 2 still admits it with
contract 1's R3, a test named for the ID (TEMPLATE-CONTRACT.md:47-48).

## The acceptance-boundary conflict

Contract 2 allows project gates that strengthen `prism-code check`
(AGENTS.md:35-38). It also says:

> Use PrismPM only through `prism-code` … It runs LexLean and Lean's kernel in
> its own process, with no container, toolchain, server or network.
> (AGENTS.md:45-47)
>
> Do not add a vendored, submodule, path, Git, host-tool, container or
> workflow-only implementation of prism-code behavior. (AGENTS.md:48-49)

UORust's boundary is `just vv` inside the digest-pinned SDK image. `just vv`
calls `prismpm` directly at Justfile:25-27 (`template check`, `lock check`),
:56 (`--project app verify`) and :65-73 (fixture checks). GOVERNANCE.md:7
requires exactly that before merge.

What the text settles:

- **Permitted:** keeping `just vv` as an extra gate.
- **Not permitted by the text:** keeping its in-container `prismpm` calls.
- **Not settled by the text:** whether container use of the other SDK tools
  (`cargo`, `cargo-deny`, `lexlean`) counts as "implementation of prism-code
  behavior". That is an owner interpretation.

The #69 comment's claim checks out against the template HEAD blob above, with
one nuance. "No container" at :47 describes prism-code. The prohibition at
:48 is scoped to implementations of prism-code behavior.

## Impact on UORust's acceptance infrastructure

| Item | Under contract 2 | Work it forces |
| --- | --- | --- |
| `just vv`: fmt-check, model, template-check, self-model-check, lint, test, deny, app, uorust | Allowed as a strengthening gate; no longer the boundary | `template-check` becomes `prism-code check`. `app` and the fixture recipes must call PrismPM through prism-code or be ruled lawful. Whether `prismpm template check` accepts the /2 schema is NOT VERIFIED |
| `prism-factory/graph.toml` `sdk` obligations and set | Depend on `prismpm.lock`, which is no longer template policy | `prismpm.lock` stays as a repository-owned lock only if the owner rules the SDK container lawful |
| `bootstrap.yml`, including amd64+arm64 native acceptance on main and tags | Neither required nor forbidden; repository-owned | It becomes project-owned, and its in-container `prismpm` steps carry the conflict above |
| `xtask audit-bootstrap` (`xtask/src/bootstrap.rs`) | Hard-codes the seven contract-1 paths (:8-16), schema /1 (:221-224), lock /1 with `sdk_image` and `template_revision` (:536-547), and sha256 | It fails immediately on contract-2 files. It needs a rewrite, keeping its planted defects for native coverage, floating actions, shallow checkout and buildx. Contract 2 still requires planted defects for every gate (AGENTS.md:57-61) |
| `template-update.yml` | The template has no `bootstrap.yml` or `bootstrap/render.mjs` | It breaks. Updates arrive as prism-code releases instead |
| `GOVERNANCE.md:7` ("passes just vv in the pinned SDK image") | Conflicts with the new universal `AGENTS.md` boundary | The owner amends it or records the gate relationship |
| Draft-gate goal behind #69 | Possible as a repository-owned workflow change | It is reachable without migrating: a narrow, recorded contract-1 lock exception for `bootstrap.yml` gives the same draft refusal |

Whether `prism-code` (template `check.yml` pins `prism-code@0.11.0`) can check
UORust at all is NOT VERIFIED here. Template PR #102, the draft-gate
implementation #69 cites, was not accessible from this session.

## Preserving full `just vv` qualification through a migration

If the owner chooses contract 2, this keeps the nine obligations as the merge
gate:

1. **Run both.** Run `prism-code check` as the new boundary and keep `just vv`
   in the pinned SDK as a required strengthening gate. That is only possible
   once the owner rules (or the template is revised to say) that a
   repository-owned SDK container for non-prism-code tools, and PrismPM
   through prism-code inside it, are lawful under AGENTS.md:45-49.
2. **Move the dropped files.** `prismpm.lock`, `.devcontainer/` and
   `bootstrap.yml` move from `template.lock` to a project-owned lock that
   `xtask audit-bootstrap` binds. They keep their digest pins and planted
   defects.
3. **Rewrite `xtask audit-bootstrap`** for schema /2 and BLAKE3, keeping every
   planted-defect test that is not specific to contract 1.
4. **Replace `template-update.yml`** with a prism-code release pin, updated
   through a reviewed pull request.
5. **Amend GOVERNANCE.md** in the same owner-approved pull request.
6. **Qualify the migration** like any other change: exact-head `just vv` on
   amd64 and arm64, Qortara `check all`, independent review and owner
   approval.

## Recommendation

**Stay on contract 1.**

- Contract 2 as written conflicts with UORust's acceptance boundary. It also
  removes the digest-pinned SDK, the native-architecture workflow and the
  template-update path from template policy, without a replacement.
- The draft-gate saving that motivated #69 needs only the narrow contract-1
  exception already requested there.
- Reopen contract 2 when either the template expressly permits a
  repository-owned SDK gate beside `prism-code check`, or a replacement
  boundary is shown to have full acceptance parity with `just vv`.

## Owner decisions needed

- How AGENTS.md:45-49 applies to UORust's SDK gates.
- Contract 1 with the draft-gate exception, or migration.
- The status of the three dropped files.
- The GOVERNANCE.md:7 amendment, if migrating.
- What replaces `template-update.yml`.
