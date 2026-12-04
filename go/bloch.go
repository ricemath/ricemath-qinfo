package qinfo

// BlochVector returns (2 Re rho10, 2 Im rho10, Re rho00 - Re rho11),
// dimensionless, reading the lower triangle and real diagonal without normalizing.
// InvalidInputError names rho for wrong length, nonfinite or non-Hermitian input.
func BlochVector[T Float](rho []Complex[T]) ([3]T, error) {
	if err := checkHermitian("rho", 2, rho); err != nil {
		return [3]T{}, err
	}
	off := hermAt(rho, 2, 1, 0)
	return [3]T{2 * off.Re, 2 * off.Im, hermAt(rho, 2, 0, 0).Re - hermAt(rho, 2, 1, 1).Re}, nil
}

// DensityFromBloch writes the dimensionless matrix (I+xX+yY+zZ)/2.
// InvalidInputError names r for nonfinite entries, then out for fewer than four
// entries. The radius is unrestricted; entries after the first four are preserved.
func DensityFromBloch[T Float](r [3]T, out []Complex[T]) error {
	for _, v := range r {
		if !isFinite(v) {
			return &InvalidInputError{"r", "each entry must be finite"}
		}
	}
	if err := checkRoom("out", len(out), 4); err != nil {
		return err
	}
	x, y, z := r[0], r[1], r[2]
	out[0] = ComplexReal(T((1 + z) * 0.5))
	out[1] = NewComplex(T(x*0.5), -T(y*0.5))
	out[2] = NewComplex(T(x*0.5), T(y*0.5))
	out[3] = ComplexReal(T((1 - z) * 0.5))
	return nil
}

// PauliExpectation returns dimensionless Re Tr(P rho), summing in ascending
// basis order. The first Pauli acts on the most significant qubit.
// InvalidInputError names paulis for lengths outside 1..6 or unknown letters,
// then rho for wrong length, nonfinite entries or failure of Hermitian symmetry.
func PauliExpectation[T Float](paulis []Pauli, rho []Complex[T]) (T, error) {
	if len(paulis) < 1 || len(paulis) > 6 {
		return 0, &InvalidInputError{"paulis", "must have 1 to 6 entries"}
	}
	for _, p := range paulis {
		if p < PauliI || p > PauliZ {
			return 0, &InvalidInputError{"paulis", "must contain I, X, Y or Z"}
		}
	}
	d := 1 << len(paulis)
	if err := checkHermitian("rho", d, rho); err != nil {
		return 0, err
	}
	sum := ComplexZero[T]()
	for k := range d {
		pi, phi := pauliImage[T](paulis, k)
		sum = sum.Add(phi.Mul(hermAt(rho, d, k, pi)))
	}
	return sum.Re, nil
}

func pauliImage[T Float](paulis []Pauli, k int) (int, Complex[T]) {
	pi, phi := 0, ComplexOne[T]()
	for q, p := range paulis {
		pos := len(paulis) - 1 - q
		bit := (k >> pos) & 1
		out, factor := pauliAct[T](p, bit)
		pi |= out << pos
		phi = phi.Mul(factor)
	}
	return pi, phi
}

func pauliAct[T Float](p Pauli, bit int) (int, Complex[T]) {
	switch p {
	case PauliI:
		return bit, ComplexOne[T]()
	case PauliX:
		return 1 - bit, ComplexOne[T]()
	case PauliY:
		return 1 - bit, NewComplex(T(0), T(1-2*bit))
	case PauliZ:
		return bit, ComplexReal(T(1 - 2*bit))
	default:
		panic("invalid Pauli")
	}
}

// GellMannVector writes dimensionless r_a = Tr(rho L_a), symmetric pairs,
// antisymmetric pairs, then diagonal generators with Tr(L_a L_b)=2 delta_ab.
// InvalidInputError checks d in 2..MaxDim, Hermitian rho, then out capacity.
// Entries past d*d-1 in out are preserved; trace and positivity are unrestricted.
func GellMannVector[T Float](d int, rho []Complex[T], out []T) error {
	if err := checkGellMannDim(d); err != nil {
		return err
	}
	if err := checkHermitian("rho", d, rho); err != nil {
		return err
	}
	if err := checkRoom("out", len(out), d*d-1); err != nil {
		return err
	}
	pairs, i := d*(d-1)/2, 0
	for j := range d {
		for k := j + 1; k < d; k++ {
			z := hermAt(rho, d, j, k)
			out[i] = 2 * z.Re
			out[pairs+i] = -2 * z.Im
			i++
		}
	}
	sum := T(0)
	for l := 1; l < d; l++ {
		sum += hermAt(rho, d, l-1, l-1).Re
		c := sqrt(T(2) / T(l*(l+1)))
		diagonal := sum - T(T(l)*hermAt(rho, d, l, l).Re)
		out[2*pairs+l-1] = c * diagonal
	}
	return nil
}

// DensityFromGellMann writes dimensionless rho = I/d + sum_a r_a L_a/2.
// InvalidInputError checks d in 2..MaxDim, then r for d*d-1 finite entries,
// then out capacity. The output has trace one; positivity is unrestricted.
// Entries after d*d in out are preserved.
func DensityFromGellMann[T Float](d int, r []T, out []Complex[T]) error {
	if err := checkGellMannDim(d); err != nil {
		return err
	}
	if len(r) != d*d-1 {
		return &InvalidInputError{"r", "must have d*d-1 finite entries"}
	}
	for _, v := range r {
		if !isFinite(v) {
			return &InvalidInputError{"r", "must have d*d-1 finite entries"}
		}
	}
	if err := checkRoom("out", len(out), d*d); err != nil {
		return err
	}
	for i := range d * d {
		out[i] = ComplexZero[T]()
	}
	for j := range d {
		out[j*d+j] = ComplexReal(T(1) / T(d))
	}
	pairs, i := d*(d-1)/2, 0
	for j := range d {
		for k := j + 1; k < d; k++ {
			z := NewComplex(T(r[i]*0.5), -T(r[pairs+i]*0.5))
			out[j*d+k] = z
			out[k*d+j] = z.Conj()
			i++
		}
	}
	for l := 1; l < d; l++ {
		c := T(r[2*pairs+l-1]*0.5) * sqrt(T(2)/T(l*(l+1)))
		for j := range l {
			out[j*d+j] = ComplexReal(hermAt(out, d, j, j).Re + c)
		}
		out[l*d+l] = ComplexReal(hermAt(out, d, l, l).Re - T(T(l)*c))
	}
	return nil
}

func checkGellMannDim(d int) error {
	if d < 2 || d > MaxDim {
		return &InvalidInputError{"d", "must be in 2 ..= MAX_DIM"}
	}
	return nil
}
