package qinfo

// ShannonEntropy returns -sum p*log2(p) in bits, without normalization.
// InvalidInputError names p when empty, nonfinite or negative.
func ShannonEntropy[T Float](p []T) (T, error) {
	if len(p) == 0 {
		return 0, &InvalidInputError{"p", "must be nonempty, finite and nonnegative"}
	}
	for _, x := range p {
		if !isFinite(x) || x < 0 {
			return 0, &InvalidInputError{"p", "must be nonempty, finite and nonnegative"}
		}
	}
	return entropySum(p), nil
}

// VonNeumannEntropy returns -Tr(rho log2 rho) in bits, using the eigenvalue cutoff.
// InvalidInputError checks d, Hermitian positive rho and work capacity d²; NoValueError means no convergence.
func VonNeumannEntropy[T Float](d int, rho, work []Complex[T]) (T, error) {
	if e := firstError(checkSpectralInput("rho", d, rho), checkRoom("work", len(work), d*d)); e != nil {
		return 0, e
	}
	var buf [MaxDim]T
	values := buf[:d]
	if e := eigenLower(d, rho, values, nil, work); e != nil {
		return 0, e
	}
	if _, e := trimSpectrum("rho", d, values); e != nil {
		return 0, e
	}
	return entropySum(values), nil
}

// RenyiEntropy returns log2(Tr rho^alpha)/(1-alpha) in bits, or VonNeumannEntropy at alpha=1.
// InvalidInputError checks d, finite positive alpha, Hermitian positive rho and work capacity d²; NoValueError means no convergence.
func RenyiEntropy[T Float](d int, alpha T, rho, work []Complex[T]) (T, error) {
	if e := checkDim("d", d); e != nil {
		return 0, e
	}
	if !isFinite(alpha) || alpha <= 0 {
		return 0, &InvalidInputError{"alpha", "must be finite and positive"}
	}
	if e := firstError(checkHermitian("rho", d, rho), checkRoom("work", len(work), d*d)); e != nil {
		return 0, e
	}
	if alpha == 1 {
		return VonNeumannEntropy(d, rho, work)
	}
	var buf [MaxDim]T
	values := buf[:d]
	if e := eigenLower(d, rho, values, nil, work); e != nil {
		return 0, e
	}
	if _, e := trimSpectrum("rho", d, values); e != nil {
		return 0, e
	}
	sum := T(0)
	for _, x := range values {
		if x > 0 {
			sum += powf(x, alpha)
		}
	}
	return log2(sum) / (1 - alpha), nil
}

// RelativeEntropy returns Tr rho(log2 rho-log2 sigma) in bits.
// InvalidInputError checks d, Hermitian positive rho then sigma, work capacity 3*d²; NoValueError means missing support or no convergence.
func RelativeEntropy[T Float](d int, rho, sigma, work []Complex[T]) (T, error) {
	if e := checkDim("d", d); e != nil {
		return 0, e
	}
	if e := firstError(checkHermitian("rho", d, rho), checkHermitian("sigma", d, sigma), checkRoom("work", len(work), 3*d*d)); e != nil {
		return 0, e
	}
	scratch, v, w := work[:d*d], work[d*d:2*d*d], work[2*d*d:]
	var lb, mb [MaxDim]T
	lambda, mu := lb[:d], mb[:d]
	if e := eigenLower(d, rho, lambda, v, scratch); e != nil {
		return 0, e
	}
	support, e := trimSpectrum("rho", d, lambda)
	if e != nil {
		return 0, e
	}
	if e := eigenLower(d, sigma, mu, w, scratch); e != nil {
		return 0, e
	}
	if _, e := trimSpectrum("sigma", d, mu); e != nil {
		return 0, e
	}
	s := -entropySum(lambda)
	for j, m := range mu {
		weight := T(0)
		for i, l := range lambda {
			overlap := ComplexZero[T]()
			for r := range d {
				overlap = overlap.Add(v[r*d+i].Conj().Mul(w[r*d+j]))
			}
			weight = T(l*overlap.NormSqr()) + weight
		}
		if m > 0 {
			s -= T(weight * log2(m))
		} else if weight > support {
			return 0, &NoValueError{"rho lies outside the support of sigma"}
		}
	}
	return s, nil
}

func entropySum[T Float](values []T) T {
	s := T(0)
	for _, x := range values {
		if x > 0 {
			s -= T(x * log2(x))
		}
	}
	return s
}

func trimSpectrum[T Float](name string, d int, values []T) (T, error) {
	top := T(0)
	for _, x := range values {
		top = fmax(top, abs(x))
	}
	c := cutoff(d, top)
	for i, x := range values {
		if x < -c {
			return 0, &InvalidInputError{name, "has a negative eigenvalue"}
		}
		if x <= c {
			values[i] = 0
		}
	}
	return c, nil
}

// ConditionalEntropy returns S(AB)-S(B) in bits, with A the first subsystem.
// InvalidInputError checks da, db, product<=MaxDim, Hermitian positive rho and work capacity 3*(da*db)²; NoValueError means no convergence.
func ConditionalEntropy[T Float](da, db int, rho, work []Complex[T]) (T, error) {
	ab, _, b, e := bipartiteEntropies(da, db, rho, work)
	return ab - b, e
}

// MutualInformation returns S(A)+S(B)-S(AB) in bits.
// InvalidInputError and NoValueError follow ConditionalEntropy with identical input order.
func MutualInformation[T Float](da, db int, rho, work []Complex[T]) (T, error) {
	ab, a, b, e := bipartiteEntropies(da, db, rho, work)
	return (a + b) - ab, e
}

func bipartiteEntropies[T Float](da, db int, rho, work []Complex[T]) (h, ha, hb T, err error) {
	if e := firstError(checkDim("da", da), checkDim("db", db)); e != nil {
		return 0, 0, 0, e
	}
	n := da * db
	if n > MaxDim {
		return 0, 0, 0, &InvalidInputError{"db", "da * db must be at most MAX_DIM"}
	}
	if e := firstError(checkHermitian("rho", n, rho), checkRoom("work", len(work), 3*n*n)); e != nil {
		return 0, 0, 0, e
	}
	cp, marginal, scratch := work[:n*n], work[n*n:2*n*n], work[2*n*n:]
	for i := range n {
		for j := range n {
			cp[i*n+j] = hermAt(rho, n, i, j)
		}
	}
	ab, e := VonNeumannEntropy(n, cp, scratch)
	if e != nil {
		return 0, 0, 0, e
	}
	if e := PartialTrace(da, db, SubsystemB, cp, marginal); e != nil {
		return 0, 0, 0, e
	}
	b, e := VonNeumannEntropy(db, marginal[:db*db], scratch)
	if e != nil {
		return 0, 0, 0, e
	}
	if e := PartialTrace(da, db, SubsystemA, cp, marginal); e != nil {
		return 0, 0, 0, e
	}
	a, e := VonNeumannEntropy(da, marginal[:da*da], scratch)
	return ab, a, b, e
}
