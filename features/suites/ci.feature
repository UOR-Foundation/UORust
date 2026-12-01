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
  Scenario: Each delivery that scripts/ci/push.sh and scripts/ci/land-register.sh perform states one typed outcome as a producer claim, beside an unchanged exit status: a uor-delivery-outcome notice and a step-summary line whose JSON names the outcome, subject, base, head, remote, run, attempt and claim producer, every value escaped so no subject or branch injects a workflow command; the outcomes are modeled in model/ci-delivery-outcomes.toml, and a refused or failed delivery is stated as modeled REFUSED or FAILED
    Given the fixture CI-06 needs
    When the suite exercises CI-06
    Then Each delivery that scripts/ci/push.sh and scripts/ci/land-register.sh perform states one typed outcome as a producer claim, beside an unchanged exit status: a uor-delivery-outcome notice and a step-summary line whose JSON names the outcome, subject, base, head, remote, run, attempt and claim producer, every value escaped so no subject or branch injects a workflow command; the outcomes are modeled in model/ci-delivery-outcomes.toml, and a refused or failed delivery is stated as modeled REFUSED or FAILED
