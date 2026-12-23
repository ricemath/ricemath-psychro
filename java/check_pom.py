"""Check java/pom.xml and .github/workflows/maven.yml. Standard library only; nothing is downloaded.

Rules (each failure names the rule):
  pom-well-formed      pom.xml parses as XML
  pom-fields           the fields that Maven Central requires are present and have the agreed values
  pom-version          the pom version equals the version of Cargo.toml
  maven-publish-tag    the workflow publishes only from a v* tag push, in environment maven-central
  maven-pin            each action uses a full commit id and no ricemath workflow

Usage: check_pom.py POM CARGO_TOML MAVEN_YML
"""

import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path
from typing import NoReturn, cast

NS = {"m": "http://maven.apache.org/POM/4.0.0"}


def fail(rule: str, text: str) -> NoReturn:
    """Report the failed rule and stop the check."""
    print(f"check_java_pom: {rule}: {text}", file=sys.stderr)
    sys.exit(1)


def text(root: ET.Element, path: str) -> str:
    """Read a trimmed POM element, or return an empty string if absent."""
    node = root.find(path, NS)
    return (node.text or "").strip() if node is not None else ""


def check_pom(pom: str, cargo: str) -> None:
    """Check the POM metadata, attached jars and version against Cargo.toml."""
    try:
        parser = ET.XMLPullParser()
        parser.feed(Path(pom).read_bytes())
        parser.close()
        events = cast("list[tuple[str, ET.Element]]", list(parser.read_events()))
        root = events[-1][1]
    except ET.ParseError as error:
        fail("pom-well-formed", str(error))
    check_fields(root)
    match = re.search(r'^version\s*=\s*"([^"]+)"', Path(cargo).read_text(), re.MULTILINE)
    if not match or text(root, "m:version") != match.group(1):
        fail("pom-version", f"pom version {text(root, 'm:version')} differs from Cargo.toml")


def check_fields(root: ET.Element) -> None:
    """Check the metadata and source and javadoc jar plugins."""
    for path, want in (
        ("m:groupId", "com.ricemath"),
        ("m:artifactId", "ricemath-psychro"),
        ("m:url", "https://ricemath.com"),
    ):
        if text(root, path) != want:
            fail("pom-fields", f"{path} must be {want}")
    for path in (
        "m:name", "m:description", "m:scm/m:url", "m:scm/m:connection",
        "m:developers/m:developer/m:name",
    ):
        if not text(root, path):
            fail("pom-fields", f"{path} is missing")
    names = [(n.text or "") for n in root.findall("m:licenses/m:license/m:name", NS)]
    if not any("MIT" in n for n in names) or not any("Apache" in n for n in names):
        fail("pom-fields", "both licences (MIT, Apache-2.0) are needed")
    if root.findall("m:dependencies/m:dependency", NS):
        fail("pom-fields", "the pom must have no dependency")
    plugins = {
        p.findtext("m:artifactId", "", NS)
        for p in root.findall("m:build/m:plugins/m:plugin", NS)
    }
    for need in ("maven-source-plugin", "maven-javadoc-plugin"):
        if need not in plugins:
            fail("pom-fields", f"{need} is missing (source and javadoc jars)")

def check_workflow(workflow: str) -> None:
    """Check the tag publication guard and action commit pins."""
    lines = Path(workflow).read_text().splitlines()
    body = "\n".join(lines)
    if not re.search(r"tags:\s*\['v\*'\]", body):
        fail("maven-publish-tag", "the push trigger must be tags: ['v*'] only")
    if "environment: maven-central" not in body:
        fail("maven-publish-tag", "the publish job needs environment: maven-central")
    if ("startsWith(github.ref, 'refs/tags/v')" not in body
            or "github.event_name == 'push'" not in body):
        fail("maven-publish-tag", "the publish job needs an if that requires a v* tag push")
    for number, line in enumerate(lines, 1):
        found = re.match(r"^\s*(?:-\s+)?uses:\s*(\S+)", line)
        if not found:
            continue
        action = found.group(1)
        if not re.search(r"@[0-9a-f]{40}$", action) or action.startswith("ricemath/"):
            fail("maven-pin", f"line {number}: {line.strip()}")

def main(pom: str, cargo: str, workflow: str) -> None:
    """Check both packaging inputs without downloading anything."""
    check_pom(pom, cargo)
    check_workflow(workflow)
    print("check_java_pom: ok")


if __name__ == "__main__":
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    main(*sys.argv[1:])
