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
    print(
        "FAILED: PyYAML is not installed for this python3; the release files are not checked",
        file=sys.stderr,
    )
    sys.exit(1)

ROOT = pathlib.Path(__file__).resolve().parent.parent
problems = []

cff = yaml.safe_load((ROOT / "CITATION.cff").read_text())
if cff.get("cff-version") != "1.2.0":
    problems.append("CITATION.cff: cff-version is not 1.2.0")
problems.extend(
    f"CITATION.cff: no field {k}"
    for k in ("message", "title", "authors", "version", "license")
    if k not in cff
)
problems.extend(
    f"CITATION.cff: author has {bad}; the owner fills it in, check it is real"
    for a in cff.get("authors", [])
    for bad in ("orcid", "email", "affiliation")
    if bad in a
)
if "doi" in cff:
    problems.append(
        "CITATION.cff: top-level doi present; the owner adds it after Zenodo, check it is real"
    )

z = json.loads((ROOT / ".zenodo.json").read_text())
problems.extend(
    f".zenodo.json: no field {k}"
    for k in ("title", "version", "creators", "description", "upload_type")
    if k not in z
)
if [c.get("name") for c in z.get("creators", [])] != ["Rice, Kevin J."]:
    problems.append(".zenodo.json: creators differ from CITATION.cff author")

PAUSE_ENV = {
    "PAUSE_USER": "${{ secrets.PAUSE_USER }}",
    "PAUSE_PASSWORD": "${{ secrets.PAUSE_PASSWORD }}",
}


def cpan_problems(text: str) -> list[str]:
    """Problems in the text of cpan.yml.

    Only PAUSE_USER and PAUSE_PASSWORD may be used, each once, in the env of the single
    cpan-upload step of job publish. That job uses environment cpan and runs only on tag pushes.
    """
    out = []
    found = re.findall(r"secrets\.[A-Za-z_]+", text)
    if sorted(found) != sorted(f"secrets.{k}" for k in PAUSE_ENV):
        out.append(
            "cpan.yml: secrets.* must be exactly PAUSE_USER and PAUSE_PASSWORD, "
            f"each once; found {found}"
        )
    job = yaml.safe_load(text).get("jobs", {}).get("publish", {})
    if job.get("environment") != "cpan":
        out.append("cpan.yml: publish job lacks environment: cpan")
    cond = str(job.get("if", ""))
    if "github.event_name == 'push'" not in cond or "refs/tags/" not in cond:
        out.append("cpan.yml: publish job does not run only on tag pushes")
    ups = [s for s in job.get("steps", []) if "cpan-upload" in str(s.get("run", ""))]
    if len(ups) != 1:
        out.append("cpan.yml: publish job needs one cpan-upload step")
    elif ups[0].get("env") != PAUSE_ENV:
        out.append(
            "cpan.yml: cpan-upload step env is not only PAUSE_USER and PAUSE_PASSWORD from secrets"
        )
    return out


def maven_problems(text: str) -> list[str]:
    """Allow only the four Maven credentials in the tag-only publish job."""
    names = (
        "MAVEN_CENTRAL_USERNAME", "MAVEN_CENTRAL_PASSWORD",
        "MAVEN_GPG_PRIVATE_KEY", "MAVEN_GPG_PASSPHRASE",
    )
    expected = {name: "${{ secrets." + name + " }}" for name in names}
    publish = yaml.safe_load(text).get("jobs", {}).get("publish", {})
    out = []
    if sorted(re.findall(r"secrets\.[A-Za-z_]+", text)) != sorted(
        f"secrets.{name}" for name in names
    ) or publish.get("env") != expected:
        out.append("maven.yml: only the four Maven secrets may occur, in publish.env")
    if publish.get("environment") != "maven-central":
        out.append("maven.yml: publish needs environment maven-central")
    if publish.get("if") != (
        "github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')"
    ):
        out.append("maven.yml: publish must require a v* tag push")
    return out


