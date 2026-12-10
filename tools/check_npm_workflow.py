"""Check .github/workflows/npm.yml: the npm package is published only on a tag npm-v<version>.

Standard library only. Usage:
  python3 tools/check_npm_workflow.py FILE      check FILE; exit 1 and print FILE:LINE: rule
  python3 tools/check_npm_workflow.py --self-test
Rules: every `npm publish` without --dry-run is gated on a npm-v tag (not on
workflow_dispatch) and runs in a job with `environment: npm`; the tag pattern is npm-v*;
a step checks the tag against the package.json version; every action is pinned by a
40-character commit sha.
"""

import re
import sys
from pathlib import Path

PUBLISH_RE = re.compile(r"\bnpm publish\b")
TAGS_RE = re.compile(r"^\s*tags:\s*\[\s*'([^']*)'\s*\]")
USES_RE = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
PINNED_RE = re.compile(r"@[0-9a-f]{40}$")
JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
TAG_GATE = "github.ref_type == 'tag'"
NPM_TAG_GATE = "startsWith(github.ref_name, 'npm-v')"
TAG_CHECK_MISSING = (
    "the tag/version check is missing: a step must test that the tag is "
    "npm-v plus the wasm/js/package.json version"
)
PUBLISH_UNGATED = (
    "npm publish without --dry-run can run on workflow_dispatch: "
    "its job or step needs if: github.ref_type == 'tag' and "
    "startsWith(github.ref_name, 'npm-v')"
)
NO_ENVIRONMENT = "the job that runs npm publish has no environment: npm"
NOT_PINNED = "action is not pinned by a 40-character commit sha"


def job_table(lines: list[str]) -> tuple[list[str | None], dict[str, dict[str, str]]]:
    """Return the job name of each line and the if: and environment: of each job."""
    jobs: dict[str, dict[str, str]] = {}
    owner: list[str | None] = [None] * len(lines)
    current: str | None = None
    in_jobs = False
    for i, line in enumerate(lines):
        if line.startswith("jobs:"):
            in_jobs = True
            continue
        if in_jobs and line and not line[0].isspace() and not line.startswith("#"):
            in_jobs = False
        if not in_jobs:
            current = None
            continue
        match = JOB_RE.match(line)
        if match:
            current = match.group(1)
            jobs[current] = {"if": "", "env": ""}
        elif current is not None:
            if line.startswith("    if:"):
                jobs[current]["if"] = line.split(":", 1)[1].strip()
            elif line.startswith("    environment:"):
                jobs[current]["env"] = line.split(":", 1)[1].strip()
        owner[i] = current
    return owner, jobs


def step_if(lines: list[str], i: int) -> str:
    """Return the if: of the step that holds line i (empty when the step has none)."""
    start = i
    while start > 0 and not lines[start].startswith("      - "):
        start -= 1
    k = start
    while k < len(lines) and (k == start or not lines[k].startswith("      - ")):
        if lines[k].startswith("        if:"):
            return lines[k].split(":", 1)[1].strip()
        k += 1
    return ""


def tag_pattern_errors(lines: list[str]) -> list[tuple[int, str]]:
    """Return an error when on.push.tags is not npm-v*."""
    tags_line = None
    tag_pattern = None
    for i, line in enumerate(lines):
        match = TAGS_RE.match(line)
        if match:
            tags_line = i
            tag_pattern = match.group(1)
    if tag_pattern == "npm-v*":
        return []
    at = tags_line if tags_line is not None else 0
    return [(at, "the tag pattern is not npm-v* (on.push.tags)")]


def tag_check_errors(lines: list[str]) -> list[tuple[int, str]]:
    """Return an error when no step compares the tag with the package.json version."""
    found = any(
        "npm-v$(" in line and "package.json" in line and "version" in line
        for line in lines
    )
    return [] if found else [(0, TAG_CHECK_MISSING)]


def publish_errors(lines: list[str]) -> list[tuple[int, str]]:
    """Return errors for each npm publish (without --dry-run) that is ungated or unguarded."""
    owner, jobs = job_table(lines)
    errors: list[tuple[int, str]] = []
    for i, line in enumerate(lines):
        if line.lstrip().startswith("#") or "--dry-run" in line:
            continue
        if not PUBLISH_RE.search(line):
            continue
        info = jobs.get(owner[i] or "", {"if": "", "env": ""})
        condition = info["if"] + " " + step_if(lines, i)
        if TAG_GATE not in condition or NPM_TAG_GATE not in condition:
            errors.append((i, PUBLISH_UNGATED))
        if info["env"] != "npm":
            errors.append((i, NO_ENVIRONMENT))
    return errors


