package qinfo

import (
	"errors"
	"github.com/ricemath/ricemath-qinfo-rust/go/internal/fixture"
	"math"
	"testing"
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
		t.Logf("%s %+v", name, r)
		if r.rows != want {
			t.Fatal(r)
		}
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
		norm += float64(z.NormSqr())
	}
	norm = math.Sqrt(norm)
	tol := 64 * float64(d) * eps[T]()
	trace := 0.0
	for k := range d {
		trace += float64(vals[k]) - float64(a[k*d+k].Re)
		for i := range d {
			av, ip := ComplexZero[T](), ComplexZero[T]()
			for j := range d {
				av = av.Add(a[i*d+j].Mul(v[j*d+k]))
				ip = ip.Add(v[j*d+i].Conj().Mul(v[j*d+k]))
			}
			if float64(av.Sub(v[i*d+k].Scale(vals[k])).Abs()) > tol*norm+tol*float64(math.SmallestNonzeroFloat32) {
				t.Fatal("eigen residual")
			}
			want := T(0)
			if i == k {
				want = 1
			}
			if float64(ip.Sub(ComplexReal(want)).Abs()) > tol {
				t.Fatal("orthogonality")
			}
		}
		if k > 0 && vals[k] < vals[k-1] {
			t.Fatal("sort")
		}
	}
	if math.Abs(trace) > 4*tol*math.Max(norm, 1e-300) {
		t.Fatal("trace")
	}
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
