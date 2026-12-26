Feature: Rust bulk calls with statistics
  The Rust tests are in tests/bulk_statistics.rs.

  Scenario: Statistics equal a second pass
    Given a column with failed rows
    When a Rust bulk call asks for the summary, limits and histogram
    Then each value is equal to a second pass over the stored results and the failed rows are counted and left out
    # test: statistics_equal_a_second_pass

  Scenario: Statistics without a stored column
    Given a result column that is absent
    When the Rust bulk call asks only for its statistics
    Then the statistics are the same as with the stored column and no allocation occurs
    # test: statistics_without_a_stored_column

  Scenario: No statistics leaves the call unchanged
    Given a Rust bulk call with no statistics
    When it runs
    Then its result bits and status codes are the same as before and docs/benchmarks.md records the slowdown
    # test: no_statistics_leaves_the_call_unchanged

  Scenario: Chunks continue the statistics
    Given the rows in chunks with their first row number
    When the statistics continue over the chunks
    Then they agree with one call and the row of the largest value is the row in the whole file
    # test: chunks_continue_the_statistics

  Scenario: Summary for each group
    Given a group number for each row
    When the Rust bulk call runs
    Then each group has the summary of its rows
    # test: summary_for_each_group

  Scenario: Four threads with merge
    Given rows divided over four threads
    When the four statistics are merged
    Then the counts and the extreme values with their rows equal those of one call and the mean and standard deviation agree within the test tolerance
    # test: four_threads_with_merge

  Scenario: Zero rows and all rows failed
    Given zero rows or a column in which all rows failed
    When the summary is requested
    Then the call completes, the count of good rows is zero, the failed rows are counted and no false mean, smallest or largest value is reported
    # test: zero_rows_and_all_rows_failed

  Scenario: New functions have their sources
    Given the new public Rust functions
    When the gate runs
    Then each has a References part in the rustdoc and a Sources line in docs/pages/functions.md
    # test: tools/gate.sh
