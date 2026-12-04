package qinfo

import "testing"

func TestMatrixAccess(t *testing.T) {
	a := []Complex[float64]{NewComplex(1.0, 2.0), NewComplex(3.0, 4.0)}
	if get(a, 1) != NewComplex(3.0, 4.0) || get(a, 9) != ComplexZero[float64]() {
		t.Fatal("get")
	}
	set(a, 0, ComplexReal(5.0))
	set(a, 9, ComplexReal(7.0))
	if get(a, 0) != ComplexReal(5.0) {
		t.Fatal("set")
	}
	r := []float32{1, 2}
	setReal(r, 1, 3)
	setReal(r, 5, 3)
	if getReal(r, 1) <= 2.5 || getReal(r, 7) > 0 {
		t.Fatal("real access")
	}
	p, err := prefixMut("w", r, 1)
	if err != nil || len(p) != 1 {
		t.Fatal("prefix")
	}
	p[0] = 9
	if r[0] != 9 {
		t.Fatal("prefix must alias")
	}
	if _, err := prefixMut("w", r, 3); err == nil {
		t.Fatal("short prefix")
	}
}

func TestMatrixHermitianView(t *testing.T) {
	a := []Complex[float64]{NewComplex(1.0, 9.0), NewComplex(99.0, 99.0), NewComplex(0.5, 0.25), ComplexReal(2.0)}
	for _, tc := range []struct {
		i, j int
		want Complex[float64]
	}{{0, 0, ComplexReal(1.0)}, {1, 0, NewComplex(0.5, 0.25)}, {0, 1, NewComplex(0.5, -0.25)}} {
		if hermAt(a, 2, tc.i, tc.j) != tc.want {
			t.Fatal("Hermitian view")
		}
	}
}
