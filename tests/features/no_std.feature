Feature: Embedded psychrometric use
  Scenario: The core and f32 usage crate build without an operating system
    Given the implemented psychrometric core
    When the no_std library and f32 usage crate are built
    Then the no_std error and fixture checks pass
    And embedded usage is documented
    And the embedded gate builds only the isolated usage crate and library

  Scenario: Default std behavior remains compatible
    Given the existing fixture inventory
    When fixture replay runs
    Then all fixture rows pass the existing tolerances
    And the default error implements std Error
