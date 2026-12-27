"""Source and method register of the public functions (standard library only).

Run: python3 -I tools/bibliography.py --check | --write [--root DIR]
Data: docs/bibliography/works.toml, docs/bibliography/functions.toml, docs/methods/<module>.md,
docs/missing-citations.txt (the gap list) and docs/bibliography/first-gaps.txt (the names at the
start; it only gets shorter). docs/bibliography/README.md explains the form.
--write makes works.bib, docs/pages/bibliography.md, the "# References" part of each rustdoc,
the "Sources" line of each function in docs/pages/functions.md and one README line.
--check fails (exit 1), with the name and what to write, when the register is wrong or a written
file differs from what --write gives.
"""
import re
import sys
import textwrap
import tomllib
from collections.abc import Iterator
from pathlib import Path

READ_RANK = {"none": 0, "via": 1, "direct": 2}
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
FN_RE = re.compile(r"^pub (?:const )?(?:unsafe )?fn (\w+)")
M_RE = re.compile(r"^    pub (?:const )?(?:unsafe )?fn (\w+)")
IMPL_RE = re.compile(r"^impl(?:<[^>]*>)?\s+(?:[\w:<>, ]+\s+for\s+)?(\w+)")
README_BEGIN, README_END = "<!-- bibliography:begin -->", "<!-- bibliography:end -->"


def slug(heading: str) -> str:
    """Return the anchor of a heading, in the form of GitHub."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def public_fns(root: Path) -> dict:
    """Return {name: [(file, line index)]} of the public functions in src/*.rs.

    Only the top-level functions and the methods of an `impl Type` block count; the items of
    nested modules and of macros are the same functions in other forms.
    """
    found: dict = {}
    for path in sorted((root / "src").glob("*.rs")):
        cur = None
        for i, line in enumerate(path.read_text().splitlines()):
            if line.startswith("}"):
                cur = None
            m = IMPL_RE.match(line)
            if m:
                cur = m.group(1)
            m = FN_RE.match(line)
            if m:
                found.setdefault(m.group(1), []).append((path, i))
            m = M_RE.match(line)
            if m and cur:
                found.setdefault(f"{cur}::{m.group(1)}", []).append((path, i))
    return found


def load(root: Path) -> tuple[dict, dict, dict, set]:
    """Return (works, functions, gaps, first_gaps, method files text)."""
    b = root / "docs/bibliography"
    works = tomllib.loads((b / "works.toml").read_text()) if (b / "works.toml").exists() else {}
    funcs = (tomllib.loads((b / "functions.toml").read_text())
             if (b / "functions.toml").exists() else {})
    gaps = {}
    p = root / "docs/missing-citations.txt"
    if p.exists():
        for line in p.read_text().splitlines():
            if line.strip():
                name, _, reason = line.partition("\t")
                gaps[name] = reason.strip()
    first = set()
    p = b / "first-gaps.txt"
    if p.exists():
        first = {x.strip() for x in p.read_text().splitlines() if x.strip()}
    return works, funcs, gaps, first


def headings(root: Path, rel: str) -> set | None:
    """Return the set of anchors of a method file, or None when the file is missing."""
    p = root / rel
    if not p.exists():
        return None
    pattern = re.compile(r"^#{1,6}\s+(.+)$", re.MULTILINE)
    return {slug(m.group(1)) for m in pattern.finditer(p.read_text())}


def split_method(method: str) -> tuple[str, str]:
    """Return (file, anchor) of 'docs/methods/x.md#h'."""
    f, _, a = method.partition("#")
    return f, a


def entry_for(funcs: dict, name: str) -> dict | None:
    """Return the entry of a function name, or the `Type::*` entry that covers it."""
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(name.split("::", maxsplit=1)[0] + "::*")
    return None


def is_complete(root: Path, funcs: dict, name: str,
                seen: tuple = ()) -> bool:
    """Say whether a function is complete under the rule of the register."""
    e = entry_for(funcs, name)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return bool(e.get("of")) and is_complete(root, funcs, e["of"], (*seen, name))
    if kind in ("definition", "derived"):
        f, a = split_method(e.get("method", ""))
        h = headings(root, f) if f else None
        return h is not None and a in h
    return any(r.get("locator", "missing") not in ("", "missing")
               and r.get("read") in ("direct", "via") for r in e.get("refs", []))


def spec_citations(root: Path) -> Iterator[tuple[str, str, str]]:
    """Yield (file, work key, read value) for each spec citation that has a `work:` line."""
    for p in sorted((root / "spec").glob("**/*.yaml")):
        lines = p.read_text().splitlines()
        for i, line in enumerate(lines):
            m = re.match(r"^\s*(?:- )?work:\s*['\"]?([\w\-]+)", line)
            if m:
                read = "none"
                for nxt in lines[i + 1:i + 7]:
                    r = re.match(r"^\s*read:\s*(\w+)", nxt)
                    if r:
                        read = r.group(1)
                        break
                yield p.name, m.group(1), read


