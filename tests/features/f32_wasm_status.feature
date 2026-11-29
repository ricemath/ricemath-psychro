Feature: f32 wasm exports and repository coverage
  Scenario: Export and call the f32 wasm functions
    Given the implemented f32 API
    When the built wasm exports are exercised against Rust f32 results
    Then all 45 f32 exports and supported SI and IP calls match Rust

  Scenario: Report consistent f32 coverage
    Given the implemented f32 API
    When the status generator reports coverage
    Then its f32 column matches STATUS.md for all 45 functions

  Scenario: Preserve the Python function inventory
    Given the installed Python package
    When its public function inventory is inspected
    Then its f64 functions remain available without f32 counterparts

  Scenario: Repository gate reports success
    Given the implemented f32 API
    When the existing repository gate runs
    Then it exits successfully and ends with GATE GREEN
