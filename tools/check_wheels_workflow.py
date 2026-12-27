"""Check .github/workflows/wheels.yml with plain text rules (standard library only).

The workflow cannot run in the factory, so the gate checks its structure offline:
the py-v* trigger, the job order (publish needs wheels), the id-token permission only on
publish, the version check before the upload, and a 40-hex commit pin with a version
comment on every uses: line. Run with --self-test to check that each rule rejects a bad file.
"""

import pathlib
import re
import sys

WORKFLOW_DIR = pathlib.Path(".github/workflows")
WORKFLOW = WORKFLOW_DIR / "wheels.yml"
RETIRED = re.compile(r"\bmacos-1[34]\b")
ML = re.MULTILINE
PIN = re.compile(
    r"^\s*(?:-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?"
    r"@[0-9a-f]{40} # v\d+(?:\.\d+)*\s*$"
)
USES = re.compile(r"^\s*(?:-\s+)?uses:")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH_ACTION = "pypa/gh-action-pypi-publish@"
# A commit that does not exist in pypa/gh-action-pypi-publish; the release run failed on it.
BAD_PUBLISH_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_PUBLISH_PIN = "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"
Jobs = list[tuple[str, list[str]]]

# Each rule of the publish job: a regular expression that must match, and the error text.
PUBLISH_RULES = (
    (r"^    needs:\s*\[?\s*wheels\s*\]?\s*$", "publish must need wheels"),
    (r"^    runs-on:\s*ubuntu-24\.04\s*$", "publish must run on ubuntu-24.04"),
    (
        r"^    if:\s*startsWith\(github\.ref,\s*'refs/tags/py-v'\)\s*$",
        "publish must run only when github.ref starts with refs/tags/py-v",
    ),
    (r"^    environment:\n      name: pypi\n", "publish must use the environment pypi"),
    (
        r"^      url: https://pypi\.org/p/pyrmathqinfo\s*$",
        "publish environment url must be https://pypi.org/p/pyrmathqinfo",
    ),
    (
        r"^    permissions:\n(?:      [a-z-]+: [a-z]+\n)*      id-token: write\n",
        "publish must have permissions id-token: write",
    ),
    (r"^      contents: read\s*$", "publish must have permissions contents: read"),
)


def split_jobs(lines: list[str]) -> tuple[list[str], Jobs]:
    """Return the top-level lines and an ordered list of (job name, job lines)."""
    top: list[str] = []
    jobs: Jobs = []
    current: tuple[str, list[str]] | None = None
    in_jobs = False
    for line in lines:
        if re.match(r"^\S", line):
            in_jobs = line.rstrip() == "jobs:"
            current = None
            top.append(line)
            continue
        match = JOB.match(line) if in_jobs else None
        if match:
            current = (match.group(1), [])
            jobs.append(current)
        elif current is not None:
            current[1].append(line)
        else:
            top.append(line)
    return top, jobs


def check_trigger(top: list[str], errors: list[str]) -> None:
    """Check the on: block and the workflow-level permissions."""
    text = "\n".join(top)
    if not re.search(r"^on:\s*$", text, ML):
        errors.append("no 'on:' block")
    tags = re.findall(r"^    tags:\s*\[(.*)\]\s*$", text, ML)
    if len(tags) != 1:
        errors.append("on.push needs exactly one 'tags: [...]' line")
    else:
        values = [v.strip().strip("\"'") for v in tags[0].split(",") if v.strip()]
        if values != ["py-v*"]:
            errors.append(f"on.push.tags must be exactly py-v*, found {values}")
    if not re.search(r"^  workflow_dispatch:\s*$", text, ML):
        errors.append("workflow_dispatch trigger missing")
    if "id-token" in text:
        errors.append("id-token permission must not be set at workflow level")


def check_jobs(jobs: Jobs, errors: list[str]) -> None:
    """Check the job order and the settings of the publish job."""
    names = [name for name, _ in jobs]
    if names != ["wheels", "sdist", "freethreaded", "publish"]:
        errors.append(f"jobs must be wheels, sdist, freethreaded, then publish, found {names}")
        return
    if "id-token" in "\n".join("\n".join(lines) for _, lines in jobs[:3]):
        errors.append("id-token permission must be only on publish")
    check_extra_jobs(jobs[1:3], errors)
    publish_lines = jobs[3][1]
    publish = "\n".join(publish_lines) + "\n"
    errors.extend(message for rule, message in PUBLISH_RULES if not re.search(rule, publish, ML))
    if re.search(r"secrets\.|password:|api-token", publish):
        errors.append("publish must not use a token or a secret")
    check_publish_steps(publish_lines, errors)


