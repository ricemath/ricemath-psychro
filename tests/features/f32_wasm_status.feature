Feature: Native C and f32 wasm exports and repository coverage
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

  Scenario: Generated files are current and stale files are reported
    Given the existing f64 SI and IP APIs
    When the native C generator is checked including changed copies
    Then every stale generated file is named with exit status one

  Scenario: Both precisions compile and run as strict C99
    Given the built native C library
    When the C99 smoke program is compiled and run
    Then its f64 and f32 calls and error checks pass

  Scenario: Errors preserve all caller outputs
    Given the built native C library
    When invalid inputs and null bundle outputs are passed to the C API
    Then error positions and kinds match and no output is changed

  Scenario: The header describes the entire native API and compiles as C++11
    Given the built native C library
    When the native header is compared with the specs and Rust signatures
    Then each precision and variant has its declaration and exact spec citations
    And the header compiles with C++11 warnings as errors
