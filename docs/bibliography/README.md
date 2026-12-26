# Sources and methods of the public functions

Every public function shows where its method comes from and how it works inside. A gap stays
visible until it is closed. Run `python3 -I tools/bibliography.py --check` (the gate does) and
`--write` (it makes the generated files).

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind`
  (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`, and
  when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`;
  `checked` = where the data were checked and the date, or `"no"`.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`;
  `["Type::*"]` covers the plain accessors of a type. Keys: `kind`; `method` =
  `"docs/methods/<module>.md#<heading>"`; `refs` = list of `{work, locator, read, via, role}`;
  `note`; for `same-as`, `of` = the plain function. `read` is `direct`, `via` (then `via` is the
  key of the work that was read) or `none`. `role` is formula, algorithm, constants, range or
  see-also. A `gap` key is only the reason that `--bootstrap gaps` writes.
- `kind` is published (a correlation or standard), textbook, derived (this repository derives
  it), definition (a definition or simple helper), algorithm, constants, or same-as (a bulk,
  `_u`, `_into` or typed form; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it
  calculates, the equation with symbols and units, the steps that the code really does, the
  valid range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not
  complete. `first-gaps.txt`: the names at the start; it only gets shorter.

## When a function is complete

It is `definition` or `derived` with its section (a derived section holds a full derivation from
stated starting equations); or another kind with one ref that has a locator and `read` direct or
via; or same-as a complete function. Fitted coefficients cannot be derived. A work that nobody
read has `read = "none"` and `locator = "missing"`. A paid standard is not a source
(AGENTS.md, owner decision of 2026-12-25).

## What `--check` fails on

A public function with no entry that is not in the gap list; a complete function in the gap
list; a gap name that is not in `first-gaps.txt`; a name that is not in `src/`; a ref that names
no work; a missing `via` or heading; a direct or via ref with no locator; a written file that
differs from `--write`; a spec citation with `work: <key>` whose `read` says more than the
register. Tests: `tests/bibliography/`.
