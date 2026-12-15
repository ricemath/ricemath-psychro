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

# pytest-bdd calls the steps through their decorators; this list tells vulture they are used.
__all__ = [
    "former_rows",
    "identical",
    "narrow",
    "pairs_match",
    "read_items",
    "remainders",
    "synthetic_row",
    "table_widths",
    "written_is",
]

# The header rows of the two converted tables.
HEADERS = (
    (
        "| Function | Returns (units) | Main inputs in parameter order (units) "
        "| Note and availability |"
    ),
    "| Batch function | Returns or writes (units) | Main inputs (units) | Note |",
)
LINK = re.compile(r"\[(?P<name>`[^`]+`)\]\((?P<target>#[^)]+)\)")


# New step: load the README before and after the conversion; also used as a helper.
@bdd.given("the README", target_fixture="both")
@bdd.given("the README before the conversion", target_fixture="both")
def versions() -> tuple[str, str]:
    """Return the README before and after the conversion."""
    run = {"cwd": ROOT, "text": True, "timeout": 30}
    # The last commit that added or removed the old table header is the conversion.
    commit = subprocess.check_output(
        ["/usr/bin/git", "log", "-1", "--format=%H", "-S| Function | Returns (units) |",
         "--", "README.md"],
        **run,
    ).strip()
    # Revisions go through stdin, so each command line is fixed. Drop the object header line.
    before, after = (
        subprocess.check_output(
            ["/usr/bin/git", "cat-file", "--batch"], input=f"{revision}:README.md\n", **run
        ).split("\n", 1)[1][:-1]
        for revision in (f"{commit}^", commit)
    )
    return before, after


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


# New step: apply the list-item rule; the README comparisons use it too.
@bdd.when("the row is written as a list item", target_fixture="written")
def item(row: list[str]) -> str:
    """Write one row (name, returns, inputs, note) as a list item."""
    name, returns, inputs, note = row
    text = f"- {name}: returns {returns}"
    if inputs:
        text += f"; inputs {inputs}"
    text = text.rstrip(".") + "."
    if note not in ("", "-"):
        text += f" {note.rstrip('.')}."
    return text


# New step: select all former rows, or those with or without a link.
@bdd.given(
    bdd.parsers.re(r"(all|the) former summary-table rows(?P<link> with a link| without a link)?"),
    target_fixture="rows",
)
def former_rows(link: str | None) -> list[list[str]]:
    """Return the selected rows of the former tables."""
    rows = split_tables(versions()[0])[0]
    if link:
        wanted = link == " with a link"
        rows = [row for row in rows if bool(LINK.fullmatch(row[0])) == wanted]
    assert rows
    return rows


# New step: the former tables have no empty inputs or note, so make a row for these edge cases.
@bdd.given(
    bdd.parsers.re(r'a row with (an empty inputs cell|the note "(?P<note>.*)")'),
    target_fixture="row",
)
def synthetic_row(note: str | None) -> list[str]:
    """Return a row without inputs, or a row with the given note."""
    if note is None:
        return ["`name`", "value", "", "Note."]
    return ["`name`", "value", "`x`.", note]


# New step: count the columns of each table from its delimiter row.
@bdd.when("every Markdown table is listed", target_fixture="widths")
def table_widths() -> list[int]:
    """Return the column count of every table in the current README."""
    delimiter = re.compile(r"^\s*\|?(\s*:?-+:?\s*\|)+(\s*:?-+:?\s*)?$")
    return [
        len(line.strip().strip("|").split("|"))
        for line in (ROOT / "README.md").read_text().splitlines()
        if "|" in line and delimiter.match(line)
    ]


# New step: find the single new list item of each former row.
@bdd.when("each row is read in the converted README", target_fixture="pairs")
def read_items(rows: list[list[str]]) -> list[tuple[list[str], str]]:
    """Pair each row with its list item."""
    lines = versions()[1].splitlines()
    pairs = []
    for row in rows:
        found = [line for line in lines if line.startswith(f"- {row[0]}: returns ")]
        assert len(found) == 1, (row[0], found)
        pairs.append((row, found[0]))
    return pairs


# New step: replace each old table and each new list with the same marker.
@bdd.when("the converted tables are removed from both versions", target_fixture="texts")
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


# New step: state the width limit of the task.
@bdd.then("no table has four or more columns")
def narrow(widths: list[int]) -> None:
    """Require every table to have fewer than four columns."""
    assert widths
    assert max(widths) < 4, widths


# New step: compare each item with its old row: form, anchor, cell texts and full stops.
@bdd.then("it is a list item whose anchor is the old link target")
@bdd.then("the name is written without a link")
@bdd.then("every non-empty cell text is in its item")
def pairs_match(pairs: list[tuple[list[str], str]]) -> None:
    """Check each item against its row."""
    for row, line in pairs:
        assert line == item(row)
        assert ".." not in line, line
        for cell in row:
            assert cell in ("", "-") or cell.rstrip(".") in line, (cell, line)
        old, new = LINK.fullmatch(row[0]), LINK.match(line[2:])
        if old:
            assert new, line
            assert new["target"] == old["target"], line
        else:
            assert "](" not in line.split(": returns ")[0], line


# New step: compare a written edge-case item with the exact expected text.
@bdd.then(bdd.parsers.re(r'the item is "(?P<text>.*)"'))
def written_is(written: str, text: str) -> None:
    """Check the written item."""
    assert written == text


# New step: headings, anchors, input lists and other text must be the same.
@bdd.then("the remaining text is identical")
def identical(texts: tuple[str, str]) -> None:
    """Compare the remaining text."""
    assert texts[0] == texts[1]
