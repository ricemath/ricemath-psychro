Feature: Rust f32 API
  Scenario: Public f32 API matches the f64 function inventory
    Given the existing f64 SI and IP APIs
    When a consumer compiles against the corresponding f32 modules
    Then the public f32 inventory matches the f64 API

  Scenario: Round once after the f64 computation
    Given valid f32 inputs and a spec with no precision exception
    When the f32 functions run
    Then every numeric output matches final rounding of the widened f64 computation

  Scenario: Domain errors match at f32 boundaries
    Given representable f32 inputs at domain boundaries
    When both APIs receive the same values
    Then their domain errors match including adjacent f32 values

  Scenario: Document the f32 API decision and rounding rule
    Given the implemented f32 API
    When its documentation is checked
    Then the S13 decision and final rounding contract are documented
