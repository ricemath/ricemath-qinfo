package qinfo

// Complex is Re + i Im, in the input's units; construction never errors.
type Complex[T Float] struct{ Re, Im T }

// NewComplex returns re + i im in the input's units; it never errors.
func NewComplex[T Float](re, im T) Complex[T] { return Complex[T]{re, im} }

// ComplexReal returns re + i 0 in the input's units; it never errors.
func ComplexReal[T Float](re T) Complex[T] { return NewComplex(re, 0) }

// ComplexZero returns the dimensionless additive identity 0; it never errors.
func ComplexZero[T Float]() Complex[T] { return ComplexReal(T(0)) }

// ComplexOne returns the dimensionless multiplicative identity 1; it never errors.
func ComplexOne[T Float]() Complex[T] { return ComplexReal(T(1)) }

// Conj returns Re - i Im in the same units; it never errors.
func (z Complex[T]) Conj() Complex[T] { return NewComplex(z.Re, -z.Im) }

// NormSqr returns Re² + Im² in squared input units; it never errors.
func (z Complex[T]) NormSqr() T { return T(z.Re*z.Re) + T(z.Im*z.Im) }

// Abs returns hypot(Re, Im) in the same units; it never errors.
func (z Complex[T]) Abs() T { return hypot(z.Re, z.Im) }

// Scale returns (Re s, Im s) in the product's units; it never errors.
func (z Complex[T]) Scale(s T) Complex[T] { return NewComplex(T(z.Re*s), T(z.Im*s)) }

// IsFinite reports whether both components are finite, without units or errors.
func (z Complex[T]) IsFinite() bool { return isFinite(z.Re) && isFinite(z.Im) }

// Add returns z + q in their shared units; it never errors.
func (z Complex[T]) Add(q Complex[T]) Complex[T] { return NewComplex(z.Re+q.Re, z.Im+q.Im) }

// Sub returns z - q in their shared units; it never errors.
func (z Complex[T]) Sub(q Complex[T]) Complex[T] { return NewComplex(z.Re-q.Re, z.Im-q.Im) }

// Mul returns (Re q.Re - Im q.Im) + i (Re q.Im + Im q.Re), in product units; it never errors.
func (z Complex[T]) Mul(q Complex[T]) Complex[T] {
	return NewComplex(T(z.Re*q.Re)-T(z.Im*q.Im), T(z.Re*q.Im)+T(z.Im*q.Re))
}

// Neg returns -z in the same units; it never errors.
func (z Complex[T]) Neg() Complex[T] { return NewComplex(-z.Re, -z.Im) }
