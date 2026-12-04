Feature: ci

  @CI-01 @build
  Scenario: PR impact reporting evaluates exact base/head Git changes using a trusted-base classifier and factory input graph; passive documentation is distinguished from model inputs, while missing, renamed or nonregular evidence never authorizes skipping native acceptance
    Given the fixture CI-01 needs
    When the suite exercises CI-01
    Then PR impact reporting evaluates exact base/head Git changes using a trusted-base classifier and factory input graph; passive documentation is distinguished from model inputs, while missing, renamed or nonregular evidence never authorizes skipping native acceptance

  @CI-02 @build
  Scenario: Trusted-base PR qualification planning resolves the normative just vv recipe and factory dependency graph to a deterministic per-obligation selection, expanding dependent checks, refusing unknown or policy changes with full execution, and never granting merge acceptance from an advisory plan; the CI-02 suite emits modeled CI_COMPONENT_CONTROLS_INCOMPLETE on skipped, missing, failed or unexecuted controls; component execution emits modeled CI_COMPONENT_REFUSED on unverified evidence and CI_COMPONENT_FAILED on failing selected components
    Given the trusted-base factory graph and exact base/head Git revision comparison
    When the suite exercises CI-02
    Then the selected just vv constituent obligations match the factory input closure
    And an unknown, unsafe or changed trust policy routes to the full set
    And the advisory selection never claims merge qualification
    And an empty, skipped, failed or missing CI-02 control suite refuses with CI_COMPONENT_CONTROLS_INCOMPLETE
    And stale head, dirty checkout, missing Git evidence and failed components emit modeled CLI refusals

  @CI-03 @build
  Scenario: Crate shard artifacts enter the crates merge only for the planned crate each artifact's name designates, as that crate's flat register files written by uorust crate at the planned version and its own attempt; an unplanned, traversing, linked, nonregular, oversize or mislabeled artifact is refused with modeled CI_ARTIFACT_REFUSED after the admitted crates land, and every admitted byte is recorded with its SHA-256 in a receipt
    Given the fixture CI-03 needs
    When the suite exercises CI-03
    Then Crate shard artifacts enter the crates merge only for the planned crate each artifact's name designates, as that crate's flat register files written by uorust crate at the planned version and its own attempt; an unplanned, traversing, linked, nonregular, oversize or mislabeled artifact is refused with modeled CI_ARTIFACT_REFUSED after the admitted crates land, and every admitted byte is recorded with its SHA-256 in a receipt

  @CI-05 @build
  Scenario: Generate's regeneration decision is observed in shadow while every writer still runs: before the writers the CI Guard kernel's prediction is recorded from the checkout's commit and tree, the brand authority checked against the website's main by exact ref, the committed outputs, the SDK image and platform and the recipe, and a prior receipt verified against that run's provider metadata; after them the actual outcome and any false eligible prediction are recorded, and no step reads the prediction
    Given the fixture CI-05 needs
    When the suite exercises CI-05
    Then Generate's regeneration decision is observed in shadow while every writer still runs: before the writers the CI Guard kernel's prediction is recorded from the checkout's commit and tree, the brand authority checked against the website's main by exact ref, the committed outputs, the SDK image and platform and the recipe, and a prior receipt verified against that run's provider metadata; after them the actual outcome and any false eligible prediction are recorded, and no step reads the prediction

  @CI-06 @build
  Scenario: Each delivery that scripts/ci/push.sh and scripts/ci/land-register.sh perform states one typed outcome as a producer claim, beside an unchanged exit status: a uor-delivery-outcome notice whose JSON names, in order, the outcome, then push.sh's subject, base, head, remote, run and attempt or land-register.sh's crate, measured commit, head, MIR key, run and attempt, then claim producer, push.sh escaping every value so no subject or branch injects a workflow command and land-register.sh stating only fixed words, commits, a crate name and a key; and the step-summary line delivery outcome (producer claim) followed by the outcome; the outcomes are modeled in model/ci-delivery-outcomes.toml, and a refused or failed delivery, including a failed refreshed MIR key lookup and a failed ledger record of the refreshed census, is stated as modeled REFUSED or FAILED, its exit status unchanged
    Given the fixture CI-06 needs
    When the suite exercises CI-06
    Then Each delivery that scripts/ci/push.sh and scripts/ci/land-register.sh perform states one typed outcome as a producer claim, beside an unchanged exit status: a uor-delivery-outcome notice whose JSON names, in order, the outcome, then push.sh's subject, base, head, remote, run and attempt or land-register.sh's crate, measured commit, head, MIR key, run and attempt, then claim producer, push.sh escaping every value so no subject or branch injects a workflow command and land-register.sh stating only fixed words, commits, a crate name and a key; and the step-summary line delivery outcome (producer claim) followed by the outcome; the outcomes are modeled in model/ci-delivery-outcomes.toml, and a refused or failed delivery, including a failed refreshed MIR key lookup and a failed ledger record of the refreshed census, is stated as modeled REFUSED or FAILED, its exit status unchanged

  @CI-07 @build
  Scenario: A pull request into main runs the translator ratchet before merge in one read-only job of certified.yml: the checkout is bound as GitHub's prospective merge commit whose first parent is the event's base and second the event's head, each a full commit id in the history, a changed SDK image or Rust toolchain between base and merge is refused with modeled CI_RATCHET_BOUNDARY_REFUSED, any other binding failure with CI_RATCHET_BINDING_REFUSED, and a base or merge without a readable register or manifest with CI_RATCHET_EVIDENCE_REFUSED before anything is built; the merge's source-generated register is measured against the base's, never the head's own or its fork point's, and every export, diagnosis, land and gate job refuses the pull_request event
    Given a fixture history whose main moved after the pull request forked, GitHub's test merge of it, certified.yml and the Justfile's ratchet recipe
    When the suite exercises CI-07
    Then a revision not named by its full id, a checkout other than the merge, swapped or fork-point parents, a changed checkout, a changed SDK image or toolchain, and a missing or unreadable register or manifest are each refused with their modeled code
    And the strict ratchet refuses a base without its evidence before it builds anything, compares the base's own register otherwise, and main's ratchet keeps its fallback
    And a merge whose sides each pass against their own parents is refused when it grows the translator past the base
    And every job other than pr-ratchet refuses the pull_request event and pr-ratchet holds contents: read alone with no persisted credential

  @CI-08 @build
  Scenario: The ordinary generated-output proposal components package and independently validate only modifications to their exact permitted files, binding the base and direct single-parent candidate to Git objects, the manifest to an externally authenticated digest and the archive inventory and bytes to that diff; stale bases, invalid commit history, protected paths, nonregular files, duplicate manifest keys and mismatched claims or bytes are refused; the components do not authenticate the provider, write a ref, create a pull request or grant acceptance
    Given real Git histories and inert proposal archives
    When the suite exercises CI-08
    Then producer and validator agree on deterministic exact-commit output and no-change results
    And protected paths, stale bases, invalid history, links, forged claims, duplicate manifest keys and altered archive bytes are refused
    And all eleven local controls run and pass, without claiming provider authentication or admission

  @CI-09 @build
  Scenario: The ordinary proposal custody component checks externally supplied protected producer policy and provider-shaped run and attempt metadata against the current base, verifies repository, workflow, artifact identity and digest, and reads only the bounded manifest and payload entries of the archive; mismatches and unsafe entries are refused; this local component does not authenticate a provider, establish attempt-specific producer authority, reserve a replay identity, write a ref, or grant acceptance
    Given provider-shaped offline metadata and actual outer ZIP archives
    When the suite exercises CI-09
    Then wrong repository, workflow, attempt, base, failed run, artifact identity and digest are refused
    And additional archive paths, links and oversize manifests are refused
    And all twelve controls run and pass without claiming live authentication or admission

  @VR-01 @build
  Scenario: The workspace frontier of the merge can only improve on the bound base's
    Given the lift registers the strict ratchet generated from the bound base's and the prospective merge's sources, and certified.yml's pr-ratchet job
    When the suite exercises VR-01
    Then fewer lifted functions, more residue functions and more unlifted functions are each refused with CI_RATCHET_FRONTIER_REFUSED even when another measure improves
    And an absent, unreadable, uncounted, empty or misstated register on either side is refused with CI_RATCHET_FRONTIER_EVIDENCE_REFUSED and never passes
    And the comparison runs only after the binding is verified again, in the pr-ratchet job after the strict ratchet, with its permissions unchanged
    And disabling any one of the comparisons or evidence checks is caught by a planted-defect control
    And a lifted function of the base that the merge does not lift is refused listed or not, and only the functions the merge's exception inventory lists for VR-01 by exact path are left out of the counts, so an unlisted new function still fails and a stale, lifted, pattern, count, unbounded or prematurely dropped entry is refused