def check_ref(name: str, r: dict, works: dict) -> list:
    """Return the failures of one ref of a function."""
    errs = []
    read = r.get("read")
    if r.get("work") not in works:
        errs.append(f"{name}: ref names no work: {r.get('work')!r}; add it to works.toml")
    if read not in READ_RANK:
        errs.append(f"{name}: ref read must be direct, via or none")
    if r.get("role") not in ROLES:
        errs.append(f"{name}: ref role must be one of {sorted(ROLES)}")
    if read == "via" and r.get("via") not in works:
        errs.append(f"{name}: read via needs via = the key of the work that was read")
    if read in ("direct", "via") and r.get("locator", "missing") in ("", "missing"):
        errs.append(f"{name}: a {read} ref needs a locator; write it or set read none")
    return errs


def check_method(root: Path, name: str, e: dict) -> list:
    """Return the failures of the method key of a function."""
    if "method" not in e:
        if e.get("kind") != "same-as":
            return [f'{name}: write method = "docs/methods/<module>.md#<heading>"']
        return []
    f, a = split_method(e["method"])
    h = headings(root, f)
    if h is None or a not in h:
        return [f"{name}: heading missing; write the section '{a}' in {f}"]
    return []


def check_entry(root: Path, name: str, e: dict, ctx: tuple) -> list:
    """Return the failures of one functions.toml entry."""
    works, funcs, gaps, fns = ctx
    star = name.endswith("::*")
    base = name.removesuffix("::*")
    exists = any(n.startswith(base + "::") for n in fns) if star else name in fns
    if not exists:
        return [f"{name}: no such public function in src/; remove the entry"]
    errs = []
    if e.get("kind") not in KINDS:
        errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if not is_complete(root, funcs, name) and name not in gaps and not star:
        errs.append(f"{name}: not complete; add it to docs/missing-citations.txt with the reason")
    errs += check_method(root, name, e)
    if e.get("kind") == "same-as" and e.get("of") not in funcs and e.get("of") not in fns:
        errs.append(f'{name}: same-as names no function; write of = "<plain function>"')
    for r in e.get("refs", []):
        errs += check_ref(name, r, works)
    return errs


def check_gaps(root: Path, ctx: tuple, first: set) -> list:
    """Return the failures of the gap list and of the missing entries."""
    _, funcs, gaps, fns = ctx
    errs = [f'{n}: public function has no entry and is not in the gap list; add ["{n}"] to '
            f"docs/bibliography/functions.toml or a line '{n}<TAB>reason' to "
            f"docs/missing-citations.txt"
            for n in sorted(fns) if entry_for(funcs, n) is None and n not in gaps]
    for name in sorted(gaps):
        if name not in first:
            errs.append(f"{name}: not in first-gaps.txt; the gap list may not get a new name")
        if name not in fns:
            errs.append(f"{name}: in the gap list but no such public function in src/")
        elif is_complete(root, funcs, name):
            errs.append(f"{name}: complete, so remove it from docs/missing-citations.txt")
    return errs


