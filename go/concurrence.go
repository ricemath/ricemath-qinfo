package qinfo

import "errors"

// ConcurrencePure returns dimensionless 2|psi0*psi3-psi1*psi2|/||psi||².
// InvalidInputError names psi for length other than four, nonfinite entries or zero norm.
func ConcurrencePure[T Float](psi []Complex[T]) (T, error) {
	if e := checkValues("psi", psi, 4); e != nil {
		return 0, e
	}
	norm, e := ketNorm(psi)
	if e != nil {
		return 0, e
	}
	return T(2*psi[0].Mul(psi[3]).Sub(psi[1].Mul(psi[2])).Abs()) / norm, nil
}

func ketNorm[T Float](psi []Complex[T]) (T, error) {
	norm := T(0)
	for _, z := range psi {
		norm += z.NormSqr()
	}
	if norm <= 0 {
		return 0, &InvalidInputError{"psi", "norm must be positive"}
	}
	return norm, nil
}

// IConcurrence returns dimensionless 2*sqrt(sum of squared 2x2 minors)/||psi||².
// InvalidInputError checks da, db, product<=MaxDim, then finite psi of positive norm and length da*db.
func IConcurrence[T Float](da, db int, psi []Complex[T]) (T, error) {
	if e := firstError(checkDim("da", da), checkDim("db", db)); e != nil {
		return 0, e
	}
	if da > MaxDim/db {
		return 0, &InvalidInputError{"db", "dimension product exceeds MAX_DIM"}
	}
	if e := checkValues("psi", psi, da*db); e != nil {
		return 0, e
	}
	norm, e := ketNorm(psi)
	if e != nil {
		return 0, e
	}
	minors := T(0)
	for i := range da {
		for j := i + 1; j < da; j++ {
			for k := range db {
				for l := k + 1; l < db; l++ {
					m := psi[i*db+k].Mul(psi[j*db+l]).Sub(psi[i*db+l].Mul(psi[j*db+k]))
					minors += m.NormSqr()
				}
			}
		}
	}
	return T(2*sqrt(minors)) / norm, nil
}

// Concurrence returns max(0,sqrt(lambda3)-sqrt(lambda2)-sqrt(lambda1)-sqrt(lambda0)), dimensionless for normalized rho.
// InvalidInputError checks Hermitian positive rho of length 16 then work capacity 64; NoValueError means no convergence.
func Concurrence[T Float](rho, work []Complex[T]) (T, error) {
	if e := firstError(checkHermitian("rho", 4, rho), checkRoom("work", len(work), 64)); e != nil {
		return 0, e
	}
	s, product, m, scratch := work[:16], work[16:32], work[32:48], work[48:64]
	if e := PsdSqrt(4, rho, s, work[16:48]); e != nil {
		var v *InvalidInputError
		if errors.As(e, &v) && v.Name == "a" {
			return 0, &InvalidInputError{"rho", v.Reason}
		}
		return 0, e
	}
	for i := range 4 {
		for j := range 4 {
			sum := ComplexZero[T]()
			for k := range 4 {
				sum = sum.Add(s[i*4+k].Mul(spinFlip(rho, k, j)))
			}
			product[i*4+j] = sum
		}
	}
	for i := range 4 {
		for j := range 4 {
			sum := ComplexZero[T]()
			for k := range 4 {
				sum = sum.Add(product[i*4+k].Mul(s[k*4+j]))
			}
			m[i*4+j] = sum
		}
	}
	var values [4]T
	if e := eigenLower(4, m, values[:], nil, scratch); e != nil {
		return 0, e
	}
	top := T(0)
	for _, v := range values {
		top = fmax(top, abs(v))
	}
	c := cutoff(4, top)
	for k, v := range values {
		values[k] = 0
		if v > c {
			values[k] = sqrt(v)
		}
	}
	return fmax(((values[3]-values[2])-values[1])-values[0], 0), nil
}

func spinFlip[T Float](rho []Complex[T], i, j int) Complex[T] {
	si, sj := T(1), T(1)
	if i == 0 || i == 3 {
		si = -1
	}
	if j == 0 || j == 3 {
		sj = -1
	}
	return hermAt(rho, 4, 3-i, 3-j).Conj().Scale(T(si * sj))
}

// EntanglementOfFormation returns h2((1+sqrt(1-C²))/2) in bits, C=Concurrence(rho).
// InvalidInputError and NoValueError follow Concurrence, including rho and work checks.
func EntanglementOfFormation[T Float](rho, work []Complex[T]) (T, error) {
	c, e := Concurrence(rho, work)
	if e != nil {
		return 0, e
	}
	if c <= 0 {
		return 0, nil
	}
	r := sqrt(T((1 - c) * (1 + c)))
	x := T((1 + r) * .5)
	y := T(c*c) / T((1+r)*2)
	s := T(0)
	if x > 0 {
		s -= T(x * log2(x))
	}
	if y > 0 {
		s -= T(y * log2(y))
	}
	return s, nil
}
