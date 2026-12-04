package qinfo

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func TestReplayBlochVector(t *testing.T) {
	replayBloch[float64](t)
	replayBloch[float32](t)
}

func replayBloch[T Float](t *testing.T) {
	t.Helper()
	a := replayMatrixVector(t, "bloch_vector", BlochVector[T])
	b := replayVectorMatrix(t, "density_from_bloch", DensityFromBloch[T])
	c := replayPauli(t, PauliExpectation[T])
	for i, r := range []report{a, b, c} {
		if r.rows != []int{10, 8, 21}[i] || r.errorRows != []int{2, 1, 3}[i] {
			t.Fatalf("unexpected counts: %+v", r)
		}
	}
}

func TestReplayGellMannVector(t *testing.T) {
	replayGellMann[float64](t)
	replayGellMann[float32](t)
}

func replayGellMann[T Float](t *testing.T) {
	t.Helper()
	path := "../tests/data/gell_mann.tsv"
	if is32[T]() {
		path = "../tests/data/gell_mann_f32.tsv"
	}
	a := replayDimension(t, path, "gell_mann_vector", func(d, n int, a []T) ([]T, error) {
		out := make([]T, n+1)
		for i := range out {
			out[i] = 1
		}
		err := GellMannVector(d, cm(a), out[:n])
		if out[n] != 1 {
			t.Error("output tail changed")
		}
		if err != nil {
			for _, v := range out {
				if v != 1 {
					t.Error("output changed on error")
				}
			}
		}
		return out[:n], err
	})
	b := replayDimension(t, path, "density_from_gell_mann", func(d, n int, a []T) ([]T, error) {
		out := make([]Complex[T], n+1)
		for i := range out {
			out[i] = ComplexOne[T]()
		}
		err := DensityFromGellMann(d, a, out[:n])
		if out[n] != ComplexOne[T]() {
			t.Error("output tail changed")
		}
		if err != nil {
			for _, v := range out {
				if v != ComplexOne[T]() {
					t.Error("output changed on error")
				}
			}
		}
		return flat(out[:n]), err
	})
	if a.rows+b.rows != 44 || a.errorRows+b.errorRows != 15 {
		t.Fatalf("unexpected counts: %+v %+v", a, b)
	}
}

func TestBlochVectorProperties(t *testing.T) {
	blochProperties[float64](t)
	blochProperties[float32](t)
}

func blochProperties[T Float](t *testing.T) {
	t.Helper()
	for _, r := range [][3]T{{0, 0, 1}, {0, 0, -1}, {1, 0, 0}, {0, 1, 0}, {-0.5, 0.5, 0.5}} {
		out := zeros[T](5)
		out[4] = ComplexOne[T]()
		if err := DensityFromBloch(r, out); err != nil {
			t.Fatal(err)
		}
		back, err := BlochVector(out[:4])
		if err != nil {
			t.Fatal(err)
		}
		for i, p := range []Pauli{PauliX, PauliY, PauliZ} {
			got, err := PauliExpectation([]Pauli{p}, out[:4])
			if err != nil {
				t.Fatal(err)
			}
			if math.Float64bits(float64(back[i])) != math.Float64bits(float64(r[i])) || math.Float64bits(float64(got)) != math.Float64bits(float64(r[i])) {
				t.Fatalf("round trip / Pauli letter %v", r)
			}
		}
		if out[4] != ComplexOne[T]() {
			t.Error("tail changed")
		}
	}
	for _, n := range []int{1, 2, 3, 6} {
		d := 1 << n
		rho := zeros[T](d * d)
		rho[0] = ComplexReal(T(0.5))
		rho[d*d-1] = ComplexReal(T(0.5))
		rho[1] = NewComplex(T(0.125), T(-0.125))
		rho[d] = rho[1].Conj()
		got, err := PauliExpectation(make([]Pauli, n), rho)
		if err != nil || math.Float64bits(float64(got)) != math.Float64bits(1) {
			t.Fatalf("identity trace n=%d: %v %v", n, got, err)
		}
	}
	rho := zeros[T](16)
	for _, i := range []int{0, 3, 12, 15} {
		rho[i] = ComplexReal(T(0.5))
	}
	for i, p := range []Pauli{PauliX, PauliY, PauliZ} {
		got, err := PauliExpectation([]Pauli{p, p}, rho)
		want := []T{1, -1, 1}[i]
		if err != nil || math.Float64bits(float64(got)) != math.Float64bits(float64(want)) {
			t.Fatalf("Bell %v: %v %v", p, got, err)
		}
	}
}

