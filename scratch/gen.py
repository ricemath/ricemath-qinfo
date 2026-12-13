import re, subprocess, sys, glob, os
sys.path.insert(0, "scratch"); sys.path.insert(0, "tools")
import check_pages as cp
from ex import EX

ft = open("docs/pages/functions.md").read()
# library description
desc = re.search(r"## In plain words\n\n(.*?)\n\n", ft, re.S).group(1)
words = re.search(r"## Words to know\n\n(.*?)\n\n## ", ft, re.S).group(1)

# function sections
secs = {}
for part in re.split(r"^### ", ft, flags=re.M)[1:]:
    head, _, body = part.partition("\n")
    body = re.split(r"^## ", body, flags=re.M)[0]
    f = {}
    for key in ["In plain words", "Inputs", "Result", "It fails when", "Method"]:
        m = re.search(r"\*\*" + key + r":\*\* (.*?)(?:\n\n|\Z)", body, re.S)
        f[key] = m.group(1).strip() if m else ""
    secs[head.strip()] = f

# Go signatures
sigs = {}
for fn in sorted(glob.glob("go/*.go")):
    if fn.endswith("_test.go"):
        continue
    for m in re.finditer(r"^func ([A-Z]\w+)\[T Float\]\((.*?)\)\s*(\([^)]*\)|\w+)? \{", open(fn).read(), re.M):
        sigs[cp.norm(m.group(1))] = (m.group(1), m.group(2), (m.group(3) or "").strip())


def params(s):
    items = [x.strip() for x in s.split(",")]
    out, pending = [], []
    for it in items:
        parts = it.split(None, 1)
        if len(parts) == 1:
            pending.append(parts[0])
        else:
            out += [(n, parts[1]) for n in pending] + [(parts[0], parts[1])]
            pending = []
    return out


def gotype(t):
    return t.replace("[T]", "[T]").replace("T", "float32 or float64") if t == "T" else t


# run examples
progs = []
order = [k for k in secs]
names = [k for k in order if cp.norm(k) in sigs]
body = ""
for i, k in enumerate(names):
    code = EX[cp.norm(k)]
    body += f"func ex{i}() {{\n" + "\n".join("\t" + l for l in code.split("\n")) + "\n}\n\n"
main = "package main\n\nimport (\n\t\"fmt\"\n\n\tqinfo \"ricemath.com/qinfo\"\n)\n\n" + body + "func main() {\n"
for i in range(len(names)):
    main += f'\tfmt.Println("=== {i}")\n\tex{i}()\n'
main += "}\n"
os.makedirs("scratch/run", exist_ok=True)
open("scratch/run/main.go", "w").write(main)
open("scratch/run/go.mod", "w").write("module run\n\ngo 1.24\n\nrequire ricemath.com/qinfo v0.0.0\n\nreplace ricemath.com/qinfo => ../../go\n")
r = subprocess.run(["go", "run", "."], cwd="scratch/run", capture_output=True, text=True)
if r.returncode:
    print(r.stderr); sys.exit(1)
outs = {}
cur = None
for line in r.stdout.split("\n"):
    m = re.match(r"=== (\d+)$", line)
    if m:
        cur = int(m.group(1)); outs[cur] = []
    elif cur is not None:
        outs[cur].append(line)
outs = {k: "\n".join(v).strip("\n") for k, v in outs.items()}

IDX = [
    ("Qubit pictures and Pauli values", "Bloch vector and Pauli expectation of a qubit, and the Gell-Mann vector for any dimension"),
]

