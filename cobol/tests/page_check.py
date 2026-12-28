"""Checks the COBOL page: its program block must print its output block.

Usage (standard library only, run with -I):
  page_check.py extract PAGE COB EXPECTED   writes the program and the output block of the page
  page_check.py compare EXPECTED ACTUAL     fails on a difference or a NUL byte

Lines are compared byte by byte, except that trailing spaces and the line end are not compared.
"""
import re
import sys


def extract(page, cob_path, expected_path):
    text = open(page, encoding="utf-8").read()
    prog = re.search(r"^```cobol\n(.*?)^```\n", text, re.S | re.M)
    if prog is None:
        sys.exit("page_check: the page has no cobol program block")
    marker = text.find("The program prints:")
    if marker < 0:
        sys.exit("page_check: the page has no 'The program prints:' line")
    out = re.search(r"^```text\n(.*?)^```\n", text[marker:], re.S | re.M)
    if out is None:
        sys.exit("page_check: the page has no output block after the program")
    open(cob_path, "w", encoding="utf-8").write(prog.group(1))
    open(expected_path, "w", encoding="utf-8").write(out.group(1))


def lines(path):
    data = open(path, "rb").read()
    if b"\0" in data:
        sys.exit("page_check: %s has a NUL byte" % path)
    return [line.rstrip(b" \r\n") for line in data.split(b"\n")]


def compare(expected_path, actual_path):
    exp = lines(expected_path)
    act = lines(actual_path)
    while exp and exp[-1] == b"":
        exp.pop()
    while act and act[-1] == b"":
        act.pop()
    if exp != act:
        sys.exit("page_check: output differs from the page\nexpected: %r\nactual:   %r" % (exp, act))
    if not exp:
        sys.exit("page_check: the page output is empty")
    print("page_check ok: %d lines" % len(exp))


if __name__ == "__main__":
    if sys.argv[1] == "extract":
        extract(*sys.argv[2:5])
    elif sys.argv[1] == "compare":
        compare(*sys.argv[2:4])
    else:
        sys.exit("page_check: unknown command")
