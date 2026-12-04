package qinfo

// HermitianEigenvalues returns ascending lambda in a=V diag(lambda) V†, in a units.
// InvalidInputError checks d, Hermitian a, values and work capacity d²; NoValueError means no convergence.
func HermitianEigenvalues[T Float](d int, a []Complex[T], values []T, work []Complex[T]) error {
	if e := firstError(checkSpectralInput("a", d, a), checkRoom("values", len(values), d), checkRoom("work", len(work), d*d)); e != nil {
		return e
	}
	return eigenLower(d, a, values, nil, work)
}

// HermitianEigen returns a=V diag(lambda) V† with ascending values in a units and dimensionless vector columns.
// InvalidInputError checks d, Hermitian a, values, vectors and work capacities; NoValueError means no convergence.
func HermitianEigen[T Float](d int, a []Complex[T], values []T, vectors []Complex[T], work []Complex[T]) error {
	if e := firstError(checkSpectralInput("a", d, a), checkRoom("values", len(values), d), checkRoom("vectors", len(vectors), d*d), checkRoom("work", len(work), d*d)); e != nil {
		return e
	}
	return eigenLower(d, a, values, vectors, work)
}

// PsdSqrt writes V diag(sqrt(lambda)) V† in square-root input units, trimming eigenvalues at 8*d*eps*max|lambda|.
// InvalidInputError checks d, Hermitian positive a, out capacity d² and work capacity 2*d²; NoValueError means no convergence.
func PsdSqrt[T Float](d int, a []Complex[T], out []Complex[T], work []Complex[T]) error {
	if e := firstError(checkSpectralInput("a", d, a), checkRoom("out", len(out), d*d), checkRoom("work", len(work), 2*d*d)); e != nil {
		return e
	}
	copyWork, v := work[:d*d], work[d*d:]
	var buf [MaxDim]T
	values := buf[:d]
	if e := eigenLower(d, a, values, v, copyWork); e != nil {
		return e
	}
	if _, e := trimSpectrum("a", d, values); e != nil {
		return e
	}
	for k, x := range values {
		values[k] = sqrt(x)
	}
	for i := range d {
		for j := range d {
			s := ComplexZero[T]()
			for k := range d {
				s = s.Add(v[i*d+k].Mul(v[j*d+k].Conj()).Scale(values[k]))
			}
			out[i*d+j] = s
		}
	}
	return nil
}
func cutoff[T Float](d int, top T) T { return T(T(8*d)*epsilon[T]()) * top }
func eigenLower[T Float](d int, a []Complex[T], values []T, v, work []Complex[T]) error {
	m := T(0)
	for i := range d {
		for j := 0; j <= i; j++ {
			z := a[i*d+j]
			m = fmax(fmax(m, abs(z.Re)), abs(z.Im))
		}
	}
	if v != nil {
		for i := range d {
			for j := range d {
				v[i*d+j] = ComplexZero[T]()
				if i == j {
					v[i*d+j] = ComplexOne[T]()
				}
			}
		}
	}
	if m <= 0 {
		clear(values[:d])
		return nil
	}
	e := exponent(m)
	for i := range d {
		for j := range d {
			z := hermAt(a, d, i, j)
			work[i*d+j] = NewComplex(scalePow2(z.Re, -e), scalePow2(z.Im, -e))
		}
	}
	if err := jacobiIterate(d, work, v); err != nil {
		return err
	}
	for i := range d {
		values[i] = scalePow2(work[i*d+i].Re, e)
	}
	for i := 1; i < d; i++ {
		for j := i; j > 0 && values[j-1] > values[j]; j-- {
			values[j-1], values[j] = values[j], values[j-1]
			if v != nil {
				for r := range d {
					v[r*d+j-1], v[r*d+j] = v[r*d+j], v[r*d+j-1]
				}
			}
		}
	}
	return nil
}

func jacobiIterate[T Float](d int, w, v []Complex[T]) error {
	fro := T(0)
	for _, z := range w {
		fro += z.NormSqr()
	}
	tol := T(epsilon[T]()*epsilon[T]()) * fro
	for sweep := 0; ; sweep++ {
		off := T(0)
		for i := range d {
			for j := range d {
				if i != j {
					off += w[i*d+j].NormSqr()
				}
			}
		}
		if off <= tol {
			return nil
		}
		if sweep == 64 {
			return &NoValueError{"the Jacobi iteration did not converge"}
		}
		for p := range d {
			for q := p + 1; q < d; q++ {
				jacobiRotate(d, w, v, p, q)
			}
		}
	}
}

func jacobiRotate[T Float](d int, w, v []Complex[T], p, q int) {
	apq := w[p*d+q]
	g := apq.Abs()
	if g <= 0 {
		return
	}
	app, aqq := w[p*d+p].Re, w[q*d+q].Re
	tau := (aqq - app) / (g + g)
	t := T(1) / (abs(tau) + sqrt(1+T(tau*tau)))
	if tau < 0 {
		t = -t
	}
	c := T(1) / sqrt(1+T(t*t))
	s := T(t * c)
	h := NewComplex(apq.Re/g, -(apq.Im / g))
	tg := T(t * g)
	for r := range d {
		if r == p || r == q {
			continue
		}
		x := w[r*d+p]
		y := h.Mul(w[r*d+q])
		xn, yn := x.Scale(c).Sub(y.Scale(s)), x.Scale(s).Add(y.Scale(c))
		w[r*d+p], w[r*d+q], w[p*d+r], w[q*d+r] = xn, yn, xn.Conj(), yn.Conj()
	}
	w[p*d+p], w[q*d+q] = ComplexReal(app-tg), ComplexReal(aqq+tg)
	w[p*d+q], w[q*d+p] = ComplexZero[T](), ComplexZero[T]()
	if v != nil {
		for r := range d {
			x := v[r*d+p]
			y := h.Mul(v[r*d+q])
			v[r*d+p], v[r*d+q] = x.Scale(c).Sub(y.Scale(s)), x.Scale(s).Add(y.Scale(c))
		}
	}
}

func checkSpectralInput[T Float](name string, d int, a []Complex[T]) error {
	if e := checkDim("d", d); e != nil {
		return e
	}
	return checkHermitian(name, d, a)
}