def check_spec(root: Path, works: dict, funcs: dict) -> list:
    """Return the failures of the spec citations."""
    best: dict = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            best[r.get("work")] = max(best.get(r.get("work"), 0), READ_RANK.get(r.get("read"), 0))
    errs = []
    for fname, key, read in spec_citations(root):
        if key not in works:
            errs.append(f"{fname}: citation work {key!r} is not in works.toml")
        elif READ_RANK.get(read, 0) > best.get(key, 0):
            errs.append(f"{fname}: citation of {key} says read {read}, more than the register")
    return errs


def check(root: Path) -> list:
    """Return the list of failure messages."""
    works, funcs, gaps, first = load(root)
    ctx = (works, funcs, gaps, public_fns(root))
    errs = check_gaps(root, ctx, first)
    for name, e in sorted(funcs.items()):
        errs += check_entry(root, name, e, ctx)
    errs += check_spec(root, works, funcs)
    errs += [f"{p}: differs from `--write`; run python3 -I tools/bibliography.py --write"
             for p, text in render(root).items()
             if not (root / p).exists() or (root / p).read_text() != text]
    return errs


def cite(works: dict, key: str) -> str:
    """Return a one-line citation of a work."""
    w = works.get(key, {})
    au = w.get("authors", [])
    if not au:
        return str(w.get("title", key))
    who = au[0] if len(au) == 1 else (f"{au[0]} et al." if len(au) > 2 else " and ".join(au))
    return f"{who} ({w.get('year', 'n.d.')}), {w.get('title', key)}"


def read_words(r: dict, works: dict) -> str:
    """Return the read state of a ref in plain words."""
    if r.get("read") == "direct":
        return "read directly"
    if r.get("read") == "via":
        return f"known through {cite(works, r.get('via', ''))}"
    return "not read"


def ref_line(r: dict, works: dict) -> str:
    """Return one reference line (plain words)."""
    return (f"{cite(works, r.get('work', ''))}; {r.get('locator', 'missing')}; "
            f"{read_words(r, works)}")


def bibtex(key: str, w: dict) -> str:
    """Return the BibTeX entry of a work."""
    typ = {"paper": "article", "book": "book", "report": "techreport", "standard": "misc",
           "dataset": "misc", "web": "misc", "code": "misc"}.get(w.get("kind", ""), "misc")
    f = {"author": " and ".join(w.get("authors", [])), "title": w.get("title"),
         "year": w.get("year"), "journal": w.get("container") if typ == "article" else None,
         "booktitle": None, "volume": w.get("volume"), "number": w.get("issue"),
         "pages": w.get("pages"), "publisher": w.get("publisher"),
         "edition": w.get("edition"), "doi": w.get("doi"), "url": w.get("url")}
    if typ == "misc" and w.get("container"):
        f["howpublished"] = w["container"]
    if is_paid(f"{key} {w.get('title', '')} {' '.join(w.get('authors', []))}"):
        f["note"] = "See also: further reading only, not read"
        fields = ", ".join(f"{k} = {{{v}}}" for k, v in f.items() if v not in (None, ""))
        return f"@{typ}{{{key}, " + fields + "}\n"
    body = ",\n".join(f"  {k} = {{{v}}}" for k, v in f.items() if v not in (None, ""))
    return f"@{typ}{{{key},\n{body}\n}}\n"


def users(funcs: dict) -> dict:
    """Return {work key: [function names]}."""
    out: dict = {}
    for n, e in funcs.items():
        for r in e.get("refs", []):
            out.setdefault(r.get("work"), []).append(n)
    return out


def counts(root: Path) -> tuple[list, list, list]:
    """Return (public names, complete names, open names)."""
    _, funcs, gaps, _ = load(root)
    names = sorted(public_fns(root))
    done = [n for n in names if is_complete(root, funcs, n) and n not in gaps]
    return names, done, [n for n in names if n not in done]


PAID = ("ashrae", "hess", "stull", "boundary layer climates", "oke (1987)")


def is_paid(text: str) -> bool:
    """Return True when the text names a paid work."""
    return any(n in text.lower() for n in PAID)


