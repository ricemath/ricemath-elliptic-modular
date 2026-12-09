#!/usr/bin/env python3
"""Check .github/workflows/npm.yml. The npm package is published only on a tag npm-v<version>.

Standard library only. Usage:
  python3 tools/check_npm_workflow.py FILE      check FILE; exit 1 and print FILE:LINE: rule on a failure
  python3 tools/check_npm_workflow.py --self-test
Rules: every `npm publish` without --dry-run is gated on a npm-v tag (not on workflow_dispatch) and
runs in a job with `environment: npm`; the tag pattern is npm-v*; a step checks the tag against the
package.json version; every action is pinned by a 40-character commit sha.
"""
import re
import sys

PUBLISH_RE = re.compile(r'\bnpm publish\b')
TAGS_RE = re.compile(r"^\s*tags:\s*\[\s*'([^']*)'\s*\]")
USES_RE = re.compile(r'^\s*(?:-\s+)?uses:\s*(\S+)')
PINNED_RE = re.compile(r'@[0-9a-f]{40}$')
JOB_RE = re.compile(r'^  ([A-Za-z0-9_-]+):\s*$')
TAG_GATE = "github.ref_type == 'tag'"
NPM_TAG_GATE = "startsWith(github.ref_name, 'npm-v')"


def job_of_lines(lines):
    """Return, per line, the job name it belongs to (None outside jobs:), and the job table."""
    jobs = {}
    owner: list = [None] * len(lines)
    current = None
    in_jobs = False
    for i, line in enumerate(lines):
        if line.startswith('jobs:'):
            in_jobs = True
            continue
        if in_jobs and line and not line[0].isspace() and not line.startswith('#'):
            in_jobs = False
        if in_jobs:
            match = JOB_RE.match(line)
            if match:
                current = match.group(1)
                jobs[current] = {'if': '', 'env': '', 'line': i}
            elif current is not None:
                if line.startswith('    if:'):
                    jobs[current]['if'] = line.split(':', 1)[1].strip()
                elif line.startswith('    environment:'):
                    jobs[current]['env'] = line.split(':', 1)[1].strip()
            owner[i] = current
        else:
            current = None
    return owner, jobs


def step_if(lines, i):
    """Return the `if:` of the step that holds line i (empty when the step has none)."""
    start = i
    while start > 0 and not lines[start].startswith('      - '):
        start -= 1
    k = start
    while k < len(lines) and (k == start or not lines[k].startswith('      - ')):
        if lines[k].startswith('        if:'):
            return lines[k].split(':', 1)[1].strip()
        k += 1
    return ''


def check(text, name):
    """Return a list of 'name:line: rule' strings. An empty list means the file passes."""
    lines = text.split('\n')
    errors = []
    owner, jobs = job_of_lines(lines)

    tags_line = None
    tag_pattern = None
    for i, line in enumerate(lines):
        match = TAGS_RE.match(line)
        if match:
            tags_line = i
            tag_pattern = match.group(1)
    if tag_pattern != 'npm-v*':
        at = tags_line if tags_line is not None else 0
        errors.append((at, 'the tag pattern is not npm-v* (on.push.tags)'))

    has_tag_check = any('npm-v$(' in line and 'package.json' in line and 'version' in line
                        for line in lines)
    if not has_tag_check:
        errors.append((0, 'the tag/version check is missing: a step must test that the tag is '
                          'npm-v plus the wasm/js/package.json version'))

    for i, line in enumerate(lines):
        if line.lstrip().startswith('#') or '--dry-run' in line or not PUBLISH_RE.search(line):
            continue
        job = owner[i]
        info = jobs.get(job, {'if': '', 'env': ''})
        condition = info['if'] + ' ' + step_if(lines, i)
        if TAG_GATE not in condition or NPM_TAG_GATE not in condition:
            errors.append((i, "npm publish without --dry-run can run on workflow_dispatch: "
                              "its job or step needs if: github.ref_type == 'tag' and "
                              "startsWith(github.ref_name, 'npm-v')"))
        if info['env'] != 'npm':
            errors.append((i, 'the job that runs npm publish has no environment: npm'))

    for i, line in enumerate(lines):
        match = USES_RE.match(line)
        if match and not match.group(1).startswith('./') and not PINNED_RE.search(match.group(1)):
            errors.append((i, 'action is not pinned by a 40-character commit sha'))

    return ['%s:%d: %s' % (name, at + 1, rule) for at, rule in sorted(errors)]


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
      - name: Dry run of the publish (manual run only)
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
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
      - name: Check the tag
        working-directory: wasm/js
        run: test "$GITHUB_REF_NAME" = "npm-v$(node -p "require('./package.json').version")" || exit 1
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""


def self_test():
    failures = []

    def expect(label, text, want):
        found = check(text, '<self-test:%s>' % label)
        if want is None:
            if found:
                failures.append('%s: expected pass, got %s' % (label, found))
        elif not any(want in message for message in found):
            failures.append('%s: expected a failure containing %r, got %s' % (label, want, found))

    def variant(label, old, new, want):
        if old not in GOOD:
            failures.append('%s: self-test text does not contain %r' % (label, old))
            return
        expect(label, GOOD.replace(old, new), want)

    expect('good file', GOOD, None)
    variant('publish on workflow_dispatch', "if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')",
            'if: always()', 'workflow_dispatch')
    variant('no environment npm', '    environment: npm\n', '', 'environment: npm')
    variant('tag pattern', "tags: ['npm-v*']", "tags: ['v*']", 'npm-v*')
    variant('tag/version check missing', '"npm-v$(', '"v$(', 'tag/version check is missing')
    variant('unpinned action', '@11bd71901bbe5b1630ceea73d27597364c9af683', '@v4', 'commit sha')
    if failures:
        for failure in failures:
            print('self-test FAILED: ' + failure, file=sys.stderr)
        return 1
    print('self-test OK: 1 good file and 5 failure cases')
    return 0


def main(argv):
    if argv == ['--self-test']:
        return self_test()
    if len(argv) != 1:
        print('usage: check_npm_workflow.py FILE | --self-test', file=sys.stderr)
        return 2
    with open(argv[0], encoding='utf-8') as handle:
        text = handle.read()
    errors = check(text, argv[0])
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print('npm workflow check OK: %s' % argv[0])
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