def nuget_problems(text: str) -> list[str]:
    """nuget.yml builds and tests only: no publish job, no secret, full commit ids."""
    out = []
    doc = yaml.safe_load(text)
    jobs = doc.get("jobs", {})
    if re.search(r"secrets\.|NUGET_API_KEY|nuget push|environment:", text):
        out.append("nuget.yml: no secret, no environment and no nuget push may occur")
    if "publish" in jobs:
        out.append("nuget.yml: no publish job")
    job_perms = any("permissions" in j for j in jobs.values())
    if doc.get("permissions") != {"contents": "read"} or job_perms:
        out.append("nuget.yml: permissions must be only contents: read")
    out.extend(
        f"nuget.yml: action {use} has no full commit id"
        for use in re.findall(r"uses:\s*(\S+)", text)
        if not re.fullmatch(r"[^@]+@[0-9a-f]{40}", use)
    )
    if "bash csharp/pack.sh" not in str(jobs.get("package", {})):
        out.append("nuget.yml: the package is replayed on each platform by csharp/pack.sh")
    if "name: nuget-package" not in text:
        out.append("nuget.yml: the artifact nuget-package is not uploaded")
    return out


for wf in sorted((ROOT / ".github/workflows").glob("*.yml")):
    text = wf.read_text()
    yaml.safe_load(text)
    if wf.name == "nuget.yml":
        problems += nuget_problems(text)
        continue
    if wf.name == "cpan.yml":
        problems += cpan_problems(text)
        continue
    if wf.name == "maven.yml":
        problems += maven_problems(text)
        continue
    secret_words = re.search(r"(password|api[_-]?token|secrets\.)", text, re.IGNORECASE)
    if secret_words and "CARGO_REGISTRY_TOKEN" not in text:
        problems.append(f"{wf.name}: mentions a secret or password")
    if wf.name != "release.yml" and re.search(r"secrets\.", text):
        problems.append(
            f"{wf.name}: uses secrets.*; only release.yml may use the crates.io token"
        )

# Negative self-tests for cpan.yml: the secrets at job level, or a third secret, must be rejected.
_cpan = (ROOT / ".github/workflows/cpan.yml").read_text()
_cpan_step = (
    "        env:\n"
    "          PAUSE_USER: ${{ secrets.PAUSE_USER }}\n"
    "          PAUSE_PASSWORD: ${{ secrets.PAUSE_PASSWORD }}\n"
)
_cpan_job = _cpan.replace(_cpan_step, "").replace(
    "    environment: cpan\n",
    "    environment: cpan\n"
    + _cpan_step.replace("        env:\n", "    env:\n").replace("          ", "      "),
)
_cpan_third = _cpan.replace(
    _cpan_step, _cpan_step + "          OTHER_TOKEN: ${{ secrets.OTHER_TOKEN }}\n"
)
for _name, _bad in (("job level", _cpan_job), ("third secret", _cpan_third)):
    if _bad == _cpan or not cpan_problems(_bad):
        problems.append(f"cpan check self-test: the {_name} copy is not rejected")

# Negative self-tests: Maven credentials and publication stay confined to the publish job.
_maven = (ROOT / ".github/workflows/maven.yml").read_text()
for _old, _new in (
    ("secrets.MAVEN_CENTRAL_USERNAME", "secrets.OTHER_TOKEN"),
    ("environment: maven-central", "environment: other"),
    ("github.event_name == 'push' && ", ""),
    ("    env:\n      MAVEN_CENTRAL_USERNAME:", "    other:\n      MAVEN_CENTRAL_USERNAME:"),
):
    _bad = _maven.replace(_old, _new)
    if _bad == _maven or not maven_problems(_bad):
        problems.append(f"maven check self-test: change to {_old} is not rejected")


