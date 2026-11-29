Feature: f32 fixture replay
  Scenario: Generate the larger tolerance for f32
    Given specs with both f64-dominant and f32-ULP-dominant tolerances
    When tools/oracle/specgen.py generates the specs
    Then every generated spec contains an f32 tolerance
    And the tolerance used for each reference value is the greater of the f64 tolerance and two f32 ULPs

  Scenario: Replay every existing row in both precisions
    Given the existing fixture inventory
    When fixture replay runs
    Then every row exercises its f32 function at its spec f32 tolerance
    And the f64 replay still runs and the fixture file inventory is unchanged

  Scenario: Detect out-of-tolerance results and verify expected errors
    Given the existing fixture inventory
    When f32 replay checks a row with a numeric mismatch beyond its f32 tolerance and a row with an expected error
    Then replay reports a failure for the mismatched row
    And replay checks the returned error against the expectation
