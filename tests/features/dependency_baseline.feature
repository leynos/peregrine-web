Feature: Dependency baseline contract
  Contributors learn at test time when a dependency change needs review.

  Scenario: A recorded caret dependency passes
    Given a manifest declaring dependency "bytes" with requirement "1.12.1"
    And a baseline record for dependency "bytes" used by "src"
    When the dependency baseline is checked
    Then the check passes

  Scenario: An unrecorded dependency is reported
    Given a manifest declaring dev-dependency "insta" with requirement "1.49.0"
    And no baseline record for dev-dependency "insta"
    When the dependency baseline is checked
    Then the check fails naming dev-dependency "insta" as unrecorded

  Scenario: A non-caret requirement is rejected
    Given a manifest declaring dependency "http" with requirement "~1.5.0"
    And a baseline record for dependency "http" used by "src"
    When the dependency baseline is checked
    Then the check fails naming dependency "http" with requirement "~1.5.0"

  Scenario: An optional dependency requires the feature matrix
    Given a manifest declaring dependency "bytes" as optional
    And a baseline record for dependency "bytes" used by "src"
    When the dependency baseline is checked
    Then the check fails citing the feature-matrix rule in design section 11