func TestBlochVectorChecksNameFirstBadArgument(t *testing.T) {
	out := zeros[float64](4)
	_, a := BlochVector(out[:3])
	b := DensityFromBloch([3]float64{math.NaN(), 0, 0}, out[:1])
	c := DensityFromBloch([3]float64{}, out[:3])
	_, d := PauliExpectation([]Pauli{}, out)
	_, e := PauliExpectation(make([]Pauli, 7), out)
	f := GellMannVector[float64](1, nil, nil)
	g := GellMannVector[float64](2, nil, nil)
	h := DensityFromGellMann[float64](2, nil, nil)
	for i, err := range []error{a, b, c, d, e, f, g, h} {
		var bad *InvalidInputError
		if !errors.As(err, &bad) || bad.Name != []string{"rho", "r", "out", "paulis", "paulis", "d", "rho", "r"}[i] {
			t.Fatalf("check %d: %v", i, err)
		}
	}
}

func TestReplayRejectsBrokenBlochVector(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		sink := &replayCapture{}
		replayMatrixVector(sink, "bloch_vector", func(a []Complex[float64]) ([3]float64, error) {
			r, err := BlochVector(a)
			for i := range r {
				r[i] *= factor
			}
			return r, err
		})
		if len(sink.messages) != 1 || !strings.HasPrefix(sink.messages[0], "failed rows") {
			t.Fatalf("mutation was not rejected: %v", sink.messages)
		}
	}
}

func TestGellMannVectorRoundTripAndQubitConvention(t *testing.T) {
	gellMannProperties[float64](t)
	gellMannProperties[float32](t)
}

func gellMannProperties[T Float](t *testing.T) {
	t.Helper()
	for _, d := range []int{2, 3, 4, 8, 64} {
		r := make([]T, d*d-1)
		for i := range r {
			r[i] = T(i%7) / 32
		}
		rho := zeros[T](d * d)
		if err := DensityFromGellMann(d, r, rho); err != nil {
			t.Fatal(err)
		}
		back := make([]T, len(r))
		if err := GellMannVector(d, rho, back); err != nil {
			t.Fatal(err)
		}
		bound := 256 * eps[T]() * float64(d)
		for i, a := range r {
			if !within(math.Abs(float64(a)-float64(back[i])), bound) {
				t.Fatalf("round trip d=%d i=%d", d, i)
			}
		}
		// Purity is left to the row that ports the state functions.
		again := zeros[T](d * d)
		if err := DensityFromGellMann(d, back, again); err != nil {
			t.Fatal(err)
		}
		for i, a := range again {
			if !within(float64(a.Sub(rho[i]).Abs()), bound) {
				t.Fatalf("matrix round trip d=%d", d)
			}
		}
		if d == 2 {
			old, err := BlochVector(rho)
			if err != nil {
				t.Fatal(err)
			}
			for i, a := range old {
				if !within(math.Abs(float64(a)-float64(r[i])), bound) {
					t.Fatal("qubit vector convention")
				}
			}
			if err := DensityFromBloch([3]T{r[0], r[1], r[2]}, again); err != nil {
				t.Fatal(err)
			}
			for i, a := range again {
				if !within(float64(a.Sub(rho[i]).Abs()), bound) {
					t.Fatal("qubit matrix convention")
				}
			}
		}
	}
}

func TestReplayHelpers(t *testing.T) {
	a, b := split([]int{1, 2, 3}, 5)
	z := cm([]float64{1, 2, 3, 4, 5})
	j := choiOf(2, []Complex[float64]{ComplexOne[float64](), {}, {}, ComplexOne[float64]()}, 1)
	if len(a) != 3 || len(b) != 0 || len(z) != 2 || len(flat(z)) != 4 || len(nums("-"))+len(ints("-")) != 0 || !closeTo(j[0], 1, 0) || j[1] != 1 || j[7] != 1 || subsystem("B") != SubsystemB || qubitChannel("PhaseDamping") != QubitChannelPhaseDamping {
		t.Fatal("helper conventions")
	}
	if within(math.NaN(), 1) || !math.IsInf(maxDiff([]float64{1}, nil), 1) || checkRoom("work", 0, 1) == nil {
		t.Fatal("bound and room checks")
	}
	sink := &replayCapture{}
	replay(sink, replayPath[float64](), "missing", func(string, []int, []float64) ([]float64, error) { return nil, nil })
	if len(sink.messages) != 1 || !strings.HasPrefix(sink.messages[0], "failed rows") {
		t.Fatal("missing rows must fail")
	}
}
