#!/usr/bin/env python3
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
JOB_KEY_RE = re.compile(r"^    (if|environment):\s*(.*?)\s*$")
STEP_IF_RE = re.compile(r"^        if:\s*(.*?)\s*$")
TAGS_RE = re.compile(r"^\s+tags:\s*\[(.*)\]\s*$")
USES_RE = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
SHA_RE = re.compile(r"@[0-9a-f]{40}$")
TAG_CONDITION = "github.ref_type == 'tag'"


def parse_jobs(lines):
    """Return the jobs as dicts with the job lines and the steps (lists of (line, text))."""
    jobs = []
    in_jobs = False
    job = None
    step = None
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


def job_value(job, pattern):
    for number, text in job["lines"]:
        match = pattern.match(text)
        if match:
            return number, match.group(2)
    return None


def check_text(text):
    """Return a list of (line, rule, message) for the workflow text."""
    lines = text.split("\n")
    errors = []
    jobs = parse_jobs(lines)

    for job in jobs:
        job_if = job_value(job, JOB_KEY_RE) if False else None
        job_if = None
        environment = None
        for number, line in job["lines"]:
            match = re.match(r"^    if:\s*(.*?)\s*$", line)
            if match:
                job_if = match.group(1)
            match = JOB_KEY_RE.match(line)
            if match and match.group(1) == "environment":
                environment = match.group(2)
        for step in job["steps"]:
            step_if = None
            for number, line in step:
                match = STEP_IF_RE.match(line)
                if match:
                    step_if = match.group(1)
            for number, line in step:
                if not PUBLISH_RE.search(line) or "--dry-run" in line:
                    continue
                condition = " ".join(part for part in (job_if, step_if) if part)
                if TAG_CONDITION not in condition:
                    errors.append((number, "publish-dispatch",
                                   "npm publish without --dry-run can run on workflow_dispatch; "
                                   "require github.ref_type == 'tag'"))
                if environment != "npm":
                    errors.append((number, "publish-environment",
                                   "npm publish without --dry-run is not in a job with environment: npm"))

    tag_lines = [(n, t) for n, t in ((i, l) for i, l in enumerate(lines, 1)) if TAGS_RE.match(t)]
    if not tag_lines:
        errors.append((1, "tag-pattern", "no push tag pattern found; it must be npm-v*"))
    for number, line in tag_lines:
        items = [item.strip().strip("'\"") for item in TAGS_RE.match(line).group(1).split(",")]
        if items != ["npm-v*"]:
            errors.append((number, "tag-pattern", "tag pattern is not npm-v*"))

    has_tag_check = False
    for job in jobs:
        for step in job["steps"]:
            body = "\n".join(text for _, text in step)
            if "npm-v" in body and "package.json" in body:
                has_tag_check = True
    if not has_tag_check:
        errors.append((1, "tag-version-check",
                       "no step checks the tag against npm-v plus the package.json version"))

    for number, line in enumerate(lines, 1):
        match = USES_RE.match(line)
        if match and not SHA_RE.search(match.group(1)):
            errors.append((number, "action-pin",
                           "action is not pinned by a 40-character sha: " + match.group(1)))
    return errors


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


def self_test():
    cases = {
        "good": (GOOD, None),
        "dispatch-publish": (
            GOOD.replace("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""),
            "publish-dispatch"),
        "no-environment": (GOOD.replace("    environment: npm\n", ""), "publish-environment"),
        "tag-pattern": (GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "tag-pattern"),
        "no-tag-check": (GOOD.replace("package.json", "pkg.json"), "tag-version-check"),
        "unpinned-action": (re.sub(r"(actions/checkout@)[0-9a-f]{40}", r"\1v4", GOOD), "action-pin"),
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
                    print("self-test FAILED: %s should pass: %r" % (name, errors))
                continue
            hits = [e for e in errors if e[1] == rule]
            if not hits:
                failed += 1
                print("self-test FAILED: %s should fail with %s: %r" % (name, rule, errors))
            elif not all(isinstance(e[0], int) and e[0] >= 1 for e in hits):
                failed += 1
                print("self-test FAILED: %s has no line number" % name)
    if failed:
        return 1
    print("self-test OK: %d cases" % len(cases))
    return 0


def main(argv):
    if len(argv) == 2 and argv[1] == "--self-test":
        return self_test()
    if len(argv) != 2:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[1]
    errors = check_text(Path(path).read_text(encoding="utf-8"))
    for number, rule, message in errors:
        print("%s:%d: %s: %s" % (path, number, rule, message), file=sys.stderr)
    if errors:
        return 1
    print("npm workflow check OK: %s" % path)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
