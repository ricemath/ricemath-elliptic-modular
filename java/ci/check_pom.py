"""Check java/pom.xml and .github/workflows/maven.yml (standard library only).

Given pom.xml, when the gate reads it, then it has the fields that Maven Central requires, no
dependency, and the version of Cargo.toml. Given maven.yml, when it is read, then only a v* tag
publishes, each action has a full commit id and no uses line names a workflow of another repository.
"""
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

NS = {"m": "http://maven.apache.org/POM/4.0.0"}
TAGS = (
    "groupId", "artifactId", "version", "name", "description", "url", "licenses", "developers",
    "scm",
)


def _text(root: ET.Element, tag: str) -> str:
    """Return the text of the child tag of root, or an empty string."""
    node = root.find("m:" + tag, NS)
    return "" if node is None or node.text is None else node.text


def check_pom(pom_path: str, cargo_path: str) -> str | None:
    """Return a problem text for the pom file, or None when it is right."""
    # The pom is a file of this repository, not input from outside.
    parser = ET.XMLPullParser(events=("end",))
    parser.feed(Path(pom_path).read_bytes())
    parser.close()
    # The last end event is the end of the root element.
    root: ET.Element | None = None
    for event in parser.read_events():
        element = event[1]
        if isinstance(element, ET.Element):
            root = element
    if root is None:
        root = ET.Element("project")  # an empty pom then lacks the first tag
    for tag in TAGS:
        if root.find("m:" + tag, NS) is None:
            return f"{pom_path} lacks {tag}"
    if len(root.findall("m:licenses/m:license", NS)) != 2:
        return f"{pom_path} needs the two licences MIT and Apache-2.0"
    if root.find("m:dependencies", NS) is not None:
        return f"{pom_path} must have no dependency"
    coordinates = (_text(root, "groupId"), _text(root, "artifactId"))
    if coordinates != ("com.ricemath", "ricemath-elliptic-modular"):
        return f"{pom_path} coordinates are wrong"
    cargo_text = Path(cargo_path).read_text(encoding="utf-8")
    found = re.search(r'^version = "([^"]*)"', cargo_text, re.MULTILINE)
    cargo = found.group(1) if found else ""
    pom = _text(root, "version")
    if pom != cargo:
        return f"{pom_path} version {pom} differs from {cargo_path} version {cargo}"
    return None


def check_flow(flow_path: str) -> str | None:
    """Return a problem text for the workflow file, or None when it is right."""
    flow = Path(flow_path).read_text(encoding="utf-8")
    for line in flow.splitlines():
        match = re.match(r"\s*(?:-\s*)?uses:\s*(\S+)", line)
        if match is None:
            continue
        ref = match.group(1)
        pinned = re.fullmatch(r"[\w.-]+/[\w./-]+@[0-9a-f]{40}", ref)
        if not pinned or ref.startswith("ricemath/") or ".yml@" in ref:
            return f"{flow_path}: bad uses line: {line.strip()}"
    if "environment: maven-central" not in flow:
        return f"{flow_path}: the publish job needs the environment maven-central"
    ifs = [line for line in flow.splitlines() if "refs/tags/" in line]
    if not ifs or any("refs/tags/v'" not in line for line in ifs):
        return f"{flow_path}: only a v* tag may publish"
    return None


def check(pom_path: str, cargo_path: str, flow_path: str) -> str | None:
    """Return the first problem of the pom or the workflow, or None."""
    return check_pom(pom_path, cargo_path) or check_flow(flow_path)


if __name__ == "__main__":
    problem = check(*sys.argv[1:4])
    if problem:
        sys.exit(problem)
    print("java pom and maven workflow ok")
