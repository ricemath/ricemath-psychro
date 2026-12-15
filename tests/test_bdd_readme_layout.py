"""README layout checks: summary tables with four or more columns are lists; requires pytest-bdd.

The former tables are read from git history: the README before and after the conversion commit.
So a later edit of the README does not break the comparisons.
"""

import importlib
import pathlib
import re
import subprocess

bdd = importlib.import_module("pytest_bdd")
ROOT = pathlib.Path(__file__).resolve().parent.parent
bdd.scenarios("features/readme_layout.feature")

# The header rows of the two converted tables.
HEADERS = (
    "| Function | Returns (units) | Main inputs in parameter order (units) "
    "| Note and availability |",
    "| Batch function | Returns or writes (units) | Main inputs (units) | Note |",
)
LINK = re.compile(r"\[(?P<name>`[^`]+`)\]\((?P<target>#[^)]+)\)")


def git(*args: str) -> str:
    """Run one bounded read-only git command."""
    return subprocess.run(
        ["git", *args], cwd=ROOT, capture_output=True, text=True, timeout=30, check=True
    ).stdout


def versions() -> tuple[str, str]:
    """Return the README before and after the conversion."""
    head = git("show", "HEAD:README.md")
    if HEADERS[0] in head:  # The conversion is not committed yet.
        return head, (ROOT / "README.md").read_text()
    commit = git("log", "-1", "--format=%H", "-S", HEADERS[0], "--", "README.md").strip()
    return git("show", f"{commit}^:README.md"), git("show", f"{commit}:README.md")


def split_tables(text: str) -> tuple[list[list[str]], str]:
    """Return the cells of each former summary row, and the text without those tables."""
    rows, rest, inside = [], [], False
    for line in text.splitlines():
        if line in HEADERS:
            inside = True
            rest.append("<summary>")
        elif inside and line.startswith("|"):
            if not line.startswith("|---"):
                rows.append([cell.strip() for cell in line.strip("|").split("|")])
        else:
            inside = False
            rest.append(line)
    return rows, "\n".join(rest)


def item(cells: list[str]) -> str:
    """Write one row (name, returns, inputs, note) as a list item."""
    name, returns, inputs, note = cells
    text = f"- {name}: returns {returns}"
    if inputs:
        text += f"; inputs {inputs}"
    text = text.rstrip(".") + "."
    if note not in ("", "-"):
        text += f" {note.rstrip('.')}."
    return text


def former_rows() -> list[list[str]]:
    """Read the rows of the former tables."""
    rows = split_tables(versions()[0])[0]
    assert rows
    return rows


# New step: read the current page, so a new wide table fails.
@bdd.given("the README", target_fixture="page")
def readme() -> str:
    """Read the current README."""
    return (ROOT / "README.md").read_text()


# New step: count the columns of each table from its delimiter row.
@bdd.when("every Markdown table is listed", target_fixture="widths")
def table_widths(page: str) -> list[int]:
    """Return the column count of every table."""
    delimiter = re.compile(r"^\s*\|?(\s*:?-+:?\s*\|)+(\s*:?-+:?\s*)?$")
    return [
        len(line.strip().strip("|").split("|"))
        for line in page.splitlines()
        if "|" in line and delimiter.match(line)
    ]


# New step: state the width limit of the task.
@bdd.then("no table has four or more columns")
def narrow(widths: list[int]) -> None:
    """Require every table to have fewer than four columns."""
    assert widths and max(widths) < 4, widths


# New step: select the former rows whose name is a link.
@bdd.given("the former summary-table rows with a link", target_fixture="rows")
def linked_rows() -> list[list[str]]:
    """Return the linked rows."""
    return [row for row in former_rows() if LINK.fullmatch(row[0])]


# New step: select the former rows whose name has no link.
@bdd.given("the former summary-table rows without a link", target_fixture="rows")
def unlinked_rows() -> list[list[str]]:
    """Return the rows without a link."""
    return [row for row in former_rows() if not LINK.fullmatch(row[0])]


