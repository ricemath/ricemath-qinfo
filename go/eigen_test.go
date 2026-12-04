package qinfo

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-qinfo-rust/go/internal/fixture"
)

// Given generated spectra, when both solvers run, then O/X bounds and eigenvector identities hold.
func TestHermitianEigenReplay(t *testing.T) { eigenReplay[float64](t); eigenReplay[float32](t) }

func eigenReplay[T Float](t *testing.T) {
	for name, want := range map[string]int{"hermitian_eigenvalues": 24, "hermitian_eigen": 24, "psd_sqrt": 16} {
		r := replay(t, replayPath[T](), name, func(_ string, i []int, a []T) ([]T, error) {
			d := i[0]
			vals := make([]T, d)
			v := zeros[T](d * d)
			w := zeros[T](2 * d * d)
			if name == "psd_sqrt" {
				e := PsdSqrt(d, cm(a), v, w)
				return flat(v), e
			}
			if name == "hermitian_eigen" {
				e := HermitianEigen(d, cm(a), vals, v, w)
				return vals, e
			}
			e := HermitianEigenvalues(d, cm(a), vals, w)
			return vals, e
		})
		requireProperty(t, r.rows == want, r)
	}
	table, e := fixture.Read(replayPath[T]())
	mustOK(t, e)
	for _, r := range table.Rows {
		if r[table.Col("function")] != "hermitian_eigen" || r[table.Col("error")] != "-" {
			continue
		}
		d := ints(r[table.Col("ints")])[0]
		a := cm(args[T](r[table.Col("args")]))
		checkEigen(t, d, a)
	}
}

func checkEigen[T Float](t *testing.T, d int, a []Complex[T]) {
	vals := make([]T, d)
	v, w := zeros[T](d*d), zeros[T](d*d)
	mustOK(t, HermitianEigen(d, a, vals, v, w))
	norm := 0.0
	for _, z := range a {
		norm += math.Pow(float64(z.Abs()), 2)
	}
	norm = math.Sqrt(norm)
	tol := 64 * float64(d) * eps[T]()
	floor := math.Ldexp(1, -1022)
	if is32[T]() {
		floor = math.Ldexp(1, -126)
	}
	trace := 0.0
	for k := range d {
		trace += float64(vals[k]) - float64(a[k*d+k].Re)
		for i := range d {
			av, ip := ComplexZero[T](), ComplexZero[T]()
			for j := range d {
				av = av.Add(a[i*d+j].Mul(v[j*d+k]))
				ip = ip.Add(v[j*d+i].Conj().Mul(v[j*d+k]))
			}
			requireProperty(t, !(float64(av.Sub(v[i*d+k].Scale(vals[k])).Abs()) > tol*norm+tol*floor), "eigen residual")
			want := T(0)
			if i == k {
				want = 1
			}
			requireProperty(t, !(float64(ip.Sub(ComplexReal(want)).Abs()) > tol), "orthogonality")
		}
	}
	requireProperty(t, !(math.Abs(trace) > 4*tol*math.Max(norm, 1e-300)), "trace")
}

func expectInput(t *testing.T, e error, name string) {
	t.Helper()
	var v *InvalidInputError
	if !errors.As(e, &v) || v.Name != name {
		t.Fatalf("want %s, got %v", name, e)
	}
}

