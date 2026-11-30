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

  @CI-04 @build
  Scenario: Automated producer outputs are delivered only as one bot pull request per producer, never merged by the adapter: a credential-free manifest binds one deterministic commit to its base, producer and run, the trusted delivery job refuses with modeled DELIVERY_REFUSED any path outside the producer's model/delivery.toml writes or under its forbidden paths, any link, executable, tampered or non-canonical manifest, bundle or source mismatch, supersedes a stale base, suppresses a duplicate, refuses a second open pull request, fails a race on its delivery branch with DELIVERY_RACED, and stops at a fixed point of its own merged delivery
    Given the fixture CI-04 needs
    When the suite exercises CI-04
    Then Automated producer outputs are delivered only as one bot pull request per producer, never merged by the adapter: a credential-free manifest binds one deterministic commit to its base, producer and run, the trusted delivery job refuses with modeled DELIVERY_REFUSED any path outside the producer's model/delivery.toml writes or under its forbidden paths, any link, executable, tampered or non-canonical manifest, bundle or source mismatch, supersedes a stale base, suppresses a duplicate, refuses a second open pull request, fails a race on its delivery branch with DELIVERY_RACED, and stops at a fixed point of its own merged delivery
