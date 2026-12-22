"""Central release checks; only the tag workflow invokes preparation and deployment."""

import os
from pathlib import Path
import subprocess
import sys
import urllib.error
import urllib.request
import xml.etree.ElementTree as ET
import zipfile

ROOT = Path(__file__).resolve().parents[2]
NS = {"m": "http://maven.apache.org/POM/4.0.0"}


def main() -> None:
    """Check existence, or prepare signing and reproduce the already tested main jar."""
    pom = ET.parse(ROOT / "java/pom.xml")
    version = pom.findtext("m:version", namespaces=NS)
    if os.environ["GITHUB_REF_NAME"] != f"v{version}":
        sys.exit("ERROR: tag must equal v plus the version in java/pom.xml")
    if len(sys.argv) == 1:
        url = f"https://repo.maven.apache.org/maven2/com/ricemath/ricemath-psychro/{version}/ricemath-psychro-{version}.pom"
        try:
            with urllib.request.urlopen(url, timeout=30) as response:
                if response.status != 200:
                    sys.exit(f"ERROR: unexpected Central response: {response.status}")
            exists = True
        except urllib.error.HTTPError as error:
            if error.code != 404:
                raise
            exists = False
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
            output.write(f"exists={str(exists).lower()}\n")
        print("Version already on Maven Central; nothing to publish" if exists else "Version is new")
        return
    if sys.argv[1:] != ["--prepare"]:
        sys.exit("ERROR: expected no arguments or --prepare")
    required = ("MAVEN_CENTRAL_USERNAME", "MAVEN_CENTRAL_PASSWORD",
                "MAVEN_GPG_PRIVATE_KEY", "MAVEN_GPG_PASSPHRASE")
    missing = [name for name in required if not os.environ.get(name)]
    if missing:
        sys.exit("ERROR: maven-central environment is missing secrets: " + ", ".join(missing))
    subprocess.run(["gpg", "--batch", "--import"],
                   input=os.environ["MAVEN_GPG_PRIVATE_KEY"].encode(), check=True)
    settings = Path(os.environ["RUNNER_TEMP"]) / "maven-settings.xml"
    settings.write_text('''<settings><servers><server><id>central</id>
<username>${env.MAVEN_CENTRAL_USERNAME}</username>
<password>${env.MAVEN_CENTRAL_PASSWORD}</password>
</server></servers></settings>''', encoding="utf-8")
    settings.chmod(0o600)
    # Retain all tested native bytes when Maven rebuilds the release artifact.
    jar = ROOT / f"java/target/ricemath-psychro-{version}.jar"
    with zipfile.ZipFile(jar) as archive:
        for name in archive.namelist():
            if not name.endswith("/") and (name.startswith("native/")
                    or name in ("META-INF/LICENSE-MIT", "META-INF/LICENSE-APACHE", "META-INF/NOTICE")):
                destination = ROOT / "java/src/main/resources" / name
                destination.parent.mkdir(parents=True, exist_ok=True)
                destination.write_bytes(archive.read(name))


if __name__ == "__main__":
    main()