def pin_errors(lines: list[str]) -> list[tuple[int, str]]:
    """Return an error for each action that is not pinned by a full commit sha."""
    errors: list[tuple[int, str]] = []
    for i, line in enumerate(lines):
        match = USES_RE.match(line)
        if match is None or match.group(1).startswith("./"):
            continue
        if not PINNED_RE.search(match.group(1)):
            errors.append((i, NOT_PINNED))
    return errors


def check(text: str, name: str) -> list[str]:
    """Return 'name:line: rule' strings. An empty list means the file passes."""
    lines = text.split("\n")
    errors = (
        tag_pattern_errors(lines)
        + tag_check_errors(lines)
        + publish_errors(lines)
        + pin_errors(lines)
    )
    return [f"{name}:{at + 1}: {rule}" for at, rule in sorted(errors)]


CHECKOUT = "      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2"
TAG_CHECK_RUN = (
    '        run: test "$GITHUB_REF_NAME" = "npm-v$(node -p "'
    "require('./package.json').version"
    ')" || exit 1'
)

GOOD_LINES: list[str] = [
    "name: npm",
    "on:",
    "  push:",
    "    tags: ['npm-v*']",
    "  workflow_dispatch:",
    "permissions:",
    "  contents: read",
    "jobs:",
    "  build:",
    "    runs-on: ubuntu-24.04",
    "    steps:",
    CHECKOUT,
    "      - name: Dry run of the publish (manual run only)",
    "        if: github.event_name == 'workflow_dispatch'",
    "        run: npm publish --dry-run --access public",
    "        working-directory: wasm/js",
    "  publish:",
    "    needs: build",
    "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')",
    "    runs-on: ubuntu-24.04",
    "    environment: npm",
    "    permissions:",
    "      contents: read",
    "      id-token: write",
    "    steps:",
    CHECKOUT,
    "      - name: Check the tag",
    "        working-directory: wasm/js",
    TAG_CHECK_RUN,
    "      - run: npm publish --provenance --access public",
    "        working-directory: wasm/js",
    "",
]
GOOD = "\n".join(GOOD_LINES)


def self_test() -> int:
    """Run the checks on one good file and on one file for each failure. Return exit code."""
    failures: list[str] = []

    def expect(label: str, text: str, want: str | None) -> None:
        found = check(text, f"<self-test:{label}>")
        if want is None:
            if found:
                failures.append(f"{label}: expected pass, got {found}")
        elif not any(want in message for message in found):
            failures.append(
                f"{label}: expected a failure containing {want!r}, got {found}"
            )

    def variant(label: str, old: str, new: str, want: str) -> None:
        if old not in GOOD:
            failures.append(f"{label}: self-test text does not contain {old!r}")
            return
        expect(label, GOOD.replace(old, new), want)

    expect("good file", GOOD, None)
    variant(
        "publish on workflow_dispatch",
        "if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')",
        "if: always()",
        "workflow_dispatch",
    )
    variant("no environment npm", "    environment: npm\n", "", "environment: npm")
    variant("tag pattern", "tags: ['npm-v*']", "tags: ['v*']", "npm-v*")
    variant(
        "tag/version check missing", '"npm-v$(', '"v$(', "tag/version check is missing"
    )
    variant(
        "unpinned action",
        "@11bd71901bbe5b1630ceea73d27597364c9af683",
        "@v4",
        "commit sha",
    )
    if failures:
        for failure in failures:
            sys.stderr.write(f"self-test FAILED: {failure}\n")
        return 1
    sys.stdout.write("self-test OK: 1 good file and 5 failure cases\n")
    return 0


def main(argv: list[str]) -> int:
    """Check the file named in argv, or run the self-test. Return the exit code."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        sys.stderr.write("usage: check_npm_workflow.py FILE | --self-test\n")
        return 2
    text = Path(argv[0]).read_text(encoding="utf-8")
    errors = check(text, argv[0])
    for error in errors:
        sys.stderr.write(error + "\n")
    if errors:
        return 1
    sys.stdout.write(f"npm workflow check OK: {argv[0]}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
