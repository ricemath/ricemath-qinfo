package qinfo

import (
	"math"
	"testing"
)

// Given generated samples, when Haar APIs run, then both precisions match O/X and error kinds.
func TestHaarStateHaarUnitaryReplay(t *testing.T) { haarReplay[float64](t); haarReplay[float32](t) }

func haarReplay[T Float](t *testing.T) {
	for _, unitary := range []bool{false, true} {
		name, want := "haar_state", 7
		if unitary {
			name, want = "haar_unitary", 8
		}
		r := replay(t, replayPath[T](), name, func(_ string, i []int, a []T) ([]T, error) {
			n := i[0]
			if unitary {
				n *= n
			}
			out := zeros[T](n)
			f := HaarState[T]
			if unitary {
				f = HaarUnitary[T]
			}
			e := f(i[0], a, out)
			return flat(out), e
		})
		requireProperty(t, r.rows == want && r.errorRows == 3, r)
	}
}

// Given full-rank samples, when Haar runs, then norm, orthonormal columns, first column and phase conventions hold.
func TestHaarStateHaarUnitaryProperties(t *testing.T) {
	haarProperties[float64](t)
	haarProperties[float32](t)
}

func haarGrid[T Float](d int) []T {
	a := make([]T, 2*d*d)
	for k := range a {
		a[k] = T(k%7 + 1)
		if k%2 == 1 {
			a[k] *= -.5
		}
	}
	for i := range d {
		a[2*(i*d+i)] += T(16 * d)
	}
	return a
}

func haarProperties[T Float](t *testing.T) {
	for _, d := range []int{1, 2, 3, 8} {
		a, u, psi, first := haarGrid[T](d), zeros[T](d*d+1), zeros[T](d+1), make([]T, 2*d)
		u[d*d], psi[d] = NewComplex(T(17), T(-19)), NewComplex(T(17), T(-19))
		mustOK(t, HaarUnitary(d, a, u))
		for i := range d {
			first[2*i], first[2*i+1] = a[2*i*d], a[2*i*d+1]
		}
		mustOK(t, HaarState(d, first, psi))
		norm := T(0)
		for i := range d {
			requireProperty(t, closeTo(u[i*d].Re, psi[i].Re, 0) && closeTo(u[i*d].Im, psi[i].Im, 0), "first column")
			norm += psi[i].NormSqr()
		}
		requireProperty(t, closeTo(norm, T(1), 16) && closeTo(u[d*d].Re, T(17), 0) && closeTo(psi[d].Im, T(-19), 0), "norm/tail")
		for j := range d {
			for k := range d {
				ip := ComplexZero[T]()
				for i := range d {
					ip = ip.Add(u[i*d+j].Conj().Mul(u[i*d+k]))
				}
				want := T(0)
				if j == k {
					want = 1
				}
				requireProperty(t, closeTo(ip.Re, want, float64(64*d)) && closeTo(ip.Im, T(0), float64(64*d)), "orthonormal", d, j, k)
			}
		}
		for j := range d {
			r := ComplexZero[T]()
			for i := range d {
				r = r.Add(u[i*d+j].Conj().Mul(normalSample(a, i*d+j)))
			}
			requireProperty(t, r.Re > 0 && abs(r.Im) <= T(64*d)*epsilon[T]()*fmax(r.Re, 1), "phase")
		}
	}
	requireProperty(t, matchesError("NoValue", HaarState(2, make([]T, 4), zeros[T](2))), "zero state")
	for _, a := range [][]T{make([]T, 8), {1, 0, 2, 0, 0, 0, 0, 0}} {
		requireProperty(t, matchesError("NoValue", HaarUnitary(2, a, zeros[T](4))), "dependent unitary")
	}
	for _, f := range []func(int, []T, []Complex[T]) error{HaarState[T], HaarUnitary[T]} {
		expectInput(t, f(0, nil, nil), "d")
		expectInput(t, f(1, []T{T(math.NaN()), 0}, nil), "normals")
		expectInput(t, f(MaxDim+1, nil, nil), "d")
		expectInput(t, f(1, nil, nil), "normals")
		expectInput(t, f(1, []T{1, 0}, nil), "out")
	}
	a, u := []T{-2, 0, 0, 0, 0, 0, -3, 0}, zeros[T](4)
	mustOK(t, HaarUnitary(2, a, u))
	requireProperty(t, closeTo(u[0].Re, T(-1), 0) && closeTo(u[3].Re, T(-1), 0), "negative diagonal phase")
}

// Given the maximum dimension, when a Haar state is normalized, then its norm is one.
func TestHaarStateMaxDim(t *testing.T) {
	a, out := haarGrid[float32](MaxDim)[:2*MaxDim], zeros[float32](MaxDim)
	mustOK(t, HaarState(MaxDim, a, out))
	norm := float32(0)
	for _, z := range out {
		norm += z.NormSqr()
	}
	requireProperty(t, closeTo(norm, float32(1), 64), norm)
}
