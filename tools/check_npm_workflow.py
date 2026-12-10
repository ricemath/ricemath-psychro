"""Check .github/workflows/npm.yml: npm publishes only from a tag npm-v<version>.

Rules (each failure names the file, the line and the rule):
  publish-dispatch     an `npm publish` without --dry-run has no if that requires a tag
  publish-environment  an `npm publish` without --dry-run is not in a job with environment: npm
  tag-pattern          the push tag pattern is not npm-v*
  tag-version-check    no step checks the tag against npm-v plus the package.json version
  action-pin           a uses: line is not pinned by a 40-character commit sha

Standard library only. The workflow file is plain block YAML, so the checks read lines.

Usage:
  check_npm_workflow.py FILE
  check_npm_workflow.py --self-test
"""

import re
import sys
import tempfile
from pathlib import Path

PUBLISH_RE = re.compile(r"\bnpm\s+publish\b")
JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
JOB_ENV_RE = re.compile(r"^    environment:\s*(.*?)\s*$")
JOB_IF_RE = re.compile(r"^    if:\s*(.*?)\s*$")
STEP_IF_RE = re.compile(r"^        if:\s*(.*?)\s*$")
TAGS_RE = re.compile(r"^\s+tags:\s*\[(.*)\]\s*$")
USES_RE = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
SHA_RE = re.compile(r"@[0-9a-f]{40}$")
TAG_CONDITION = "github.ref_type == 'tag'"

Error = tuple[int, str, str]


def parse_jobs(lines: list[str]) -> list[dict]:
    """Return the jobs with their job-level lines and their steps (lists of (line, text))."""
    jobs: list[dict] = []
    in_jobs = False
    job: dict | None = None
    step: list[tuple[int, str]] | None = None
    for number, text in enumerate(lines, 1):
        if text.rstrip() == "jobs:":
            in_jobs = True
            continue
        if not in_jobs:
            continue
        match = JOB_RE.match(text)
        if match:
            job = {"name": match.group(1), "lines": [], "steps": []}
            jobs.append(job)
            step = None
            continue
        if job is None:
            continue
        job["lines"].append((number, text))
        if text.startswith("      - "):
            step = [(number, text)]
            job["steps"].append(step)
        elif step is not None and (text.startswith("        ") or not text.strip()):
            step.append((number, text))
        else:
            step = None
    return jobs


def last_match(lines: list[tuple[int, str]], pattern: re.Pattern[str]) -> str | None:
    """Return the first group of the last line that matches the pattern, or None."""
    value = None
    for _number, text in lines:
        match = pattern.match(text)
        if match:
            value = match.group(1)
    return value


def publish_errors(jobs: list[dict]) -> list[Error]:
    """Return the errors of every npm publish without --dry-run."""
    errors: list[Error] = []
    for job in jobs:
        job_if = last_match(job["lines"], JOB_IF_RE)
        environment = last_match(job["lines"], JOB_ENV_RE)
        for step in job["steps"]:
            step_if = last_match(step, STEP_IF_RE)
            condition = " ".join(part for part in (job_if, step_if) if part)
            for number, text in step:
                if not PUBLISH_RE.search(text) or "--dry-run" in text:
                    continue
                if TAG_CONDITION not in condition:
                    message = ("npm publish without --dry-run can run on workflow_dispatch; "
                               "require github.ref_type == 'tag'")
                    errors.append((number, "publish-dispatch", message))
                if environment != "npm":
                    message = ("npm publish without --dry-run is not in a job "
                               "with environment: npm")
                    errors.append((number, "publish-environment", message))
    return errors


def tag_pattern_errors(lines: list[str]) -> list[Error]:
    """Return the errors of the push tag patterns."""
    tag_lines = [(number, text) for number, text in enumerate(lines, 1) if TAGS_RE.match(text)]
    if not tag_lines:
        return [(1, "tag-pattern", "no push tag pattern found; it must be npm-v*")]
    errors: list[Error] = []
    for number, text in tag_lines:
        match = TAGS_RE.match(text)
        items = []
        if match is not None:
            items = [item.strip().strip("'\"") for item in match.group(1).split(",")]
        if items != ["npm-v*"]:
            errors.append((number, "tag-pattern", "tag pattern is not npm-v*"))
    return errors


def tag_check_errors(jobs: list[dict]) -> list[Error]:
    """Return an error when no step checks the tag against npm-v plus the package.json version."""
    for job in jobs:
        for step in job["steps"]:
            body = "\n".join(text for _number, text in step)
            if "npm-v" in body and "package.json" in body:
                return []
    return [(1, "tag-version-check",
             "no step checks the tag against npm-v plus the package.json version")]


def pin_errors(lines: list[str]) -> list[Error]:
    """Return the errors of every uses: line that is not pinned by a 40-character sha."""
    errors: list[Error] = []
    for number, text in enumerate(lines, 1):
        match = USES_RE.match(text)
        if match and not SHA_RE.search(match.group(1)):
            errors.append((number, "action-pin",
                           "action is not pinned by a 40-character sha: " + match.group(1)))
    return errors


def check_text(text: str) -> list[Error]:
    """Return the (line, rule, message) errors of the workflow text."""
    lines = text.split("\n")
    jobs = parse_jobs(lines)
    return (publish_errors(jobs) + tag_pattern_errors(lines)
            + tag_check_errors(jobs) + pin_errors(lines))


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Tag must be npm-v plus the package.json version
        if: github.ref_type == 'tag'
        run: |
          want="npm-v$(node -p "require('./wasm/js/package.json').version")"
          test "$GITHUB_REF_NAME" = "$want"
      - name: Dry run of the publish
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""

PUBLISH_IF = "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n"


def self_test() -> int:
    """Run each failure case and the good file; return 0 when all cases behave."""
    cases = {
        "good": (GOOD, None),
        "dispatch-publish": (GOOD.replace(PUBLISH_IF, ""), "publish-dispatch"),
        "no-environment": (GOOD.replace("    environment: npm\n", ""), "publish-environment"),
        "tag-pattern": (GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "tag-pattern"),
        "no-tag-check": (GOOD.replace("package.json", "pkg.json"), "tag-version-check"),
        "unpinned-action": (re.sub(r"(actions/checkout@)[0-9a-f]{40}", r"\1v4", GOOD),
                            "action-pin"),
    }
    failed = 0
    with tempfile.TemporaryDirectory() as tmp:
        for name, (text, rule) in cases.items():
            path = Path(tmp) / (name + ".yml")
            path.write_text(text, encoding="utf-8")
            errors = check_text(path.read_text(encoding="utf-8"))
            if rule is None:
                if errors:
                    failed += 1
                    print(f"self-test FAILED: {name} should pass: {errors!r}")
                continue
            hits = [error for error in errors if error[1] == rule]
            if not hits:
                failed += 1
                print(f"self-test FAILED: {name} should fail with {rule}: {errors!r}")
            elif not all(error[0] >= 1 for error in hits):
                failed += 1
                print(f"self-test FAILED: {name} has no line number")
    if failed:
        return 1
    print(f"self-test OK: {len(cases)} cases")
    return 0


def main(argv: list[str]) -> int:
    """Check the file named in argv, or run the self-test; return the exit status."""
    if len(argv) == 2 and argv[1] == "--self-test":
        return self_test()
    if len(argv) != 2:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[1]
    errors = check_text(Path(path).read_text(encoding="utf-8"))
    for number, rule, message in errors:
        print(f"{path}:{number}: {rule}: {message}", file=sys.stderr)
    if errors:
        return 1
    print(f"npm workflow check OK: {path}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
