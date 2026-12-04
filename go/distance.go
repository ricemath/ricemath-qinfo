package qinfo

import "errors"

// Fidelity returns dimensionless (Tr sqrt(sqrt(rho) sigma sqrt(rho)))². InvalidInputError checks d, Hermitian rho, sigma, then work capacity 4*d²; negative spectra name rho or sigma. NoValueError means eigen iteration failed.
func Fidelity[T Float](d int, rho, sigma, work []Complex[T]) (T, error) {
	if e := prepareDistance(d, rho, sigma, work, 4); e != nil {
		return 0, e
	}
	s, e := fidelitySum(d, rho, sigma, work)
	return T(s * s), e
}

// TraceDistance returns dimensionless Tr|rho-sigma|/2, without checking positivity. InvalidInputError checks d, Hermitian rho, sigma, then work capacity 2*d²; NoValueError means eigen iteration failed.
func TraceDistance[T Float](d int, rho, sigma, work []Complex[T]) (T, error) {
	if e := prepareDistance(d, rho, sigma, work, 2); e != nil {
		return 0, e
	}
	diff, scratch := work[:d*d], work[d*d:]
	for at := range d * d {
		diff[at] = hermAt(rho, d, at/d, at%d).Sub(hermAt(sigma, d, at/d, at%d))
	}
	var values [MaxDim]T
	if e := eigenLower(d, diff, values[:d], nil, scratch); e != nil {
		return 0, e
	}
	sum := T(0)
	for _, x := range values[:d] {
		sum += abs(x)
	}
	return T(sum * .5), nil
}

// BuresDistance returns dimensionless sqrt(max(Tr rho+Tr sigma-2 sqrt(F),0)). InvalidInputError and NoValueError follow Fidelity, including work capacity 4*d².
func BuresDistance[T Float](d int, rho, sigma, work []Complex[T]) (T, error) {
	if e := prepareDistance(d, rho, sigma, work, 4); e != nil {
		return 0, e
	}
	s, e := fidelitySum(d, rho, sigma, work)
	if e != nil {
		return 0, e
	}
	tr := T(0)
	for i := range d {
		tr = (tr + rho[i*d+i].Re) + sigma[i*d+i].Re
	}
	return sqrt(fmax(tr-(s+s), 0)), nil
}

func prepareDistance[T Float](d int, rho, sigma, work []Complex[T], blocks int) error {
	if e := checkDim("d", d); e != nil {
		return e
	}
	return firstError(checkHermitian("rho", d, rho), checkHermitian("sigma", d, sigma), checkRoom("work", len(work), blocks*d*d))
}

func renameInput(e error, old, name string) error {
	var bad *InvalidInputError
	if errors.As(e, &bad) && bad.Name == old {
		return &InvalidInputError{name, bad.Reason}
	}
	return e
}

func fidelitySum[T Float](d int, rho, sigma, work []Complex[T]) (T, error) {
	dd := d * d
	s, t, middle := work[:dd], work[dd:2*dd], work[2*dd:3*dd]
	if e := PsdSqrt(d, rho, s, work[dd:3*dd]); e != nil {
		return 0, renameInput(e, "a", "rho")
	}
	for at := range dd {
		sum := ComplexZero[T]()
		for k := range d {
			sum = sum.Add(s[at/d*d+k].Mul(hermAt(sigma, d, k, at%d)))
		}
		t[at] = sum
	}
	for at := range dd {
		sum := ComplexZero[T]()
		for k := range d {
			sum = sum.Add(t[at/d*d+k].Mul(s[k*d+at%d]))
		}
		middle[at] = sum
	}
	return spectralRootSum("sigma", "has a negative eigenvalue", d, middle, work[3*dd:])
}

// HilbertSchmidtDistance returns dimensionless sqrt(sum |rho_ij-sigma_ij|²), with scaled squares. InvalidInputError checks d, then finite Hermitian rho and sigma; positivity is not checked.
func HilbertSchmidtDistance[T Float](d int, rho, sigma []Complex[T]) (T, error) {
	if e := prepareDistance(d, rho, sigma, nil, 0); e != nil {
		return 0, e
	}
	scale := T(0)
	for at := range d * d {
		scale = fmax(scale, hermAt(rho, d, at/d, at%d).Sub(hermAt(sigma, d, at/d, at%d)).Abs())
	}
	if scale == 0 || !isFinite(scale) {
		return scale, nil
	}
	sum := T(0)
	for at := range d * d {
		z := hermAt(rho, d, at/d, at%d).Sub(hermAt(sigma, d, at/d, at%d))
		sum += NewComplex(z.Re/scale, z.Im/scale).NormSqr()
	}
	return T(scale * sqrt(sum)), nil
}

// JensenShannonDivergence returns max(S((rho+sigma)/2)-(S(rho)+S(sigma))/2,0), in bits. InvalidInputError checks d, Hermitian rho, sigma, work capacity 2*d², then positivity of rho and sigma. NoValueError means an entropy eigen iteration failed.
func JensenShannonDivergence[T Float](d int, rho, sigma, work []Complex[T]) (T, error) {
	if e := prepareDistance(d, rho, sigma, work, 2); e != nil {
		return 0, e
	}
	middle, scratch := work[:d*d], work[d*d:]
	a, e := VonNeumannEntropy(d, rho, scratch)
	if e != nil {
		return 0, e
	}
	b, e := VonNeumannEntropy(d, sigma, scratch)
	if e != nil {
		return 0, renameInput(e, "rho", "sigma")
	}
	for at := range d * d {
		middle[at] = hermAt(rho, d, at/d, at%d).Scale(.5).Add(hermAt(sigma, d, at/d, at%d).Scale(.5))
	}
	m, e := VonNeumannEntropy(d, middle, scratch)
	if e != nil {
		return 0, e
	}
	return fmax(m-T((a+b)*.5), 0), nil
}