# New step: take every former row for the text comparison.
@bdd.given("all former summary-table rows", target_fixture="rows")
def all_rows() -> list[list[str]]:
    """Return every former row."""
    return former_rows()


# New step: find the single new list item of each former row.
@bdd.when("each row is read in the converted README", target_fixture="pairs")
def read_items(rows: list[list[str]]) -> list[tuple[list[str], str]]:
    """Pair each row with its list item."""
    assert rows
    lines = versions()[1].splitlines()
    pairs = []
    for row in rows:
        found = [line for line in lines if line.startswith(f"- {row[0]}: returns ")]
        assert len(found) == 1, (row[0], found)
        pairs.append((row, found[0]))
    return pairs


# New step: compare the anchor and the item form with the old row.
@bdd.then("it is a list item whose anchor is the old link target")
def linked(pairs: list[tuple[list[str], str]]) -> None:
    """Check the form and the anchor."""
    for row, line in pairs:
        target = LINK.fullmatch(row[0])["target"]
        assert LINK.match(line[2:])["target"] == target
        assert line == item(row)


# New step: an unlinked name stays unlinked.
@bdd.then("the name is written without a link")
def unlinked(pairs: list[tuple[list[str], str]]) -> None:
    """Check that the name is plain code text."""
    for row, line in pairs:
        assert line.startswith(f"- `{row[0].strip('`')}`: returns ")
        assert "](" not in line.split(": returns ")[0]
        assert line == item(row)


# New step: every cell must survive, with only a final full stop allowed to merge.
@bdd.then("every non-empty cell text is in its item")
def kept(pairs: list[tuple[list[str], str]]) -> None:
    """Check that no row text was lost and no full stop was doubled."""
    for row, line in pairs:
        for cell in row:
            assert cell in ("", "-") or cell.rstrip(".") in line, (cell, line)
        assert ".." not in line, line


# New step: no former row has empty inputs, so use a synthetic row for this edge case.
@bdd.given("a row with an empty inputs cell", target_fixture="row")
def no_inputs() -> list[str]:
    """Return a row without inputs."""
    return ["`name`", "value", "", "Note."]


# New step: no former row has an empty note, so use a synthetic row for this edge case.
@bdd.given(bdd.parsers.re(r'a row with the note "(?P<note>.*)"'), target_fixture="row")
def with_note(note: str) -> list[str]:
    """Return a row with the given note."""
    return ["`name`", "value", "`x`.", note]


# New step: apply the list-item rule that the README comparisons use.
@bdd.when("the row is written as a list item", target_fixture="written")
def write_item(row: list[str]) -> str:
    """Write the row."""
    return item(row)


# New step: observe that the inputs part is left out.
@bdd.then("the item has no inputs part")
def without_inputs(written: str) -> None:
    """Check the item without inputs."""
    assert written == "- `name`: returns value. Note."


# New step: observe that the note is left out without a doubled full stop.
@bdd.then("the item ends after the inputs with one full stop")
def without_note(written: str) -> None:
    """Check the item without a note."""
    assert written == "- `name`: returns value; inputs `x`."


# New step: load both versions for the unchanged-text comparison.
@bdd.given("the README before the conversion", target_fixture="both")
def both_versions() -> tuple[str, str]:
    """Return the two versions."""
    return versions()


# New step: replace each old table and each new list with the same marker.
@bdd.when("the converted tables are removed from both versions", target_fixture="remainders")
def remainders(both: tuple[str, str]) -> tuple[str, str]:
    """Remove the old tables from one version and the new items from the other."""
    rows, before = split_tables(both[0])
    items = {item(row) for row in rows}
    after, previous = [], False
    for line in both[1].splitlines():
        current = line in items
        if not current:
            after.append(line)
        elif not previous:
            after.append("<summary>")
        previous = current
    return before, "\n".join(after)


# New step: headings, anchors, input lists and other text must be the same.
@bdd.then("the remaining text is identical")
def identical(remainders: tuple[str, str]) -> None:
    """Compare the remaining text."""
    assert remainders[0] == remainders[1]
