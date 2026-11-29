Feature: Portable psychrometric math
  Scenario: All transcendental calls use the portable math boundary
    Given the implemented psychrometric core
    When the math boundary check runs
    Then no core source bypasses the private math module

  Scenario: Existing fixture tolerances hold
    Given the implemented psychrometric core
    When fixture replay runs
    Then all fixture rows pass the existing tolerances

  Scenario: Fixture outputs retain their exact bits
    Given the implemented psychrometric core
    When the fixture output hash check runs
    Then both precisions match the committed output hash
    And the portable bit contract is documented
