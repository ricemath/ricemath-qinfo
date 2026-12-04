package qinfo

// Entry accessors return zero or do nothing outside the slice.
func get[T Float](a []Complex[T], i int) Complex[T] {
	if i >= 0 && i < len(a) {
		return a[i]
	}
	return ComplexZero[T]()
}

func set[T Float](a []Complex[T], i int, v Complex[T]) {
	if i >= 0 && i < len(a) {
		a[i] = v
	}
}

func getReal[T Float](a []T, i int) T {
	if i >= 0 && i < len(a) {
		return a[i]
	}
	return 0
}

func setReal[T Float](a []T, i int, v T) {
	if i >= 0 && i < len(a) {
		a[i] = v
	}
}

// hermAt reads the lower triangle and the real part of the diagonal.
func hermAt[T Float](a []Complex[T], d, i, j int) Complex[T] {
	if i > j {
		return get(a, i*d+j)
	}
	if i < j {
		return get(a, j*d+i).Conj()
	}
	return ComplexReal(get(a, i*d+i).Re)
}

func prefixMut[X any](name string, a []X, n int) ([]X, error) {
	if n < 0 || n > len(a) {
		return nil, &InvalidInputError{name, "is too short"}
	}
	return a[:n], nil
}