def mark_paid(text: str) -> str:
    """End each line that names a paid work, and has no See also, with a See also note."""
    return "\n".join(
        f"{x} (See also: further reading only)" if is_paid(x) and "See also:" not in x else x
        for x in text.split("\n"))


def tick(text: str) -> str:
    """Put backticks round code-like words (clippy doc_markdown).

    The words are PsychroLib, paths and CamelCase names.
    """
    return re.sub(
        r"(?<![`\w/])(PsychroLib|[\w.]+(?:/[\w.]+)+|[A-Z][a-z]+(?:[A-Z][A-Za-z0-9]*)+)(?![`\w/])",
        lambda m: f"`{m.group(1)}`", text)


def references_block(e: dict, works: dict, indent: str) -> list:
    """Return the `# References` rustdoc lines of a function."""
    out = [f"{indent}/// # References", f"{indent}///"]
    if e.get("kind") == "same-as":
        out.append(f"{indent}/// * Same method as `{e.get('of')}`.")
    if "method" in e:
        out.append(f"{indent}/// * Method: `{e['method']}`.")
    for r in e.get("refs", []):
        paid = any(n in ref_line(r, works).lower() for n in PAID)
        text = tick(f"* {'See also: ' if paid else ''}{ref_line(r, works)}.")
        out += textwrap.wrap(text, 96 - len(indent), initial_indent=f"{indent}/// ",
                             subsequent_indent=f"{indent}///   ", break_on_hyphens=False,
                             break_long_words=False)
    return out


def bib_page(works: dict, funcs: dict) -> str:
    """Return the text of docs/pages/bibliography.md."""
    use = users(funcs)
    page = ["# Sources of the functions", "",
            "Each work below is listed with the functions that use it and with what we know of it.",
            'A work with the state "not read" is a gap: its functions stay in the open list.', ""]
    for k in sorted(works):
        w = works[k]
        page += [f"## {w.get('title', k)}", "", f"- Key: `{k}` ({w.get('kind')}, {w.get('year')})",
                 f"- Authors: {', '.join(w.get('authors', [])) or 'none named'}"]
        page += [f"- {f.capitalize()}: {w[f]}" for f in
                 ("container", "volume", "issue", "pages", "publisher", "edition", "doi", "url")
                 if w.get(f)]
        page.append(f"- Checked: {w.get('checked', 'no')}")
        page += [f"- Used by `{n}`: {r.get('role')}; {r.get('locator', 'missing')}; "
                 f"{read_words(r, works)}"
                 for n in sorted(use.get(k, [])) for r in funcs[n].get("refs", [])
                 if r.get("work") == k]
        page.append("")
    return "\n".join(page)


def doc_start(lines: list, i: int) -> tuple[int, int] | None:
    """Return (last doc line index, first doc line index) above line i, or None."""
    j = i - 1
    while lines[j].strip().startswith("#["):
        j -= 1
    if not lines[j].strip().startswith("///"):
        return None
    k = j
    while lines[k].strip().startswith("///"):
        k -= 1
    return j, k


def patch_doc(lines: list, i: int, block: list) -> None:
    """Replace the `# References` part above line i by block (in place)."""
    span = doc_start(lines, i)
    if span is None:
        return
    j, k = span
    for t in range(k + 1, j + 1):
        if lines[t].strip() == "/// # References":
            start = t - 1 if lines[t - 1].strip() == "///" else t
            del lines[start:j + 1]
            j = start - 1
            break
    lines[j + 1:j + 1] = block


def rustdoc_files(root: Path, works: dict, funcs: dict) -> dict:
    """Return {relative path: text} of the source files with the `# References` parts."""
    fns = public_fns(root)
    out = {}
    for path in {p for v in fns.values() for p, _ in v}:
        lines = path.read_text().split("\n")
        items = sorted(((i, n) for n, v in fns.items() for q, i in v if q == path), reverse=True)
        for i, name in items:
            e = funcs.get(name)
            if e is not None:
                indent = lines[i][:len(lines[i]) - len(lines[i].lstrip())]
                patch_doc(lines, i, [f"{indent}///", *references_block(e, works, indent)])
        out[str(path.relative_to(root))] = "\n".join(lines)
    return out


