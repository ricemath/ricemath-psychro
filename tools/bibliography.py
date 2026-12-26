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


def load(root: Path):
    """Return (works, functions, gaps, first_gaps, method files text)."""
    b = root / "docs/bibliography"
    works = tomllib.loads((b / "works.toml").read_text()) if (b / "works.toml").exists() else {}
    funcs = tomllib.loads((b / "functions.toml").read_text()) if (b / "functions.toml").exists() else {}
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


def headings(root: Path, rel: str):
    """Return the set of anchors of a method file, or None when the file is missing."""
    p = root / rel
    if not p.exists():
        return None
    return {slug(m.group(1)) for m in re.finditer(r"^#{1,6}\s+(.+)$", p.read_text(), re.M)}


def split_method(method: str):
    """Return (file, anchor) of 'docs/methods/x.md#h'."""
    f, _, a = method.partition("#")
    return f, a


def entry_for(funcs: dict, name: str):
    """Return the entry of a function name, or the `Type::*` entry that covers it."""
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(name.split("::")[0] + "::*")
    return None


def is_complete(root: Path, funcs: dict, name: str, seen=()) -> bool:
    """Say whether a function is complete under the rule of the register."""
    e = entry_for(funcs, name)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return bool(e.get("of")) and is_complete(root, funcs, e["of"], seen + (name,))
    if kind in ("definition", "derived"):
        f, a = split_method(e.get("method", ""))
        h = headings(root, f) if f else None
        return h is not None and a in h
    return any(r.get("locator", "missing") not in ("", "missing")
               and r.get("read") in ("direct", "via") for r in e.get("refs", []))


def spec_citations(root: Path):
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


def check(root: Path) -> list:
    """Return the list of failure messages."""
    works, funcs, gaps, first = load(root)
    fns = public_fns(root)
    errs = []
    for name in sorted(fns):
        if entry_for(funcs, name) is None and name not in gaps:
            errs.append(f"{name}: public function has no entry and is not in the gap list; "
                        f"add [\"{name}\"] to docs/bibliography/functions.toml or a line "
                        f"'{name}<TAB>reason' to docs/missing-citations.txt")
    for name in sorted(gaps):
        if name not in first:
            errs.append(f"{name}: not in first-gaps.txt; the gap list may not get a new name")
        if name not in fns:
            errs.append(f"{name}: in the gap list but no such public function in src/")
        elif is_complete(root, funcs, name):
            errs.append(f"{name}: complete, so remove it from docs/missing-citations.txt")
    for name, e in sorted(funcs.items()):
        base = name[:-3] if name.endswith("::*") else name
        exists = any(n.startswith(base + "::") for n in fns) if name.endswith("::*") else name in fns
        if not exists:
            errs.append(f"{name}: no such public function in src/; remove the entry")
        if e.get("kind") not in KINDS:
            errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
        if not exists:
            continue
        if not is_complete(root, funcs, name) and name not in gaps and not name.endswith("::*"):
            errs.append(f"{name}: not complete; add it to docs/missing-citations.txt with the reason")
        if e.get("kind") != "same-as" and "method" not in e:
            errs.append(f"{name}: write method = \"docs/methods/<module>.md#<heading>\"")
        if "method" in e:
            f, a = split_method(e["method"])
            h = headings(root, f)
            if h is None or a not in h:
                errs.append(f"{name}: heading missing; write the section '{a}' in {f}")
        if e.get("kind") == "same-as" and e.get("of") not in funcs and e.get("of") not in fns:
            errs.append(f"{name}: same-as names no function; write of = \"<plain function>\"")
        for r in e.get("refs", []):
            if r.get("work") not in works:
                errs.append(f"{name}: ref names no work: {r.get('work')!r}; add it to works.toml")
            if r.get("read") not in READ_RANK:
                errs.append(f"{name}: ref read must be direct, via or none")
            if r.get("role") not in ROLES:
                errs.append(f"{name}: ref role must be one of {sorted(ROLES)}")
            if r.get("read") == "via" and r.get("via") not in works:
                errs.append(f"{name}: read via needs via = the key of the work that was read")
            if r.get("read") in ("direct", "via") and r.get("locator", "missing") in ("", "missing"):
                errs.append(f"{name}: a {r.get('read')} ref needs a locator; write it or set read none")
    best = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            best[r.get("work")] = max(best.get(r.get("work"), 0), READ_RANK.get(r.get("read"), 0))
    for fname, key, read in spec_citations(root):
        if key not in works:
            errs.append(f"{fname}: citation work {key!r} is not in works.toml")
        elif READ_RANK.get(read, 0) > best.get(key, 0):
            errs.append(f"{fname}: citation of {key} says read {read}, more than the register")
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
    return f"{cite(works, r.get('work'))}; {r.get('locator', 'missing')}; {read_words(r, works)}"


def bibtex(key: str, w: dict) -> str:
    """Return the BibTeX entry of a work."""
    typ = {"paper": "article", "book": "book", "report": "techreport", "standard": "misc",
           "dataset": "misc", "web": "misc", "code": "misc"}.get(w.get("kind"), "misc")
    f = {"author": " and ".join(w.get("authors", [])), "title": w.get("title"),
         "year": w.get("year"), "journal": w.get("container") if typ == "article" else None,
         "booktitle": None, "volume": w.get("volume"), "number": w.get("issue"),
         "pages": w.get("pages"), "publisher": w.get("publisher"),
         "edition": w.get("edition"), "doi": w.get("doi"), "url": w.get("url")}
    if typ == "misc" and w.get("container"):
        f["howpublished"] = w["container"]
    body = ",\n".join(f"  {k} = {{{v}}}" for k, v in f.items() if v not in (None, ""))
    return f"@{typ}{{{key},\n{body}\n}}\n"


