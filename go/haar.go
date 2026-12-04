package qinfo

// HaarState writes dimensionless z/||z|| from alternating real/imaginary standard normals.
// InvalidInputError checks d, exactly 2*d finite normals, then out capacity d;
// NoValueError means the samples have norm zero. The output tail is kept.
func HaarState[T Float](d int, normals []T, out []Complex[T]) error {
	if e := checkDim("d", d); e != nil {
		return e
	}
	if e := firstError(checkNormals(normals, 2*d), checkRoom("out", len(out), d)); e != nil {
		return e
	}
	sum := T(0)
	for k := range d {
		sum += normalSample(normals, k).NormSqr()
	}
	if sum <= 0 {
		return &NoValueError{"the samples have norm zero"}
	}
	r := sqrt(sum)
	for k := range d {
		z := normalSample(normals, k)
		out[k] = NewComplex(z.Re/r, z.Im/r)
	}
	return nil
}

// HaarUnitary writes dimensionless Q from Z=QR with positive real R diagonal, using two projection passes.
// InvalidInputError checks d, exactly 2*d² finite row-major normals, then out capacity d²;
// NoValueError means a projected column has zero norm. The output tail is kept.
func HaarUnitary[T Float](d int, normals []T, out []Complex[T]) error {
	if e := checkDim("d", d); e != nil {
		return e
	}
	if e := firstError(checkNormals(normals, 2*d*d), checkRoom("out", len(out), d*d)); e != nil {
		return e
	}
	for k := range d * d {
		out[k] = normalSample(normals, k)
	}
	var column [MaxDim]Complex[T]
	for j := range d {
		for i := range d {
			column[i] = out[i*d+j]
		}
		for range 2 {
			projectOff(d, j, out, column[:d])
		}
		sum := T(0)
		for _, z := range column[:d] {
			sum += z.NormSqr()
		}
		r := sqrt(sum)
		if r <= 0 {
			return &NoValueError{"a column is linearly dependent"}
		}
		for i, z := range column[:d] {
			out[i*d+j] = NewComplex(z.Re/r, z.Im/r)
		}
	}
	return nil
}

func checkNormals[T Float](normals []T, n int) error {
	if len(normals) != n {
		return &InvalidInputError{"normals", "has the wrong length"}
	}
	for _, x := range normals {
		if !isFinite(x) {
			return &InvalidInputError{"normals", "each entry must be finite"}
		}
	}
	return nil
}
func normalSample[T Float](a []T, k int) Complex[T] { return NewComplex(a[2*k], a[2*k+1]) }
func projectOff[T Float](d, j int, q, v []Complex[T]) {
	for k := range j {
		h := ComplexZero[T]()
		for i := range d {
			h = h.Add(q[i*d+k].Conj().Mul(v[i]))
		}
		for i := range d {
			v[i] = v[i].Sub(h.Mul(q[i*d+k]))
		}
	}
}