out = []
w = out.append
w("# qinfo, for Go\n")
w("[![Go Reference](https://pkg.go.dev/badge/ricemath.com/qinfo.svg)](https://pkg.go.dev/ricemath.com/qinfo)\n")
w(cp.LANGUAGES + "\n")
w(desc + "\n")
w("This page is for the Go package `qinfo`. It has 54 functions. All of them work with `float32` and `float64`. The package uses only the Go standard library. It needs no cgo and no other module.\n")
w("## Install\n")
w("The Go package is not released yet. `go get` does not work for it today. Build it from a checkout of the repository.\n")
w("- You need Go 1.24 or later.\n- The package works on every platform that Go supports. It needs no C compiler.\n")
w("Get the code and run its tests:\n")
w("```sh\ngit clone https://github.com/ricemath/ricemath-qinfo\ncd ricemath-qinfo/go\ngo test ./...\n```\n")
w("To use the package in your own module, point your module at the checkout. Run this in the folder of your own module:\n")
w("```sh\ngo mod edit -require ricemath.com/qinfo@v0.0.0 -replace ricemath.com/qinfo=/path/to/ricemath-qinfo/go\n```\n")
w("Import the package in your code:\n")
w("```go\nimport qinfo \"ricemath.com/qinfo\"\n```\n")
w("## Quick start\n")
w("This program gets a result. It calculates the Bloch vector of a qubit. The Bloch vector is three real numbers that show the state of one qubit as a point in a ball.\n")
w("""```go
package main

import (
	"fmt"

	qinfo "ricemath.com/qinfo"
)

func main() {
	rho := []qinfo.Complex[float64]{{Re: 1.0, Im: 0.0}, {Re: 0.0, Im: 0.0}, {Re: 0.0, Im: 0.0}, {Re: 0.0, Im: 0.0}}
	r, err := qinfo.BlochVector(rho)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Bloch: %.10g %.10g %.10g\\n", r[0], r[1], r[2])
}
```
""")
w("```text\nBloch: 0 0 1\n```\n")
w("This program shows an error. The dimension 0 is not valid, so the function gives an error value. The program tests it with `errors.Is` and `errors.As`.\n")
w("""```go
package main

import (
	"errors"
	"fmt"

	qinfo "ricemath.com/qinfo"
)

func main() {
	err := qinfo.HermitianEigenvalues[float64](0, nil, nil, nil)
	fmt.Printf("Invalid input: %t\\n", errors.Is(err, qinfo.ErrInvalidInput))
	var detail *qinfo.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("Argument: %s; reason: %s\\n", detail.Name, detail.Reason)
	}
	fmt.Printf("Error: %v\\n", err)
}
```
""")
w("```text\nInvalid input: true\nArgument: d; reason: must be in 1 ..= MAX_DIM\nError: invalid input d: must be in 1 ..= MAX_DIM\n```\n")
w("## Words to know\n")
w(words + "\n")
w("## Functions\n")
w("Each function has its own section below. The first column of this table links to it.\n")
w("| Function | Use |\n| --- | --- |")
for k in names:
    g = sigs[cp.norm(k)][0]
    first = secs[k]["In plain words"].split(". ")[0].rstrip(".")
    first = first.replace("|", "/")
    w(f"| [`{g}`](#{g.lower()}) | {first} |")
w("")
w("All functions are generic over the type parameter `T`. `T` is `float32` or `float64`. A matrix is a slice of `qinfo.Complex[T]` in row-major order. Go does not allocate for you: you give each function the output slices and the work space that it needs.\n")
unit = "none"
for i, k in enumerate(names):
    g, ps, res = sigs[cp.norm(k)]
    s = secs[k]
    w(f"### `{g}`\n")
    w(f"- **In plain words:** {s['In plain words']}\n")
    sig = f"func {g}[T Float]({ps})" + (f" {res}" if res else "")
    w(f"- **Call:** `{sig}`\n")
    # inputs table
    inp = s["Inputs"]
    desc_by = {}
    parts = re.split(r"`(\w+)`: ", inp)
    for j in range(1, len(parts) - 1, 2):
        desc_by[parts[j]] = parts[j + 1].strip()
    w("- **Inputs:**\n")
    w("| Name | Type | Unit | Meaning | Limits |\n| --- | --- | --- | --- | --- |")
    for n, t in params(ps):
        d = None
        for key, val in desc_by.items():
            if cp.norm(key) == cp.norm(n):
                d = val
        if d is None:
            d = inp
        sent = re.split(r"(?<=\.) ", d, maxsplit=1)
        meaning = sent[0].rstrip(".")
        limits = sent[1] if len(sent) > 1 else "See the meaning."
        meaning = meaning.replace("|", "/")
        w(f"| `{n}` | `{t}` | none | {meaning} | {limits.replace('|', '/')} |")
    w("")
    resu = "no value" if not res else res
    w(f"- **Result:** `{res or 'error only'}`. {s['Result']}\n")
    fails = s["It fails when"]
    errs = f"- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: {fails} Correct the argument that `invalid.Name` names."
    if "converge" in fails or "support" in s["Inputs"] + fails:
        errs += " A second error, `qinfo.ErrNoValue`, means that the inputs are valid but the calculation has no value (for example, the eigenvalue steps did not converge). Read `*qinfo.NoValueError` for the reason."
    w(errs + "\n")
    w("- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.\n")
    w("```go\n" + EX[cp.norm(k)] .replace("\n", "\n") + "\n```\n")
    w("```text\n" + outs[i] + "\n```\n")
    w(f"- **Method:** {s['Method']}\n")
