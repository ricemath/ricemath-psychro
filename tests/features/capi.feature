Feature: Generated native C interface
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