def check_extra_jobs(jobs: Jobs, errors: list[str]) -> None:
    """Check that the artifacts of sdist and freethreaded start with extra-."""
    for name, lines in jobs:
        text = "\n".join(lines)
        uploads = text.count("actions/upload-artifact@")
        named = len(re.findall(r"^\s+name: extra-.+$", text, ML))
        if not uploads or uploads != named or "name: wheels-" in text:
            errors.append(f"the artifacts of {name} must have names that start with extra-")
    free = "\n".join(jobs[1][1])
    needles = ("fail-fast: false", '["3.14t"]', "--features free-threaded")
    errors.extend(f"freethreaded must have {n}" for n in needles if n not in free)
    if "_lib" in "\n".join(jobs[0][1]) or "capi" in "\n".join(jobs[0][1]).lower():
        errors.append("no step of sdist may build or copy the C library")


def step_lines(lines: list[str], number: int) -> list[str]:
    """Return the lines from `number` to the start of the next step."""
    end = number + 1
    while end < len(lines) and not lines[end].startswith("      - "):
        end += 1
    return lines[number:end]


def find_steps(lines: list[str]) -> tuple[int | None, int | None, int | None]:
    """Return the line numbers of the download, version check and upload steps."""
    download = version = upload = None
    for number, line in enumerate(lines):
        if "actions/download-artifact@" in line and download is None:
            download = number
        if "python/pyproject.toml" in line and version is None:
            rest = "\n".join(step_lines(lines, number))
            if "${TAG#py-v}" in rest and "exit 1" in rest:
                version = number
        if PUBLISH_ACTION in line:
            upload = number
    return download, version, upload


def check_publish_steps(lines: list[str], errors: list[str]) -> None:
    """Check the steps of publish: download, version check, then upload."""
    download, version, upload = find_steps(lines)
    text = "\n".join(lines)
    if download is None:
        errors.append("publish must download the wheels with actions/download-artifact")
    settings = ("pattern: wheels-*", "merge-multiple: true", "path: dist")
    errors.extend(f"download-artifact needs '{s}'" for s in settings if s not in text)
    if version is None:
        errors.append("publish needs the version check of python/pyproject.toml against the tag")
    if "pyrmathqinfo-*) ;;" not in text:
        errors.append("publish must check that every file in dist starts with pyrmathqinfo-")
    if upload is None:
        errors.append("publish must run pypa/gh-action-pypi-publish")
    elif "packages-dir: dist" not in "\n".join(lines[upload:]):
        errors.append("pypa/gh-action-pypi-publish needs packages-dir: dist")
    if download is None or version is None or upload is None:
        return
    if not download < version < upload:
        errors.append("publish step order must be download, version check, upload")


def check_pins(lines: list[str], errors: list[str]) -> None:
    """Check that every uses: line pins a 40-hex commit with a version comment."""
    for number, line in enumerate(lines, 1):
        if re.match(r"^\s*#", line):
            continue
        if USES.match(line) and not PIN.match(line):
            errors.append(f"line {number}: uses: must pin a 40-hex commit with a version comment")
    if "owner: confirm the SHA" in "\n".join(lines):
        errors.append("remove the 'owner: confirm the SHA' comment")


def check_workflow_pins(text: str, name: str, errors: list[str]) -> None:
    """Reject the missing publish commit and any uses: sha that is not 40 lowercase hex."""
    for number, line in enumerate(text.splitlines(), 1):
        if re.match(r"^\s*#", line) or not USES.match(line):
            continue
        if BAD_PUBLISH_PIN in line:
            errors.append(
                f"{name}:{number}: publish action pins aef6c9b6, which does not exist; "
                "use 7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3"
            )
        ref = re.search(r"@(\S+)", line)
        if ref and not re.fullmatch(r"[0-9a-f]{40}", ref.group(1).split("#")[0].strip()):
            errors.append(f"{name}:{number}: uses: sha must be 40 lowercase hex characters")


def check_retired(text: str, name: str, errors: list[str]) -> None:
    """Reject the macOS runners that GitHub retired (macos-13 and macos-14)."""
    for number, line in enumerate(text.splitlines(), 1):
        if RETIRED.search(line):
            errors.append(
                f"{name}:{number}: retired runner macos-13 or macos-14; "
                "use macos-15-intel or macos-15"
            )


def check_build_steps(job_name: str, steps: list[list[str]], errors: list[str]) -> None:
    """Require staging before each maturin build step."""
    for block in steps:
        text = "\n".join(block)
        if "maturin build" not in text:
            continue
        build_line = next(i for i, line in enumerate(block) if "maturin build" in line)
        if not any("tools/python/stage_licences.sh" in line for line in block[:build_line]):
            errors.append(f"{job_name}: each maturin build step must stage licence files first")


def check_upload_steps(job_name: str, steps: list[list[str]], errors: list[str]) -> None:
    """Require wheel archive validation before each wheel artifact upload."""
    for index, block in enumerate(steps):
        text = "\n".join(block)
        if "actions/upload-artifact@" not in text:
            continue
        artifact_name = next((line for line in block if "name:" in line), "")
        if (
            "name: wheels-" not in artifact_name
            and "name: extra-freethreaded-" not in artifact_name
        ):
            continue
        preceding = "\n".join("\n".join(part) for part in steps[:index])
        if "tools/python/check_wheel_licences.py" not in preceding:
            errors.append(f"{job_name}: wheel artifact upload must follow licence check")


