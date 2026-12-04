package qinfo

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-qinfo-rust/go/internal/fixture"
)

func TestComplexArithmetic(t *testing.T) {
	p, q := NewComplex(1.0, 2.0), NewComplex(3.0, -1.0)
	for _, tc := range []struct{ got, want Complex[float64] }{
		{p.Add(q), NewComplex(4.0, 1.0)},
		{p.Sub(q), NewComplex(-2.0, 3.0)},
		{p.Mul(q), NewComplex(5.0, 5.0)},
		{p.Neg(), NewComplex(-1.0, -2.0)},
		{p.Conj(), NewComplex(1.0, -2.0)},
		{p.Scale(0.5), NewComplex(0.5, 1.0)},
		{ComplexZero[float64]().Add(ComplexOne[float64]()), ComplexReal(1.0)},
		{ComplexReal(2.5), NewComplex(2.5, 0.0)},
	} {
		if math.Float64bits(tc.got.Re) != math.Float64bits(tc.want.Re) || math.Float64bits(tc.got.Im) != math.Float64bits(tc.want.Im) {
			t.Fatalf("got %v, want %v", tc.got, tc.want)
		}
	}
}

func TestComplexModulusAndFlags(t *testing.T) {
	z := NewComplex(float32(3), float32(4))
	var zero Complex[float64]
	if math.Float32bits(z.Abs()) != math.Float32bits(5) || math.Float32bits(z.NormSqr()) != math.Float32bits(25) || !NewComplex(float32(3e30), float32(4e30)).IsFinite() || !z.IsFinite() || NewComplex(1.0, math.NaN()).IsFinite() || zero != ComplexZero[float64]() {
		t.Fatal("modulus or finite flags")
	}
	if NewComplex(math.Inf(1), 0.0).IsFinite() || NewComplex(math.NaN(), 0.0).IsFinite() {
		t.Fatal("nonfinite real component")
	}
}

func TestComplexFixtureReplay(t *testing.T) {
	for _, file := range []string{"values.tsv", "values_f32.tsv"} {
		table, err := fixture.Read("../tests/fixtures/" + file)
		if err != nil {
			t.Fatal(err)
		}
		count := 0
		for _, row := range table.Rows {
			if row[table.Col("function")] == "complex" || row[table.Col("function")] == "types" {
				count++
			}
		}
		if count != 0 {
			t.Fatal("unexpected complex/types fixtures require replay")
		}
		t.Logf("%s: complex/types replay: 0 rows; Rust modules have unit tests only", file)
	}
}

func TestComplexFloatHelpers(t *testing.T) {
	type single float32
	if !is32[single]() || is32[float64]() || epsilon[float32]() != 0x1p-23 || epsilon[float64]() != 0x1p-52 {
		t.Fatal("precision")
	}
	if sqrt(float32(9)) != 3 || hypot(3.0, 4.0) != 5 || exp(float32(0)) != 1 || ln(1.0) != 0 || log2(float32(0.25)) != -2 || powf(2.0, 10.0) != 1024 {
		t.Fatal("math wrappers")
	}
	if exponent(-6.0) != 3 || exponent(float32(0.75)) != 0 || exponent(0.0) != 0 || scalePow2(float32(3), -2) != 0.75 || !math.IsInf(float64(scalePow2(float32(1), 200)), 1) {
		t.Fatal("binary scaling")
	}
}

func TestComplexFloatFlagsAndConversions(t *testing.T) {
	nan, negzero := math.NaN(), math.Copysign(0, -1)
	if fmin(nan, 2.0) != 2 || fmax(nan, 2.0) != 2 || !isNaN(fmin(2.0, nan)) || !isNaN(fmax(2.0, nan)) || !math.Signbit(fmin(0.0, negzero)) || !math.Signbit(fmax(0.0, negzero)) || math.Signbit(abs(negzero)) {
		t.Fatal("NaN or signed zero")
	}
	if fromU32[float64](7) != 7 || fromUsize[float32](5) != 5 || !math.IsInf(fromUsize[float64](1<<32), 1) || toF64(float32(0.5)) != 0.5 {
		t.Fatal("conversions")
	}
}

func TestComplexInputChecks(t *testing.T) {
	h := []Complex[float64]{NewComplex(1.0, 0.0), NewComplex(0.5, -0.25), NewComplex(0.5, 0.25), NewComplex(2.0, 0.0)}
	for _, err := range []error{checkDim("d", 1), checkDim("d", 64), checkValues("a", h, 4), checkHermitian("a", 2, h), checkRoom("out", 5, 4)} {
		if err != nil {
			t.Fatal(err)
		}
	}
	for _, tc := range []struct {
		err          error
		name, reason string
	}{
		{checkDim("d", 0), "d", "must be in 1 ..= MAX_DIM"},
		{checkDim("db", 65), "db", "must be in 1 ..= MAX_DIM"},
		{checkDim("d", -1), "d", "must be in 1 ..= MAX_DIM"},
		{checkValues("ket", []Complex[float64]{NewComplex(math.NaN(), 0.0)}, 2), "ket", "has the wrong length"},
		{checkValues("ket", []Complex[float64]{NewComplex(math.NaN(), 0.0)}, 1), "ket", "each entry must be finite"},
		{checkRoom("out", 3, 4), "out", "is too short"},
	} {
		var got *InvalidInputError
		if !errors.Is(tc.err, ErrInvalidInput) || !errors.As(tc.err, &got) || got.Name != tc.name || got.Reason != tc.reason {
			t.Fatalf("unexpected error: %v", tc.err)
		}
	}
	h[1].Re += 1e-15
	if err := checkHermitian("a", 2, h); err != nil {
		t.Fatal(err)
	}
	h[1].Im = 0.25
	if err := checkHermitian("a", 2, h); err == nil {
		t.Fatal("accepted non-Hermitian")
	}
	h[1].Im, h[3].Im = -0.25, 1e-3
	if err := checkHermitian("a", 2, h); err == nil {
		t.Fatal("accepted imaginary diagonal")
	}
	if err := checkHermitian("a", 2, h[:3]); err == nil {
		t.Fatal("accepted wrong length")
	}
}

func TestComplexFloat32RoundingAndHermitianBoundary(t *testing.T) {
	eps := epsilon[float32]()
	p, q := NewComplex(1+eps, float32(1)), NewComplex(1-eps, float32(1))
	if math.Float32bits(p.Mul(q).Re) != math.Float32bits(0) {
		t.Fatal("product must round before subtraction")
	}
	p, q = NewComplex(float32(1), float32(2)), NewComplex(float32(3), float32(-1))
	if p.Add(q) != NewComplex(float32(4), float32(1)) || p.Sub(q) != NewComplex(float32(-2), float32(3)) || p.Mul(q) != NewComplex(float32(5), float32(5)) {
		t.Fatal("float32 arithmetic")
	}
	h := []Complex[float32]{NewComplex(float32(1), 64*eps)}
	if err := checkHermitian("rho", 1, h); err != nil {
		t.Fatal(err)
	}
	h[0].Im = 65 * eps
	var invalid *InvalidInputError
	if err := checkHermitian("rho", 1, h); !errors.As(err, &invalid) || invalid.Name != "rho" || invalid.Reason != "must be Hermitian (the diagonal is not real)" {
		t.Fatalf("Hermitian boundary: %v", err)
	}
}