// Given invalid arguments, when checked, then the first input name wins; largest dimension converges.
func TestHermitianEigenChecksAndLargestDimension(t *testing.T) {
	a := []Complex[float64]{{2, 0}, {0, -1}, {0, 1}, {2, 0}}
	v := make([]float64, 2)
	w := zeros[float64](8)
	out := zeros[float64](4)
	for _, c := range []struct {
		d, n, m int
		name    string
	}{{0, 0, 0, "d"}, {65, 0, 0, "d"}, {2, 1, 0, "values"}, {2, 2, 3, "work"}} {
		expectInput(t, HermitianEigenvalues(c.d, a, v[:c.n], w[:c.m]), c.name)
	}
	expectInput(t, HermitianEigen(2, a, v, out[:3], w), "vectors")
	expectInput(t, PsdSqrt(2, a, out[:3], w), "out")
	expectInput(t, PsdSqrt(2, a, out, w[:7]), "work")
	large := 1
	for large <= MaxDim || large*large != 0 {
		large *= 2
	}
	expectInput(t, HermitianEigenvalues[float64](large, nil, nil, nil), "d")
	lower := []Complex[float64]{{1, 0}, {7, 7}, {0, 0}, {2, 0}}
	mustOK(t, eigenLower(2, lower, v, nil, w[:4]))
	requireProperty(t, closeTo(v[0], 1, 0) && closeTo(v[1], 2, 0), "lower triangle")
	bad := append([]Complex[float64](nil), a...)
	bad[0].Re = math.NaN()
	expectInput(t, HermitianEigenvalues(2, bad, nil, nil), "a")
	a[1].Im = 1
	expectInput(t, HermitianEigenvalues(2, a, nil, nil), "a")
	a = zeros[float64](MaxDim * MaxDim)
	for i := range MaxDim {
		a[i*MaxDim+i] = ComplexReal(float64(i))
		if i > 0 {
			a[i*MaxDim+i-1] = NewComplex(.5, .25)
			a[(i-1)*MaxDim+i] = NewComplex(.5, -.25)
		}
	}
	checkEigen(t, MaxDim, a)
}

// Given positive, zero and indefinite matrices, when the square root runs, then it squares back or reports a.
func TestHermitianEigenPsdSqrtIdentities(t *testing.T) {
	sqrtIdentities[float64](t)
	sqrtIdentities[float32](t)
}

func sqrtIdentities[T Float](t *testing.T) {
	for _, a := range [][]Complex[T]{{{.5, 0}, {.125, -.25}, {.125, .25}, {.5, 0}}, {{.5, 0}, {.5, 0}, {.5, 0}, {.5, 0}}, zeros[T](4)} {
		out, w := zeros[T](5), zeros[T](8)
		out[4] = ComplexOne[T]()
		mustOK(t, PsdSqrt(2, a, out, w))
		for i := range 2 {
			for j := range 2 {
				s := out[i*2].Mul(out[j]).Add(out[i*2+1].Mul(out[2+j]))
				requireProperty(t, !(float64(s.Sub(a[i*2+j]).Abs()) > 64*eps[T]()), "square root")
			}
		}
		requireProperty(t, closeTo(out[4].Re, T(1), 0), "tail")
	}
	values := make([]T, 2)
	mustOK(t, HermitianEigenvalues(1, []Complex[T]{{-2.5, 0}}, values, zeros[T](1)))
	requireProperty(t, closeTo(values[0], T(-2.5), 0), values)
	a := []Complex[T]{{1, 0}, {0, 0}, {0, 0}, {-epsilon[T](), 0}}
	mustOK(t, PsdSqrt(2, a, zeros[T](4), zeros[T](8)))
	a[3].Re = -.0625
	expectInput(t, PsdSqrt(2, a, zeros[T](4), zeros[T](8)), "a")
}

func requireProperty(t *testing.T, condition bool, message ...any) {
	t.Helper()
	if !condition {
		t.Fatal(message...)
	}
}

// Given excess scratch capacity, when solving, then its unused tail cannot affect convergence.
func TestHermitianEigenWorkTail(t *testing.T) {
	a := []Complex[float64]{{2, 0}, {0, -1}, {0, 1}, {2, 0}}
	w := zeros[float64](5)
	w[4] = ComplexReal(math.Inf(1))
	values := make([]float64, 2)
	mustOK(t, HermitianEigenvalues(2, a, values, w))
	requireProperty(t, closeTo(values[0], 1, 8) && closeTo(values[1], 3, 8), values)
	requireProperty(t, math.IsInf(w[4].Re, 1), "scratch tail changed")
}