def check_wheel_licence_steps(lines: list[str], errors: list[str]) -> None:
    """Require staging before wheel builds and checks before wheel uploads."""
    _, jobs = split_jobs(lines)
    for job_name, job_lines in jobs:
        steps: list[list[str]] = []
        number = 0
        while number < len(job_lines):
            if job_lines[number].startswith("      - "):
                block = step_lines(job_lines, number)
                steps.append(block)
                number += len(block)
            else:
                number += 1
        check_build_steps(job_name, steps, errors)
        check_upload_steps(job_name, steps, errors)


def check(text: str) -> list[str]:
    """Return the errors of the workflow text (empty when it is correct)."""
    lines = text.splitlines()
    errors: list[str] = []
    top, jobs = split_jobs(lines)
    check_trigger(top, errors)
    check_jobs(jobs, errors)
    check_wheel_licence_steps(lines, errors)
    check_pins(lines, errors)
    check_retired(text, str(WORKFLOW), errors)
    return errors


def check_all_workflows() -> list[str]:
    """Return the retired-runner and action-pin errors of every workflow file."""
    errors: list[str] = []
    for path in sorted(WORKFLOW_DIR.glob("*.yml")):
        text = path.read_text(encoding="utf-8")
        check_retired(text, str(path), errors)
        check_workflow_pins(text, str(path), errors)
    return errors


PIN_SELF_TESTS = (
    ("bad publish pin", f"    - uses: {BAD_PUBLISH_PIN} # v1.14.3\n", False),
    ("short sha", "    - uses: actions/checkout@3d3c42e5 # v7.0.1\n", False),
    (
        "correct file",
        f"    - uses: {GOOD_PUBLISH_PIN} # v1.14.3\n",
        True,
    ),
)


def pin_self_test() -> list[str]:
    """Return the failures of the action-pin rule on the three built-in samples."""
    failures = []
    for label, sample, should_pass in PIN_SELF_TESTS:
        errors: list[str] = []
        check_workflow_pins(sample, label, errors)
        if should_pass and errors:
            failures.append(f"pin rule rejected {label}: {errors}")
        if not should_pass and not errors:
            failures.append(f"pin rule did not reject {label}")
    return failures


MUTATIONS = (
    ("tags: ['py-v*']", "tags: ['v*']"),
    ("tags: ['py-v*']", "tags: ['py-v*', 'v*']"),
    ("  workflow_dispatch:\n", ""),
    ("    needs: wheels\n", ""),
    ("      id-token: write\n", "      id-token: none\n"),
    ("permissions:\n  contents: read\n", "permissions:\n  contents: read\n  id-token: write\n"),
    ("    if: startsWith(github.ref, 'refs/tags/py-v')\n", ""),
    ("${TAG#py-v}", "${TAG}"),
    ("            exit 1\n", ""),
    ("pyrmathqinfo-*) ;;", "*) ;;"),
    ("pattern: wheels-*", "pattern: wheel"),
    ("packages-dir: dist", "packages-dir: wheelhouse"),
    ("      name: pypi\n", "      name: release\n"),
    ("9000827ccba6bdab643e8b6fd33ac0654aef8333", "v8"),
    (" # v7.0.2", ""),
    ("  publish:\n", "  upload:\n"),
    ("name: extra-sdist", "name: wheels-sdist"),
    ("name: extra-freethreaded-", "name: wheels-freethreaded-"),
    ('python: ["3.14t"]', 'python: ["3.13t"]'),
    ("bash tools/python/stage_licences.sh\n", "# licence staging removed\n"),
    ("run: python3 -I tools/python/check_wheel_licences.py wheelhouse\n", "run: echo skipped\n"),
    ("          - os: macos-15-intel", "          - os: macos-13"),
)


def self_test(text: str) -> list[str]:
    """Return the failures: the real file must pass and each mutation must fail."""
    failures = []
    if check(text):
        failures.append("the real workflow does not pass")
    for old, new in MUTATIONS:
        if old not in text:
            failures.append(f"mutation source not found: {old!r}")
        elif not check(text.replace(old, new, 1)):
            failures.append(f"mutation not rejected: {old!r} -> {new!r}")
    return failures


def main() -> int:
    """Check the workflow, or run the self-test with --self-test."""
    text = WORKFLOW.read_text(encoding="utf-8")
    if "--self-test" in sys.argv[1:]:
        failures = self_test(text) + pin_self_test()
        for failure in failures:
            print(f"check_wheels_workflow self-test: {failure}", file=sys.stderr)
        if failures:
            return 1
        print(f"check_wheels_workflow self-test: {len(MUTATIONS)} mutations rejected")
        return 0
    errors = check(text) + check_all_workflows()
    for error in errors:
        print(f"gate: ERROR: {WORKFLOW}: {error}", file=sys.stderr)
    if errors:
        return 1
    print(f"{WORKFLOW}: trigger, jobs, permissions, version check and pins are correct")
    return 0


if __name__ == "__main__":
    sys.exit(main())
