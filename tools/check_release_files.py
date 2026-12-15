#!/usr/bin/env python3
"""Checks of the release files (row PSY-5). Offline, no network. Run with `python3 -I`.

CITATION.cff, .zenodo.json, the workflows and the cost record parse; the cost record's totals
are the sums of its rows; no workflow stores a token; the list of files of the crate package
(a file with one path in each line, from `cargo package --list`) has no site/, target/,
wasm/, tools/ or .github/ file and holds what the tests need.

check_release_files.py <package-list.txt>
"""
import json
import pathlib
import re
import sys

try:
    import yaml
except ImportError:  # a check that cannot run must not pass (it holds the version checks)
    print("FAILED: PyYAML is not installed for this python3; the release files are not checked", file=sys.stderr)
    sys.exit(1)

ROOT = pathlib.Path(__file__).resolve().parent.parent
problems = []

cff = yaml.safe_load((ROOT / "CITATION.cff").read_text())
if cff.get("cff-version") != "1.2.0":
    problems.append("CITATION.cff: cff-version is not 1.2.0")
for k in ("message", "title", "authors", "version", "license"):
    if k not in cff:
        problems.append(f"CITATION.cff: no field {k}")
for a in cff.get("authors", []):
    for bad in ("orcid", "email", "affiliation"):
        if bad in a:
            problems.append(f"CITATION.cff: author has {bad}; the owner fills it in, check it is real")
if "doi" in cff:
    problems.append("CITATION.cff: top-level doi present; the owner adds it after Zenodo, check it is real")

z = json.loads((ROOT / ".zenodo.json").read_text())
for k in ("title", "version", "creators", "description", "upload_type"):
    if k not in z:
        problems.append(f".zenodo.json: no field {k}")
if [c.get("name") for c in z.get("creators", [])] != ["Rice, Kevin J."]:
    problems.append(".zenodo.json: creators differ from CITATION.cff author")

for wf in sorted((ROOT / ".github/workflows").glob("*.yml")):
    text = wf.read_text()
    yaml.safe_load(text)
    if re.search(r"(password|api[_-]?token|secrets\.)", text, re.IGNORECASE) and "CARGO_REGISTRY_TOKEN" not in text:
        problems.append(f"{wf.name}: mentions a secret or password")
    if wf.name != "release.yml" and re.search(r"secrets\.", text):
        problems.append(f"{wf.name}: uses secrets.*; only release.yml may use the crates.io token")


def release_problems(rel: str) -> list[str]:
    """Problems in the text of release.yml: the token is only in the env of the publish step."""
    out = []
    for must in ("environment: crates-io", 'tags: ["v*"]', "contents: read", "needs: check"):
        if must not in rel:
            out.append(f"release.yml lacks: {must}")
    for bad in ("id-token", "crates-io-auth-action"):
        if bad in rel:
            out.append(f"release.yml has {bad}")
    if rel.count("secrets.") != 1:
        out.append("release.yml: secrets. must occur exactly once")
    steps = yaml.safe_load(rel).get("jobs", {}).get("publish-crate", {}).get("steps", [])
    pub = [s for s in steps if "cargo publish --locked" in str(s.get("run", ""))]
    if len(pub) != 1:
        out.append("release.yml: publish-crate needs one cargo publish --locked step")
    else:
        if pub[0].get("env") != {"CARGO_REGISTRY_TOKEN": "${{ secrets.CARGO_REGISTRY_TOKEN }}"}:
            out.append("release.yml: publish step env is not only CARGO_REGISTRY_TOKEN from secrets")
        if pub[0].get("if") != "steps.exists.outputs.found == 'false'":
            out.append("release.yml: publish step lacks the found == 'false' condition")
    return out


rel = (ROOT / ".github/workflows/release.yml").read_text()
problems += release_problems(rel)
# Negative self-test: the token at job level, or in a second step, must fail the check.
_tok = "          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n"
_job = rel.replace(_tok, "").replace(
    "    needs: check\n", "    needs: check\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n"
)
_second = rel.replace(
    "      - name: Publish\n",
    "      - name: Other\n        run: echo\n        env:\n" + _tok + "      - name: Publish\n",
)
for _name, _bad in (("job level", _job), ("second step", _second)):
    if _bad == rel or not release_problems(_bad):
        problems.append(f"release check self-test: the {_name} token copy is not rejected")

# The version of Cargo.toml is the version of CITATION.cff, .zenodo.json and the CHANGELOG entry
# (this check was in tools/py_release_mode.py, which went with the Python package).
m = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)
ver = m.group(1) if m else None
if ver is None:
    problems.append("Cargo.toml: no version")
else:
    if not re.search(rf"^## \[{re.escape(ver)}\]", (ROOT / "CHANGELOG.md").read_text(), re.MULTILINE):
        problems.append(f"CHANGELOG.md: no entry '## [{ver}]'")
    if not re.search(rf'^version: "?{re.escape(ver)}"?\s*$', (ROOT / "CITATION.cff").read_text(), re.MULTILINE):
        problems.append(f"CITATION.cff: version is not {ver}")
    if z.get("version") != ver:
        problems.append(f".zenodo.json: version is not {ver}")
c = json.loads((ROOT / "docs/pilot-cost-record.json").read_text())
rows = c["rows"]
if [r["row"] for r in rows] != ["PSY-1", "PSY-2", "PSY-3", "PSY-4", "PSY-5"]:
    problems.append("pilot-cost-record.json: rows are not PSY-1 to PSY-5")
done = [r for r in rows if r["row"] != "PSY-5"]
for k in ("input", "output", "cache_read", "cache_write"):
    if sum(r["tokens"][k] for r in done) != c["totals_psy1_to_psy4"]["tokens"][k]:
        problems.append(f"pilot-cost-record.json: total of {k} is not the sum of the rows")
if sum(r["model_turns"] for r in done) != c["totals_psy1_to_psy4"]["model_turns"]:
    problems.append("pilot-cost-record.json: total of model_turns is not the sum")
if any(r["money"] is not None or r["price_per_million_tokens"] is not None for r in rows):
    problems.append("pilot-cost-record.json: a money figure without a price from the plan")

if len(sys.argv) == 2:
    files = [l.strip() for l in pathlib.Path(sys.argv[1]).read_text().splitlines() if l.strip()]
    for f in files:
        if re.match(r"(site|target|wasm|tools|\.github|docs|\.venv)/", f) or f == "validation-report.json":
            problems.append(f"crate package holds {f}")
    for need in ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "CHANGELOG.md",
                 "src/lib.rs", "tests/fixtures_replay.rs"):
        if need not in files:
            problems.append(f"crate package lacks {need}")
    if sum(f.startswith("spec/psychro/") for f in files) != 45:
        problems.append("crate package does not hold the 45 specs the tests read")
    if sum(f.startswith("tests/fixtures/") for f in files) < 100:
        problems.append("crate package lacks fixture files")
    print(f"crate package list: {len(files)} files")

for p in problems:
    print("PROBLEM:", p, file=sys.stderr)
if not problems:
    print("release files are consistent")
sys.exit(1 if problems else 0)
