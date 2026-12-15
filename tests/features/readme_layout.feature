Feature: README summary tables are lists

  Scenario: No wide summary table
    Given the README
    When every Markdown table is listed
    Then no table has four or more columns

  Scenario: Row with link becomes list item
    Given the former summary-table rows with a link
    When each row is read in the converted README
    Then it is a list item whose anchor is the old link target

  Scenario: Row without link
    Given the former summary-table rows without a link
    When each row is read in the converted README
    Then the name is written without a link

  Scenario: Empty inputs cell
    Given a row with an empty inputs cell
    When the row is written as a list item
    Then the item is "- `name`: returns value. Note."

  Scenario Outline: Empty note
    Given a row with the note "<note>"
    When the row is written as a list item
    Then the item is "- `name`: returns value; inputs `x`."

    Examples:
      | note |
      |      |
      | -    |

  Scenario: Every row text is kept
    Given all former summary-table rows
    When each row is read in the converted README
    Then every non-empty cell text is in its item

  Scenario: Other text unchanged
    Given the README before the conversion
    When the converted tables are removed from both versions
    Then the remaining text is identical
