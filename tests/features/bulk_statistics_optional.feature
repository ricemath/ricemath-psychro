Feature: Bulk statistics as optional arguments in R, MATLAB and Fortran
  The language tests are r/tests/testthat/test-bulk.R, matlab/tests/test_bulk.m and
  fortran/test/bulk_stats.f90; the gate runs the first two. The Rust test project
  tests/bulk_statistics_docs.rs (module bulk_statistics_optional) checks that they cover each scenario and that the documents
  name the new items (Rust test project: no step module).

  Scenario: Statistics agree with Rust
    Given the rows of a counter, with every 7th row failing, as in capi/tests/stats.c
    When the statistics are asked for in R, MATLAB and Fortran
    Then count, failed rows, mean, standard deviation, extremes with rows, limits, histogram and groups agree with a second pass over the results
    # test: statistics_agree_with_rust

  Scenario: Present bulk call is unchanged
    Given the plain C batch functions and the new bulk calls of R, MATLAB and Fortran
    When a call gives no statistics option
    Then it gives the columns only and the plain C batch functions are not changed
    # test: present_bulk_call_is_unchanged

  Scenario: Merge of two parts
    Given the rows split into two parts, one of them possibly empty
    When the two statistics results are merged in each of the three languages
    Then the merged named fields equal the result of one call over all rows
    # test: merge_of_two_parts

  Scenario: Status codes of the C library
    Given an input that the C library rejects
    When the bulk call of each language gets it with statistics
    Then the call reports the status code of the C library
    # test: status_codes_of_the_c_library

  Scenario: Documents name the new items
    Given the changed repository
    When the documents and the facts are read
    Then they name the new functions and the languages that are missing
    # test: documents_name_the_new_items
