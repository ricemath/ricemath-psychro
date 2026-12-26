Feature: Documents of the bulk statistics
  The tests are in tests/bulk_statistics_docs.rs (Rust test project: no step module).

  Scenario: Guide example runs
    Given docs/guide/bulk-data.md
    When the gate runs its example
    Then the example completes and its statistics equal the output shown in the guide
    # test: guide_example_runs

  Scenario: Guide has all parts
    Given docs/guide/bulk-data.md
    When its text is examined
    Then it has parts for one column, failed rows, chunks, threads and statistics and the three plain statements
    # test: guide_has_all_parts

  Scenario: Facts agree with the code
    Given docs/bulk-facts.json
    When tools/check_bulk_facts.py compares it with the code
    Then the counts, the languages and the statistics agree
    # test: facts_agree_with_the_code

  Scenario: Wrong count fails the check
    Given a temporary copy of docs/bulk-facts.json with a wrong function count
    When the gate check reads the copy
    Then the check fails and its message shows the expected and the found count
    # test: wrong_count_fails_the_check

  Scenario: Measured entries are complete
    Given docs/bulk-facts.json
    When its measured entries are read
    Then each has the function name, the rows and a positive ns for the loop and the bulk call, and there is no machine name
    # test: measured_entries_are_complete

  Scenario: Each function shows its sources
    Given the new public functions of the bulk statistics
    When docs/pages/functions.md and the spec file are examined
    Then there is a Sources line and a citations entry with locator and read
    # test: each_function_shows_its_sources

  Scenario: User pages describe the statistics
    Given README.md, CHANGELOG.md and the Rust, C and Python pages
    When they are examined
    Then each one describes the bulk statistics
    # test: user_pages_describe_the_statistics
