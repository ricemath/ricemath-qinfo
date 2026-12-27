"""Check each wheel carries the three root licence files, with normalized line endings."""

from __future__ import annotations

import sys
import zipfile
from pathlib import Path

FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normalized(data: bytes) -> bytes:
    """Treat CRLF and CR as LF when comparing text files."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def check(folder: Path, root: Path | None = None) -> list[str]:
    """Return errors for wheels missing or differing from root licence files."""
    errors: list[str] = []
    root = root or Path.cwd()
    expected = {name: normalized((root / name).read_bytes()) for name in FILES}
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        return [f"no .whl files found in {folder}"]
    for wheel in wheels:
        with zipfile.ZipFile(wheel) as archive:
            names = archive.namelist()
            for filename, data in expected.items():
                suffix = f".dist-info/licenses/{filename}"
                matches = [name for name in names if name.endswith(suffix)]
                if not matches:
                    errors.append(f"{wheel}: missing {suffix}")
                elif not any(normalized(archive.read(name)) == data for name in matches):
                    errors.append(f"{wheel}: {suffix} differs from root {filename}")
    return errors


def main() -> int:
    """Check wheel files from the command line."""
    if len(sys.argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    errors = check(Path(sys.argv[1]))
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print(f"wheel licences verified in {sys.argv[1]}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
