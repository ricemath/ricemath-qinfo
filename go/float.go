package qinfo

import "math"

// Abs, conversions, Frexp and Ldexp give the exact or correctly rounded
// libm bits, including float32. Sqrt is correctly rounded for both types.
// Hypot, Exp, Log, Log2 and Pow use other algorithms than Rust libm;
// float32 evaluates in float64 then rounds, agreeing within fixture tolerances.
func is32[T Float]() bool { return fromF64[T](1+0x1p-52) == 1 }

func epsilon[T Float]() T {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}
func fromF64[T Float](v float64) T { return T(v) }
func fromU32[T Float](v uint32) T  { return fromF64[T](float64(v)) }
func fromUsize[T Float](v uint64) T {
	if v > math.MaxUint32 {
		return T(math.Inf(1))
	}
	return fromU32[T](uint32(v))
}
func toF64[T Float](v T) float64 { return float64(v) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}
func abs[T Float](x T) T              { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T             { return T(math.Sqrt(float64(x))) }
func hypot[T Float](x, y T) T         { return T(math.Hypot(float64(x), float64(y))) }
func exp[T Float](x T) T              { return T(math.Exp(float64(x))) }
func ln[T Float](x T) T               { return T(math.Log(float64(x))) }
func log2[T Float](x T) T             { return T(math.Log2(float64(x))) }
func powf[T Float](x, y T) T          { return T(math.Pow(float64(x), float64(y))) }
func exponent[T Float](x T) int       { _, e := math.Frexp(float64(x)); return e }
func scalePow2[T Float](x T, n int) T { return T(math.Ldexp(float64(x), n)) }
func isNaN[T Float](x T) bool         { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool      { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func checkDim(name string, d int) error {
	if d < 1 || d > MaxDim {
		return &InvalidInputError{name, "must be in 1 ..= MAX_DIM"}
	}
	return nil
}

func checkValues[T Float](name string, values []Complex[T], length int) error {
	if len(values) != length {
		return &InvalidInputError{name, "has the wrong length"}
	}
	for _, z := range values {
		if !z.IsFinite() {
			return &InvalidInputError{name, "each entry must be finite"}
		}
	}
	return nil
}

func checkHermitian[T Float](name string, d int, a []Complex[T]) error {
	if err := checkValues(name, a, d*d); err != nil {
		return err
	}
	m := T(0)
	for _, z := range a {
		m = fmax(fmax(m, abs(z.Re)), abs(z.Im))
	}
	tol := T(64*epsilon[T]()) * m
	for i := range d {
		if abs(a[i*d+i].Im) > tol {
			return &InvalidInputError{name, "must be Hermitian (the diagonal is not real)"}
		}
		for j := range i {
			e := a[i*d+j].Sub(a[j*d+i].Conj())
			if abs(e.Re) > tol || abs(e.Im) > tol {
				return &InvalidInputError{name, "must be Hermitian"}
			}
		}
	}
	return nil
}

func checkRoom(name string, length, need int) error {
	if length < need {
		return &InvalidInputError{name, "is too short"}
	}
	return nil
}
