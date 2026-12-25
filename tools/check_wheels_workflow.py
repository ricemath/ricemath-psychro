"""Check .github/workflows/wheels.yml: builds on every run, publishes to PyPI only on a py-v* tag.

Also refuse a macOS runner that GitHub retired in any workflow. Needs PyYAML. A self-test runs
first: the check must refuse each damaged copy of the workflow.
"""

import re
import sys
from collections.abc import Iterator
from pathlib import Path

import yaml

WORKFLOWS = Path(__file__).resolve().parents[1] / ".github/workflows"
PIN = re.compile(r"^\s*(?:-\s+)?uses:\s+\S+@[0-9a-f]{40}\s+#\s+\S")
USES = re.compile(r"^\s*(?:-\s+)?uses:")
# GitHub retired the macos-13 and macos-14 runners.
RETIRED = re.compile(r"\bmacos-1[34]\b")
TAG_GATE = "startsWith(github.ref, 'refs/tags/py-v')"
ENVIRONMENT = {"name": "pypi", "url": "https://pypi.org/p/pyrmathpsychro"}


def extra_only(job: dict) -> bool:
    """Return True when every artifact of the job is named extra-* (publish does not take it)."""
    names = [
        str(step.get("with", {}).get("name", ""))
        for step in job.get("steps", [])
        if str(step.get("uses", "")).startswith("actions/upload-artifact@")
    ]
    return bool(names) and all(name.startswith("extra-") for name in names)


def publish_problems(job: dict, builds: list[str]) -> Iterator[str]:
    """Yield the faults of the publish job."""
    needs = job.get("needs", [])
    if sorted([needs] if isinstance(needs, str) else needs) != sorted(builds):
        yield f"publish must need every build job: {builds}"
    if job.get("if") != TAG_GATE:
        yield "publish must run only for refs/tags/py-v"
    if job.get("environment") != ENVIRONMENT:
        yield "publish environment must be pypi with the pyrmathpsychro url"
    if job.get("permissions", {}).get("id-token") != "write":
        yield "publish must have id-token: write"
    steps = [str(step.get("uses", step.get("run", ""))) for step in job.get("steps", [])]
    order = [
        next((i for i, step in enumerate(steps) if part in step), -1)
        for part in (
            "actions/checkout@",
            "actions/download-artifact@",
            "GITHUB_REF_NAME#py-v",
            "pyrmathpsychro-*)",
            "pypa/gh-action-pypi-publish@",
        )
    ]
    if -1 in order or order != sorted(order):
        yield "publish must check out, download, check the version and the names, then publish"


def job_problems(jobs: dict) -> Iterator[str]:
    """Yield the faults of the extra jobs and of the id-token use outside publish."""
    for name in ("sdist", "freethreaded"):
        if name not in jobs or not extra_only(jobs[name]):
            yield f"job {name} must exist and name its artifacts extra-*"
    for name, job in jobs.items():
        text = str(job)
        if name != "publish" and ("id-token" in text or "pypi-publish" in text):
            yield f"only publish may have id-token or the publish action: {name}"


def problems(text: str) -> Iterator[str]:
    """Yield the faults of the text of wheels.yml."""
    data = yaml.safe_load(text)
    # YAML 1.1 reads the key `on` as the boolean true.
    if data.get(True) != {"push": {"tags": ["py-v*"]}, "workflow_dispatch": None}:
        yield "triggers must be workflow_dispatch and a push of a tag py-v*"
    if data.get("permissions") != {"contents": "read"}:
        yield "the workflow permissions must be contents: read"
    jobs = data["jobs"]
    builds = [name for name in jobs if name != "publish" and not extra_only(jobs[name])]
    if "publish" in jobs:
        yield from publish_problems(jobs["publish"], builds)
    else:
        yield "job publish is missing"
    yield from job_problems(jobs)
    if "secrets" in text:
        yield "trusted publishing needs no secret"
    for line in text.splitlines():
        if USES.match(line) and not PIN.match(line):
            yield f"action is not pinned to a 40-hex commit with a version comment: {line.strip()}"


def self_test(text: str) -> Iterator[str]:
    """Yield each damaged copy of the workflow that the check accepts."""
    runner = "    runs-on: ${{ matrix.os }}\n"
    for label, old, new in (
        ("v* tag trigger", "- 'py-v*'", "- 'v*'"),
        ("branch trigger", "    tags:\n      - 'py-v*'", "    branches:\n      - main"),
        ("publish job removed", "\n  publish:\n", "\n  publishx:\n"),
        ("no tag gate", f"    if: {TAG_GATE}\n", ""),
        ("unpinned action", "@3d3c42e5aac5ba805825da76410c181273ba90b1", "@v7"),
        ("id-token in a build job", runner, f"{runner}    permissions:\n      id-token: write\n"),
        ("sdist artifact taken by publish", "name: extra-sdist", "name: wheels-sdist"),
        ("no version check", "GITHUB_REF_NAME#py-v", "GITHUB_REF_NAME#v"),
    ):
        damaged = text.replace(old, new, 1)
        if damaged == text or not list(problems(damaged)):
            yield f"self-test: the check accepts: {label}"
    if not RETIRED.search("os: macos-14") or RETIRED.search("os: macos-15-intel"):
        yield "self-test: the runner check is wrong"


def main() -> int:
    """Run the self-test, then check the workflows."""
    text = (WORKFLOWS / "wheels.yml").read_text(encoding="utf-8")
    found = [*self_test(text), *problems(text)]
    found.extend(
        f"{path.name}: line {number}: retired macOS runner (use macos-15-intel or macos-15)"
        for path in sorted(WORKFLOWS.glob("*.yml"))
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1)
        if RETIRED.search(line)
    )
    for fault in found:
        print(f"check_wheels_workflow: {fault}", file=sys.stderr)
    if not found:
        print("wheels.yml: triggers, publish job, pins and runners are as required")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
