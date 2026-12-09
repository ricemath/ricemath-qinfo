"""Check .github/workflows/npm.yml with plain text rules (standard library only).

The workflow cannot publish from the factory, so the gate checks its structure offline:
the tag trigger npm-v*, the workflow_dispatch trigger, a publish only on a push of a tag
npm-v* and only in a job with environment npm, a dry run on a manual run, the tag/version
check, and a 40-hex commit pin on every uses: line.

Usage: python3 -I tools/check_npm_workflow.py [PATH]
       python3 -I tools/check_npm_workflow.py --self-test
"""

import pathlib
import re
import sys
from collections.abc import Callable

DEFAULT = pathlib.Path(".github/workflows/npm.yml")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
JOB_IF = re.compile(r"^    if:")
TAGS = re.compile(r"^\s*tags:")
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
PIN = re.compile(r"[^@\s]+@[0-9a-f]{40}")
PUBLISH = re.compile(r"\bnpm publish\b")
TAG_CONDITIONS = (
    "github.event_name == 'push'",
    "github.ref_type == 'tag'",
    "startsWith(github.ref_name, 'npm-v')",
)
ENVIRONMENT = re.compile(
    r"^    environment:[ \t]*(?:npm[ \t]*$|\n[ \t]+name:[ \t]*npm[ \t]*$)", re.MULTILINE
)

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
      - name: Check the tag against the package version
        if: github.ref_type == 'tag'
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          if [ "$TAG" != "npm-v$version" ]; then
            exit 1
          fi
      - run: bash wasm/build-npm.sh
      - name: Dry run of the publish (manual run only)
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
  publish:
    needs: build
    @@IF@@
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020 # v4.4.0
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""
PUBLISH_IF = (
    "    if: github.event_name == 'push' && github.ref_type == 'tag' && "
    "startsWith(github.ref_name, 'npm-v')"
)
GOOD = GOOD.replace("    @@IF@@", PUBLISH_IF)


def jobs(lines: list[str]) -> list[tuple[str, int, int]]:
    """Return (name, first line index, end line index) for each job under jobs:."""
    found: list[list[object]] = []
    in_jobs = False
    for index, line in enumerate(lines):
        if line.rstrip() == "jobs:":
            in_jobs = True
            continue
        match = JOB.match(line) if in_jobs else None
        if match:
            if found:
                found[-1][2] = index
            found.append([match.group(1), index, len(lines)])
    return [(str(name), int(start), int(end)) for name, start, end in found]


def check_triggers(lines: list[str], fail: Callable[[int, str], None]) -> None:
    """Check the workflow_dispatch trigger and the npm-v* tag pattern."""
    if not any(line.strip() == "workflow_dispatch:" for line in lines):
        fail(0, "trigger: workflow_dispatch is missing")
    tag_lines = [i for i, line in enumerate(lines) if TAGS.match(line)]
    if not tag_lines:
        fail(0, "tag pattern: no tags trigger; it must be npm-v*")
    for index in tag_lines:
        if re.findall(r"['\"]([^'\"]*)['\"]", lines[index]) != ["npm-v*"]:
            fail(index, "tag pattern: the tag trigger must be exactly npm-v*")


def check_jobs(lines: list[str], fail: Callable[[int, str], None]) -> None:
    """Check that each npm publish without --dry-run is gated to a tag in environment npm."""
    for job, start, end in jobs(lines):
        block = "\n".join(lines[start:end])
        condition = " ".join(lines[i] for i in range(start, end) if JOB_IF.match(lines[i]))
        for index in range(start, end):
            if not PUBLISH.search(lines[index]) or "--dry-run" in lines[index]:
                continue
            if not all(part in condition for part in TAG_CONDITIONS):
                fail(
                    index,
                    f"job {job}: npm publish without --dry-run can run on workflow_dispatch; "
                    "its job if: must require a push of a tag npm-v*",
                )
            if not ENVIRONMENT.search(block):
                fail(index, f"job {job}: the publish has no environment: npm")


def check(text: str, name: str) -> list[str]:
    """Return a list of error strings, each naming the file and the line."""
    lines = text.splitlines()
    errors: list[str] = []

    def fail(index: int, message: str) -> None:
        errors.append(f"{name}:{index + 1}: {message}")

    check_triggers(lines, fail)
    check_jobs(lines, fail)
    if "wasm/js/package.json" not in text or not re.search(r"npm-v\$", text):
        errors.append(
            f"{name}: tag/version check missing: no step compares the tag with "
            "npm-v plus the version of wasm/js/package.json"
        )
    for index, line in enumerate(lines):
        match = USES.match(line)
        if match and not PIN.fullmatch(match.group(1)):
            fail(index, "action must be pinned by a 40-character commit sha")
    return errors


def self_test() -> int:
    """Check that the good file passes and that each rule rejects its bad file."""
    failures: list[str] = []
    if check(GOOD, "good.yml"):
        failures.append("the good file was rejected")
    cases = (
        (
            "dispatch publish without dry-run",
            "npm publish --dry-run --access public",
            "npm publish --access public",
            "can run on workflow_dispatch",
        ),
        (
            "publish without environment npm",
            "    environment: npm\n",
            "",
            "has no environment: npm",
        ),
        ("tag pattern not npm-v*", "tags: ['npm-v*']", "tags: ['v*']", "tag pattern"),
        (
            "tag/version check missing",
            "wasm/js/package.json",
            "wasm/js/other.json",
            "tag/version check missing",
        ),
        (
            "action not pinned by sha",
            "actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020",
            "actions/setup-node@v4",
            "40-character commit sha",
        ),
    )
    for label, old, new, expected in cases:
        if GOOD.count(old) != 1:
            failures.append(f"{label}: the test text is not unique")
            continue
        errors = check(GOOD.replace(old, new), "bad.yml")
        if not any(expected in error for error in errors):
            failures.append(f"{label}: expected an error with '{expected}', got {errors}")
        elif not any(error.startswith("bad.yml") for error in errors):
            failures.append(f"{label}: the error does not name the file")
    if failures:
        for failure in failures:
            print(f"check_npm_workflow self-test: {failure}", file=sys.stderr)
        return 1
    print("check_npm_workflow self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Check the workflow file named by argv, or run the self-test."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    path = pathlib.Path(argv[1]) if len(argv) > 1 else DEFAULT
    errors = check(path.read_text(encoding="utf-8"), str(path))
    for error in errors:
        print(f"check_npm_workflow: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