def users(funcs: dict) -> dict:
    """Return {work key: [function names]}."""
    out: dict = {}
    for n, e in funcs.items():
        for r in e.get("refs", []):
            out.setdefault(r.get("work"), []).append(n)
    return out


def counts(root: Path):
    """Return (public names, complete names, open names)."""
    _, funcs, gaps, _ = load(root)
    names = sorted(public_fns(root))
    done = [n for n in names if is_complete(root, funcs, n) and n not in gaps]
    return names, done, [n for n in names if n not in done]


def references_block(name: str, e: dict, works: dict, indent: str) -> list:
    """Return the `# References` rustdoc lines of a function."""
    out = [f"{indent}/// # References", f"{indent}///"]
    if e.get("kind") == "same-as":
        out.append(f"{indent}/// * Same method as `{e.get('of')}`.")
    if "method" in e:
        out.append(f"{indent}/// * Method: `{e['method']}`.")
    for r in e.get("refs", []):
        out += textwrap.wrap(f"* {ref_line(r, works)}.", 96 - len(indent), initial_indent=f"{indent}/// ",
                             subsequent_indent=f"{indent}///   ", break_on_hyphens=False,
                             break_long_words=False)
    return out


def render(root: Path) -> dict:
    """Return {relative path: text} of every file that `--write` makes."""
    works, funcs, gaps, _ = load(root)
    out = {"docs/bibliography/works.bib": "\n".join(bibtex(k, works[k]) for k in sorted(works))}
    use = users(funcs)
    page = ["# Sources of the functions", "",
            "Each work below is listed with the functions that use it and with what we know of it.",
            "A work with the state \"not read\" is a gap: its functions stay in the open list.", ""]
    for k in sorted(works):
        w = works[k]
        page += [f"## {w.get('title', k)}", "", f"- Key: `{k}` ({w.get('kind')}, {w.get('year')})",
                 f"- Authors: {', '.join(w.get('authors', [])) or 'none named'}"]
        for f in ("container", "volume", "issue", "pages", "publisher", "edition", "doi", "url"):
            if w.get(f):
                page.append(f"- {f.capitalize()}: {w[f]}")
        page.append(f"- Checked: {w.get('checked', 'no')}")
        for n in sorted(use.get(k, [])):
            for r in funcs[n].get("refs", []):
                if r.get("work") == k:
                    page.append(f"- Used by `{n}`: {r.get('role')}; {r.get('locator', 'missing')}; "
                                f"{read_words(r, works)}")
        page.append("")
    out["docs/pages/bibliography.md"] = "\n".join(page)
    fns = public_fns(root)
    for path in {p for v in fns.values() for p, _ in v}:
        rel = str(path.relative_to(root))
        lines = path.read_text().split("\n")
        items = sorted(((i, n) for n, v in fns.items() for q, i in v if q == path), reverse=True)
        for i, name in items:
            e = funcs.get(name)
            if e is None:
                continue
            indent = re.match(r"\s*", lines[i]).group(0)
            j = i - 1
            while lines[j].strip().startswith("#["):
                j -= 1
            if not lines[j].strip().startswith("///"):
                continue
            k = j
            while lines[k].strip().startswith("///"):
                k -= 1
            for t in range(k + 1, j + 1):
                if lines[t].strip() == "/// # References":
                    start = t - 1 if lines[t - 1].strip() == "///" else t
                    del lines[start:j + 1]
                    j = start - 1
                    break
            lines[j + 1:j + 1] = [f"{indent}///"] + references_block(name, e, works, indent)
        out[rel] = "\n".join(lines)
    fp = root / "docs/pages/functions.md"
    if fp.exists():
        lines = fp.read_text().split("\n")
        for name, e in sorted(funcs.items()):
            if name.endswith("::*") or name not in fns:
                continue
            h = f"### {name}"
            if h not in lines:
                continue
            s = lines.index(h)
            t = next((x for x in range(s + 1, len(lines)) if lines[x].startswith("#")), len(lines))
            sec = [x for x in lines[s:t] if not x.startswith("**Sources:**")]
            while sec and not sec[-1].strip():
                sec.pop()
            text = "; ".join(([f"method `{e['method']}`"] if "method" in e else [])
                             + [ref_line(r, works) for r in e.get("refs", [])])
            if e.get("kind") == "same-as":
                text = f"same method as `{e.get('of')}`"
            state = f" Open: {gaps[name]}." if name in gaps else ""
            sec += ["", f"**Sources:** {text}.{state}", ""]
            lines[s:t] = sec
        out["docs/pages/functions.md"] = "\n".join(lines)
    rp = root / "README.md"
    if rp.exists():
        names, done, left = counts(root)
        line = (f"{README_BEGIN}\nSources: {len(done)} of {len(names)} public functions show a "
                f"complete source and method; {len(left)} are still open. See "
                f"[the list of sources](docs/pages/bibliography.md).\n{README_END}\n")
        text = rp.read_text()
        if README_BEGIN in text:
            text = re.sub(re.escape(README_BEGIN) + r".*?" + re.escape(README_END) + r"\n",
                          lambda _: line, text, flags=re.S)
        else:
            at = text.rfind("\n---\n")
            text = text[:at + 1] + line + "\n" + text[at + 1:] if at >= 0 else text + "\n" + line
        out["README.md"] = text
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
                reason = e.get("gap") or (f"same as {e.get('of')}, which is open" if e else "next part")
                print(f"{n}\t{reason}" if argv[argv.index("--bootstrap") + 1] == "gaps" else n)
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