w("## Errors\n")
w("A function returns an `error`, or a value and an `error`. It does not panic on bad input.\n")
w("- `errors.Is(err, qinfo.ErrInvalidInput)` is true when an argument is not valid. Use `errors.As` with `*qinfo.InvalidInputError` to read `Name` (the argument) and `Reason`.")
w("- `errors.Is(err, qinfo.ErrNoValue)` is true when the inputs are valid but the value does not exist or a calculation did not converge. Use `errors.As` with `*qinfo.NoValueError` to read `Reason`.")
w("- The error texts are `invalid input {name}: {reason}` and `no value: {reason}`.\n")
w("## Number types\n")
w("- `Float` is a type constraint. It admits `float32` and `float64`. Use `float64` unless you need to save memory. `float32` functions calculate in `float64` and round the result.")
w("- `Complex[T]` is a struct with two fields, `Re` and `Im`. Make one with `qinfo.NewComplex(re, im)`, `qinfo.ComplexReal(re)`, `qinfo.ComplexZero[T]()` or `qinfo.ComplexOne[T]()`.")
w("- `Subsystem` is `SubsystemA` or `SubsystemB`. `Pauli` is `PauliI`, `PauliX`, `PauliY` or `PauliZ`.")
w("- `QubitChannel` is `QubitChannelBitFlip`, `QubitChannelPhaseFlip`, `QubitChannelBitPhaseFlip`, `QubitChannelDepolarizing`, `QubitChannelAmplitudeDamping` or `QubitChannelPhaseDamping`.")
w("- `MaxDim` is the largest dimension, 64. `Version` is the version of the library.\n")
w("## Accuracy\n")
w("Each Go function takes the same steps as the Rust function. The `math` functions of Go differ a little from the maths library of Rust, so a result can differ from the Rust result in the last bits.\n")
w("The tests compared every Go result with a table of reference values. The reference values come from a high-precision calculation of a different kind. Every result is within the error limit of its table row. The tests use both `float64` and `float32`.\n")
w("The error limit is a small multiple of the rounding size of the type. The limits are the same as the limits of the Rust tests.\n")
w("## Release notes\n")
w("The Go package is not released yet. It is in this repository and in no package registry. These notes list what a Go user can see. The newest entry is first.\n")
w("- **Unreleased:** the Go package has the same functions as the Rust crate, and more. It has 54 functions. Each works with `float32` and `float64`. It uses no cgo.")
w("- **Rust 0.1.1 (2026-12-08):** the first release of the Rust crate has 31 functions. The Go package follows the steps of that crate.\n")
w("For the full list, read [CHANGELOG.md](https://github.com/ricemath/ricemath-qinfo/blob/main/CHANGELOG.md).\n")
w("## Help\n")
w("To report a problem or ask a question, open an issue: https://github.com/ricemath/ricemath-qinfo/issues\n")
w("## Technical notes\n")
w("These notes are for people who work on the package.\n")
w("- Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [go/CHANGELOG.md](https://github.com/ricemath/ricemath-qinfo/blob/main/go/CHANGELOG.md).")
w("- The maintainer guide is [docs/go.md](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/go.md). The install guide is [go/INSTALL.md](https://github.com/ricemath/ricemath-qinfo/blob/main/go/INSTALL.md).")
w("- The optional package `ricemath.com/qinfo/cgo` calls the Rust C library through cgo. It needs a C compiler and the Rust static library.")
w("- The package documentation is at https://pkg.go.dev/ricemath.com/qinfo.\n")
w(cp.FOOTER + "\n")
open("go/README.md", "w").write("\n".join(out))
print("ok", len(names))
