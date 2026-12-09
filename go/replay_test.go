package qinfo

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"

	"github.com/ricemath/ricemath-qinfo-rust/go/internal/fixture"
)

// Parsing and rounding follow tests/common: '-' is an absent list; args round to T.
func num(s string) float64 {
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		panic(err)
	}
	return v
}

func nums(s string) []float64 {
	if s == "-" {
		return nil
	}
	parts := strings.Split(s, ";")
	a := make([]float64, len(parts))
	for i, p := range parts {
		a[i] = num(p)
	}
	return a
}

func ints(s string) []int {
	if s == "-" {
		return nil
	}
	parts := strings.Split(s, ";")
	a := make([]int, len(parts))
	for i, p := range parts {
		v, err := strconv.Atoi(p)
		if err != nil || v < 0 {
			panic("bad integer: " + p)
		}
		a[i] = v
	}
	return a
}

func args[T Float](s string) []T {
	n := nums(s)
	a := make([]T, len(n))
	for i, v := range n {
		a[i] = T(v)
	}
	return a
}

// within rejects NaN; eps is the machine epsilon, without rounding the oracle.
func within(err, bound float64) bool { return err <= bound }
func eps[T Float]() float64          { return float64(epsilon[T]()) }

// cm drops an odd last value; flat emits re,im pairs; split clamps to length.
func cm[T Float](a []T) []Complex[T] {
	z := make([]Complex[T], len(a)/2)
	for i := range z {
		z[i] = NewComplex(a[2*i], a[2*i+1])
	}
	return z
}

func flat[T Float](a []Complex[T]) []T {
	r := make([]T, 2*len(a))
	for i, z := range a {
		r[2*i] = z.Re
		r[2*i+1] = z.Im
	}
	return r
}
func split[X any](a []X, n int) (head, tail []X) { n = min(n, len(a)); return a[:n], a[n:] }
func zeros[T Float](n int) []Complex[T]          { return make([]Complex[T], n) }
func subsystem(s string) Subsystem {
	switch s {
	case "A":
		return SubsystemA
	case "B":
		return SubsystemB
	default:
		panic("not a subsystem: " + s)
	}
}

func qubitChannel(s string) QubitChannel {
	for _, v := range []QubitChannel{QubitChannelBitFlip, QubitChannelPhaseFlip, QubitChannelBitPhaseFlip, QubitChannelDepolarizing, QubitChannelAmplitudeDamping, QubitChannelPhaseDamping} {
		if v.String() == s {
			return v
		}
	}
	panic("not a qubit channel: " + s)
}

func paulis(s string) []Pauli {
	if s == "-" {
		return nil
	}
	a := make([]Pauli, len(s))
	for i, c := range s {
		switch c {
		case 'I':
			a[i] = PauliI
		case 'X':
			a[i] = PauliX
		case 'Y':
			a[i] = PauliY
		case 'Z':
			a[i] = PauliZ
		default:
			panic("not a Pauli letter")
		}
	}
	return a
}

// choiOf returns count then rebuilt J[(i*d+k)*d*d+j*d+l] as re,im pairs.
func choiOf[T Float](d int, kraus []Complex[T], count int) []T {
	dd := d * d
	j := zeros[T](dd * dd)
	for m := range count {
		k := kraus[m*dd : (m+1)*dd]
		for i := range d {
			for kk := range d {
				for jj := range d {
					for l := range d {
						at := (i*d+kk)*dd + jj*d + l
						j[at] = j[at].Add(k[kk*d+i].Mul(k[l*d+jj].Conj()))
					}
				}
			}
		}
	}
	return append([]T{T(count)}, flat(j)...)
}

func closeTo[T Float](a, b T, k float64) bool {
	return within(math.Abs(float64(a)-float64(b)), k*eps[T]()*math.Max(1, math.Abs(float64(b))))
}

// maxDiff is infinite for unequal lengths or nonfinite differences, so NaN cannot pass.
func maxDiff(a, b []float64) float64 {
	if len(a) != len(b) {
		return math.Inf(1)
	}
	m := 0.0
	for i, x := range a {
		diff := math.Abs(x - b[i])
		if math.IsNaN(diff) {
			return math.Inf(1)
		}
		m = math.Max(m, diff)
	}
	return m
}

type report struct {
	rows, errorRows, xRows int
	worst                  float64
}
type replayLogger interface {
	Errorf(string, ...any)
	Logf(string, ...any)
}
type replayCapture struct{ messages []string }

