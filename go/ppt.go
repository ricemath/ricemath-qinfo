package qinfo

func pptDims(da, db int) (int, error) {
	if e := firstError(checkDim("da", da), checkDim("db", db)); e != nil {
		return 0, e
	}
	return da * db, invalidUnless(da*db <= MaxDim, "db", "da * db must be at most MAX_DIM")
}

// PartialTranspose writes rho with the chosen subsystem transposed, in rho units; it accepts non-Hermitian matrices.
// InvalidInputError checks da, db, product<=MaxDim, finite rho of length (da*db)²,
// which (A or B), then out capacity (da*db)². The output tail is kept.
func PartialTranspose[T Float](da, db int, which Subsystem, rho, out []Complex[T]) error {
	n, e := pptDims(da, db)
	if e != nil {
		return e
	}
	if e := firstError(checkValues("rho", rho, n*n), invalidUnless(which == SubsystemA || which == SubsystemB, "which", "must be A or B"), checkRoom("out", len(out), n*n)); e != nil {
		return e
	}
	for row := range n {
		for col := range n {
			i, k, j, l := row/db, row%db, col/db, col%db
			at := (i*db+l)*n + j*db + k
			if which == SubsystemA {
				at = (j*db+k)*n + i*db + l
			}
			out[row*n+col] = rho[at]
		}
	}
	return nil
}
func ptValues[T Float](da, db int, rho, work []Complex[T], values []T) (int, error) {
	n, e := pptDims(da, db)
	if e != nil {
		return 0, e
	}
	if e := firstError(checkHermitian("rho", n, rho), checkRoom("work", len(work), 2*n*n)); e != nil {
		return 0, e
	}
	for row := range n {
		for col := range n {
			i, k, j, l := row/db, row%db, col/db, col%db
			work[row*n+col] = hermAt(rho, n, i*db+l, j*db+k)
		}
	}
	return n, eigenLower(n, work[:n*n], values[:n], nil, work[n*n:])
}

// Negativity returns dimensionless -sum of negative eigenvalues of rho transposed on B, without cutoff.
// InvalidInputError checks da, db, product<=MaxDim, Hermitian rho, then work capacity 2*(da*db)²;
// NoValueError means eigen iteration failed. Trace and positivity are not checked.
func Negativity[T Float](da, db int, rho, work []Complex[T]) (T, error) {
	var values [MaxDim]T
	n, e := ptValues(da, db, rho, work, values[:])
	if e != nil {
		return 0, e
	}
	sum := T(0)
	for _, x := range values[:n] {
		if x < 0 {
			sum += x
		}
	}
	return 0 - sum, nil
}

// LogNegativity returns log2(sum |lambda|) in bits for the partial transpose spectrum.
// InvalidInputError follows Negativity, including work capacity 2*(da*db)²;
// NoValueError means eigen iteration failed or the trace norm is zero.
func LogNegativity[T Float](da, db int, rho, work []Complex[T]) (T, error) {
	var values [MaxDim]T
	n, e := ptValues(da, db, rho, work, values[:])
	if e != nil {
		return 0, e
	}
	sum := T(0)
	for _, x := range values[:n] {
		sum += abs(x)
	}
	if sum <= 0 {
		return 0, &NoValueError{"the trace norm is 0"}
	}
	return log2(sum), nil
}
func realignDims(da, db int) (int, error) {
	if e := checkDim("da", da); e != nil {
		return 0, e
	}
	if da*da > MaxDim {
		return 0, &InvalidInputError{"da", "da squared must be at most MAX_DIM"}
	}
	return pptDims(da, db)
}

// Realign writes R[i*da+k,j*db+l]=rho[i*db+j,k*db+l], in rho units.
// InvalidInputError checks da, da²<=MaxDim, db, da*db<=MaxDim, Hermitian rho,
// then out capacity (da*db)². It reads the Hermitian lower triangle and keeps the output tail.
func Realign[T Float](da, db int, rho, out []Complex[T]) error {
	n, e := realignDims(da, db)
	if e != nil {
		return e
	}
	if e := firstError(checkHermitian("rho", n, rho), checkRoom("out", len(out), n*n)); e != nil {
		return e
	}
	for i := range da {
		for k := range da {
			for j := range db {
				for l := range db {
					out[(i*da+k)*db*db+j*db+l] = hermAt(rho, n, i*db+j, k*db+l)
				}
			}
		}
	}
	return nil
}

// CcnrNorm returns dimensionless Tr sqrt(R R†), the computable cross norm of realigned rho.
// InvalidInputError checks dimensions and Hermitian rho as Realign, then work capacity
// (da*db)²+2*da⁴; a negative Gram spectrum names rho. NoValueError means eigen iteration failed.
func CcnrNorm[T Float](da, db int, rho, work []Complex[T]) (T, error) {
	n, e := realignDims(da, db)
	if e != nil {
		return 0, e
	}
	d, width := da*da, db*db
	if e := firstError(checkHermitian("rho", n, rho), checkRoom("work", len(work), n*n+2*d*d)); e != nil {
		return 0, e
	}
	r, gram, scratch := work[:n*n], work[n*n:n*n+d*d], work[n*n+d*d:]
	if e := Realign(da, db, rho, r); e != nil {
		return 0, e
	}
	for i := range d {
		for j := 0; j <= i; j++ {
			sum := ComplexZero[T]()
			for k := range width {
				sum = sum.Add(r[i*width+k].Mul(r[j*width+k].Conj()))
			}
			gram[i*d+j] = sum
		}
	}
	var values [MaxDim]T
	if e := eigenLower(d, gram, values[:d], nil, scratch); e != nil {
		return 0, e
	}
	if _, e := trimSpectrum("rho", d, values[:d]); e != nil {
		return 0, renameGramError(e)
	}
	sum := T(0)
	for _, x := range values[:d] {
		if x > 0 {
			sum += sqrt(x)
		}
	}
	return sum, nil
}
func renameGramError(_ error) error {
	return &InvalidInputError{"rho", "Gram matrix has a negative eigenvalue"}
}