def release_problems(rel: str) -> list[str]:
    """Problems in the text of release.yml (trusted publishing, no stored token).

    No secrets.* text at all. CARGO_REGISTRY_TOKEN occurs once, in the env of the cargo publish
    step of publish-crate, with the found == 'false' condition, and comes from the
    crates-io-auth-action output. id-token: write only in publish-crate, which uses environment
    crates-io. The check job does not run tools/gate.sh. Every action is pinned to a commit.
    """
    out = [
        f"release.yml lacks: {must}"
        for must in ("environment: crates-io", 'tags: ["v*"]', "contents: read", "needs: check")
        if must not in rel
    ]
    if "secrets." in rel:
        out.append("release.yml: has secrets. text; the publish uses trusted publishing")
    if rel.count("CARGO_REGISTRY_TOKEN") != 1:
        out.append("release.yml: CARGO_REGISTRY_TOKEN must occur exactly once")
    check_part, _, _ = rel.partition("\n  publish-crate:\n")
    if "tools/gate.sh" in check_part:
        out.append("release.yml: the check job runs tools/gate.sh")
    out.extend(
        f"release.yml: action not pinned to a commit: {ref}"
        for ref in re.findall(r"uses:\s*(\S+)", rel)
        if not re.search(r"@[0-9a-f]{40}$", ref)
    )
    jobs = yaml.safe_load(rel).get("jobs", {})
    out.extend(_job_problems(jobs))
    return out


def _job_problems(jobs: dict) -> list[str]:
    """Problems of the jobs: id-token, environment, the publish step and the auth step."""
    out = []
    pc = jobs.get("publish-crate", {})
    if "id-token" in str(jobs.get("check", {})):
        out.append("release.yml: id-token appears in the check job")
    if (pc.get("permissions") or {}).get("id-token") != "write":
        out.append("release.yml: publish-crate lacks id-token: write")
    if pc.get("environment") != "crates-io":
        out.append("release.yml: publish-crate lacks environment crates-io")
    steps = pc.get("steps", [])
    pub = [s for s in steps if "cargo publish --locked" in str(s.get("run", ""))]
    if len(pub) != 1:
        out.append("release.yml: publish-crate needs one cargo publish --locked step")
    else:
        token_env = {"CARGO_REGISTRY_TOKEN": "${{ steps.auth.outputs.token }}"}
        if pub[0].get("env") != token_env:
            out.append(
                "release.yml: publish step env is not only CARGO_REGISTRY_TOKEN from steps.auth"
            )
        if pub[0].get("if") != "steps.exists.outputs.found == 'false'":
            out.append("release.yml: publish step lacks the found == 'false' condition")
    auth = [s for s in steps if "crates-io-auth-action" in str(s.get("uses", ""))]
    if len(auth) != 1 or auth[0].get("id") != "auth":
        out.append("release.yml: publish-crate needs one crates-io-auth-action step with id auth")
    return out


rel = (ROOT / ".github/workflows/release.yml").read_text()
problems += release_problems(rel)
# Negative self-tests: a secrets token, id-token in the check job, or a missing environment
# must each fail the check.
_bad_copies = (
    (
        "secrets token",
        rel.replace(
            "CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}",
            "CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}",
        ),
    ),
    (
        "id-token in the check job",
        rel.replace(
            "  check:\n    runs-on: ubuntu-24.04\n",
            "  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n",
        ),
    ),
    ("missing environment", rel.replace("    environment: crates-io\n", "")),
)
for _name, _bad in _bad_copies:
    if _bad == rel or not release_problems(_bad):
        problems.append(f"release check self-test: the {_name} copy is not rejected")

# The version of Cargo.toml is the version of CITATION.cff, .zenodo.json and the CHANGELOG entry
# (this check was in tools/py_release_mode.py, which went with the Python package).
m = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)
ver = m.group(1) if m else None
if ver is None:
    problems.append("Cargo.toml: no version")
else:
    changelog = (ROOT / "CHANGELOG.md").read_text()
    if not re.search(rf"^## \[{re.escape(ver)}\]", changelog, re.MULTILINE):
        problems.append(f"CHANGELOG.md: no entry '## [{ver}]'")
    citation = (ROOT / "CITATION.cff").read_text()
    if not re.search(rf'^version: "?{re.escape(ver)}"?\s*$', citation, re.MULTILINE):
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
    files = [
        line.strip()
        for line in pathlib.Path(sys.argv[1]).read_text().splitlines()
        if line.strip()
    ]
    for f in files:
        banned = re.match(r"(site|target|wasm|tools|\.github|docs|\.venv)/", f)
        if banned or f == "validation-report.json":
            problems.append(f"crate package holds {f}")
    for need in (
        "Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "CHANGELOG.md",
        "src/lib.rs", "tests/fixtures_replay.rs",
    ):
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
