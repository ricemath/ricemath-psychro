#!/usr/bin/env python3
"""Make notebooks/first_steps.ipynb from notebooks/first_steps.md (standard library only).

Run: python3 -I tools/gen_notebook.py            (write the notebook)
     python3 -I tools/gen_notebook.py --check    (fail if the notebook is not what the generator makes)

The .md file has ordinary paragraphs, headings and ```python blocks. Paragraphs and headings
become markdown cells; each ```python block becomes a code cell. The code cells run one after
the other in one namespace. The printed text and the value of the last expression are stored
as outputs. Lines that start with % (IPython magics) are not run, but stay in the notebook.
The same input gives the same bytes: cell ids come from a hash, and the JSON is sorted.
"""
import ast
import contextlib
import hashlib
import io
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "notebooks" / "first_steps.md"
TARGET = ROOT / "notebooks" / "first_steps.ipynb"


def parse_markdown(text):
    """Split the .md text into ("markdown", text) and ("code", text) cells."""
    cells = []
    prose = []
    code = None
    for line in text.splitlines():
        if code is not None:
            if line.strip() == "```":
                cells.append(("code", "\n".join(code) + "\n"))
                code = None
            else:
                code.append(line)
        elif line.strip() == "```python":
            if prose:
                cells.append(("markdown", "\n".join(prose).strip() + "\n"))
                prose = []
            code = []
        elif line.strip() == "" and prose and prose[-1] != "":
            prose.append("")
        elif line.strip() != "":
            prose.append(line)
    if code is not None:
        raise ValueError("unclosed ```python block in first_steps.md")
    if prose:
        cells.append(("markdown", "\n".join(prose).strip() + "\n"))
    return cells


def runnable(code):
    """Return the code with IPython magic lines (starting with %) left out."""
    return "\n".join(line for line in code.splitlines() if not line.startswith("%")) + "\n"


def run_code(code, namespace):
    """Run one code cell; return (printed text, repr of last expression or None)."""
    tree = ast.parse(runnable(code))
    last = None
    if tree.body and isinstance(tree.body[-1], ast.Expr):
        last = ast.Expression(tree.body.pop().value)
    out = io.StringIO()
    value = None
    with contextlib.redirect_stdout(out):
        exec(compile(tree, "<cell>", "exec"), namespace)
        if last is not None:
            result = eval(compile(last, "<cell>", "eval"), namespace)
            if result is not None:
                value = repr(result)
    return out.getvalue(), value


def run_cells(cells):
    """Run the code cells in order in one namespace; return one (text, value) per code cell."""
    namespace = {"__name__": "__notebook__"}
    results = []
    for kind, text in cells:
        if kind == "code":
            results.append(run_code(text, namespace))
    return results


def cell_id(index, kind, text):
    """Return a stable 8-digit hex id for a cell."""
    digest = hashlib.sha256(f"{index}:{kind}:{text}".encode("utf-8")).hexdigest()
    return digest[:8]


def lines_of(text):
    """Split text into notebook source lines, each keeping its newline."""
    return text.splitlines(keepends=True)


def build(cells):
    """Return the notebook as a dict in nbformat 4.5."""
    out_cells = []
    results = iter(run_cells(cells))
    count = 0
    for index, (kind, text) in enumerate(cells):
        cid = cell_id(index, kind, text)
        if kind == "markdown":
            out_cells.append({"cell_type": "markdown", "id": cid, "metadata": {},
                              "source": lines_of(text)})
            continue
        count += 1
        printed, value = next(results)
        outputs = []
        if printed:
            outputs.append({"output_type": "stream", "name": "stdout",
                            "text": lines_of(printed)})
        if value is not None:
            outputs.append({"output_type": "execute_result", "execution_count": count,
                            "data": {"text/plain": lines_of(value)}, "metadata": {}})
        out_cells.append({"cell_type": "code", "id": cid, "metadata": {},
                          "execution_count": count, "outputs": outputs,
                          "source": lines_of(text)})
    return {
        "cells": out_cells,
        "metadata": {
            "kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"},
            "language_info": {"name": "python"},
        },
        "nbformat": 4,
        "nbformat_minor": 5,
    }


def render(cells):
    """Return the notebook file text."""
    return json.dumps(build(cells), indent=1, sort_keys=True, ensure_ascii=False) + "\n"


def main(argv):
    # The cells import the package from the checkout; -I ignores PYTHONPATH, so add it here.
    sys.path.insert(0, str(ROOT / "python"))
    cells = parse_markdown(SOURCE.read_text(encoding="utf-8"))
    text = render(cells)
    if "--check" in argv:
        current = TARGET.read_text(encoding="utf-8") if TARGET.exists() else ""
        if current != text:
            print("notebooks/first_steps.ipynb is not what tools/gen_notebook.py makes; "
                  "run python3 -I tools/gen_notebook.py", file=sys.stderr)
            return 1
        print("gen_notebook: notebook is current")
        return 0
    TARGET.write_text(text, encoding="utf-8")
    print(f"gen_notebook: wrote {TARGET.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