def sources_line(name: str, e: dict, works: dict, gaps: dict) -> str:
    """Return the Sources line of a function in functions.md."""
    if e.get("kind") == "same-as":
        text = f"same method as `{e.get('of')}`"
    else:
        text = "; ".join(([f"method `{e['method']}`"] if "method" in e else [])
                         + [ref_line(r, works) for r in e.get("refs", [])])
    state = f" Open: {gaps[name]}." if name in gaps else ""
    return f"**Sources:** {text}.{state}"


def functions_page(root: Path, works: dict, funcs: dict, gaps: dict) -> str:
    """Return the text of docs/pages/functions.md with a Sources line for each function."""
    fns = public_fns(root)
    lines = (root / "docs/pages/functions.md").read_text().split("\n")
    for name, e in sorted(funcs.items()):
        h = f"### {name}"
        if name.endswith("::*") or name not in fns or h not in lines:
            continue
        s = lines.index(h)
        t = next((x for x in range(s + 1, len(lines)) if lines[x].startswith("#")), len(lines))
        sec = [x for x in lines[s:t] if not x.startswith("**Sources:**")]
        while sec and not sec[-1].strip():
            sec.pop()
        lines[s:t] = [*sec, "", sources_line(name, e, works, gaps), ""]
    return "\n".join(lines)


def readme_text(root: Path) -> str:
    """Return the text of README.md with the counts line."""
    names, done, left = counts(root)
    line = (f"{README_BEGIN}\nSources: {len(done)} of {len(names)} public functions show a "
            f"complete source and method; {len(left)} are still open. See "
            f"[the list of sources](docs/pages/bibliography.md).\n{README_END}\n")
    text = (root / "README.md").read_text()
    if README_BEGIN in text:
        return re.sub(re.escape(README_BEGIN) + r".*?" + re.escape(README_END) + r"\n",
                      lambda _: line, text, flags=re.DOTALL)
    at = text.rfind("\n---\n")
    return text[:at + 1] + line + "\n" + text[at + 1:] if at >= 0 else text + "\n" + line


def render(root: Path) -> dict:
    """Return {relative path: text} of every file that `--write` makes."""
    works, funcs, gaps, _ = load(root)
    out = {"docs/bibliography/works.bib": "\n".join(bibtex(k, works[k]) for k in sorted(works)),
           "docs/pages/bibliography.md": mark_paid(bib_page(works, funcs))}
    out.update(rustdoc_files(root, works, funcs))
    if (root / "docs/pages/functions.md").exists():
        out["docs/pages/functions.md"] = mark_paid(functions_page(root, works, funcs, gaps))
    if (root / "README.md").exists():
        out["README.md"] = readme_text(root)
    return out


def main(argv: list) -> int:
    """Run --check or --write."""
    root = Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1])
    if "--bootstrap" in argv:
        # One-time start of the two gap lists: gaps = "name<TAB>reason", first = the names.
        _, funcs, _, _ = load(root)
        for n in sorted(public_fns(root)):
            if not is_complete(root, funcs, n):
                e = entry_for(funcs, n) or {}
                reason = e.get("gap") or (
                    f"same as {e.get('of')}, which is open" if e else "next part")
                gaps_mode = argv[argv.index("--bootstrap") + 1] == "gaps"
                print(f"{n}\t{reason}" if gaps_mode else n)
        return 0
    if "--write" in argv:
        for rel, text in render(root).items():
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            if not (root / rel).exists() or (root / rel).read_text() != text:
                (root / rel).write_text(text)
        return 0
    if "--check" in argv:
        errs = check(root)
        for e in errs:
            print(f"bibliography: {e}")
        names, done, left = counts(root)
        print(f"bibliography: {len(done)} of {len(names)} public functions complete, "
              f"{len(left)} open, {len(errs)} failures")
        return 1 if errs else 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