func (s *replayCapture) Errorf(f string, a ...any) {
	s.messages = append(s.messages, fmt.Sprintf(f, a...))
}
func (*replayCapture) Logf(string, ...any) {}
func finish(t replayLogger, failures []string) {
	if len(failures) > 0 {
		t.Errorf("failed rows (%d):\n%s", len(failures), strings.Join(failures, "\n"))
	}
}

// replay accepts any argument shape through the same variant/ints/args adapter as Rust.
// O: max|y-o| <= k*eps*scale. X: max|y-x| <= k*eps*scale+max|x-o|.
// Expected errors match kind and input name. All failures are reported together.
func replay[T Float](t replayLogger, path, function string, f func(string, []int, []T) ([]T, error)) report {
	table, err := fixture.Read(path)
	if err != nil {
		finish(t, []string{err.Error()})
		return report{}
	}
	col := table.Col
	r := report{}
	failures := make([]string, 0)
	for _, row := range table.Rows {
		if row[col("function")] != function {
			continue
		}
		r.rows++
		at := fmt.Sprintf("%s %s variant=%s case=%s ints=%s", path, function, row[col("variant")], row[col("case")], row[col("ints")])
		y, err := f(row[col("variant")], ints(row[col("ints")]), args[T](row[col("args")]))
		want := row[col("error")]
		if want != "-" {
			r.errorRows++
			if !matchesError(want, err) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v", at, want, err))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: expected value, got %v", at, err))
			continue
		}
		values := widen(y)
		o := nums(row[col("o")])
		unit := eps[T]() * num(row[col("scale")])
		bound := num(row[col("k")]) * unit
		diff := maxDiff(values, o)
		r.worst = math.Max(r.worst, diff/unit)
		if !within(diff, bound) {
			failures = append(failures, fmt.Sprintf("%s: route O: error %e, bound %e", at, diff, bound))
		}
		if row[col("x")] != "-" {
			r.xRows++
			x := nums(row[col("x")])
			if !routeXWithin(values, x, o, bound, strings.Contains(path, "/data/")) {
				failures = append(failures, at+": route X failed")
			}
		}
	}
	if r.rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	finish(t, failures)
	t.Logf("%s %s: %+v", path, function, r)
	return r
}

func matchesError(want string, err error) bool {
	if strings.HasPrefix(want, "InvalidInput:") {
		var bad *InvalidInputError
		return errors.As(err, &bad) && bad.Name == strings.TrimPrefix(want, "InvalidInput:")
	}
	return want == "NoValue" && errors.Is(err, ErrNoValue)
}

func replayPath[T Float]() string {
	if is32[T]() {
		return "../tests/fixtures/values_f32.tsv"
	}
	return "../tests/fixtures/values.tsv"
}

func replayMatrixVector[T Float](t replayLogger, name string, f func([]Complex[T]) ([3]T, error)) report {
	return replay(t, replayPath[T](), name, func(_ string, _ []int, a []T) ([]T, error) { r, err := f(cm(a)); return r[:], err })
}

func replayVectorMatrix[T Float](t replayLogger, name string, f func([3]T, []Complex[T]) error) report {
	return replay(t, replayPath[T](), name, func(_ string, _ []int, a []T) ([]T, error) {
		out := zeros[T](4)
		err := f([3]T{a[0], a[1], a[2]}, out)
		return flat(out), err
	})
}

func replayPauli[T Float](t replayLogger, f func([]Pauli, []Complex[T]) (T, error)) report {
	return replay(t, replayPath[T](), "pauli_expectation", func(v string, _ []int, a []T) ([]T, error) { r, err := f(paulis(v), cm(a)); return []T{r}, err })
}

func replayDimension[T Float](t replayLogger, path, name string, f func(int, int, []T) ([]T, error)) report {
	return replay(t, path, name, func(_ string, i []int, a []T) ([]T, error) { return f(i[0], i[1], a) })
}

func widen[T Float](a []T) []float64 {
	r := make([]float64, len(a))
	for i, v := range a {
		r[i] = float64(v)
	}
	return r
}

// Gell-Mann's separate table checks each X component; the main table uses maxima.
func routeXWithin(y, x, o []float64, bound float64, components bool) bool {
	if !components {
		return within(maxDiff(y, x), bound+maxDiff(x, o))
	}
	if len(y) != len(o) || len(x) != len(o) {
		return false
	}
	for i, v := range y {
		if !within(math.Abs(v-x[i]), bound+math.Abs(x[i]-o[i])) {
			return false
		}
	}
	return true
}
