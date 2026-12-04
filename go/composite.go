package qinfo

func checkDB(da, db int) error {
	if e := checkDim("db", db); e != nil {
		return e
	}
	if da*db > MaxDim {
		return &InvalidInputError{"db", "da * db must be at most MAX_DIM"}
	}
	return nil
}

// Kron writes (a⊗b)[i*db+k,j*db+l]=a[i,j]b[k,l], in product units.
// InvalidInputError checks da, finite a of length da², db and da*db<=MaxDim, finite b of length db², then out capacity (da*db)².
func Kron[T Float](da int, a []Complex[T], db int, b []Complex[T], out []Complex[T]) error {
	if e := firstError(checkDim("da", da), checkValues("a", a, da*da), checkDB(da, db), checkValues("b", b, db*db)); e != nil {
		return e
	}
	n := da * db
	if e := checkRoom("out", len(out), n*n); e != nil {
		return e
	}
	for row := range n {
		for col := range n {
			out[row*n+col] = a[(row/db)*da+col/db].Mul(b[(row%db)*db+col%db])
		}
	}
	return nil
}

// PartialTrace sums rho over the removed subsystem in ascending order from zero, in rho units.
// InvalidInputError checks da, db and product<=MaxDim, finite rho of length product², keep, then out capacity kept².
func PartialTrace[T Float](da int, db int, keep Subsystem, rho []Complex[T], out []Complex[T]) error {
	if e := firstError(checkDim("da", da), checkDB(da, db)); e != nil {
		return e
	}
	n := da * db
	if e := checkValues("rho", rho, n*n); e != nil {
		return e
	}
	if keep != SubsystemA && keep != SubsystemB {
		return &InvalidInputError{"keep", "must be A or B"}
	}
	_, e := PartialTraceMulti([]int{da, db}, []bool{keep == SubsystemA, keep == SubsystemB}, rho, out)
	return e
}

func checkDims(dims []int) (int, error) {
	n := 1
	if len(dims) == 0 {
		return 0, &InvalidInputError{"dims", "must be in 1 ..= MAX_DIM"}
	}
	for _, d := range dims {
		if d < 1 || d > MaxDim || n > MaxDim/d {
			return 0, &InvalidInputError{"dims", "must be in 1 ..= MAX_DIM"}
		}
		n *= d
	}
	return n, nil
}

func mergeIndex(dims []int, keep []bool, kept, traced int) int {
	index, stride := 0, 1
	for s := len(dims) - 1; s >= 0; s-- {
		d := dims[s]
		digit := traced % d
		if keep[s] {
			digit = kept % d
			kept /= d
		} else {
			traced /= d
		}
		index += digit * stride
		stride *= d
	}
	return index
}

// PartialTrace sums rho over the removed subsystem in ascending order from zero, in rho units.
// InvalidInputError checks da, db and product<=MaxDim, finite rho of length product², keep, then out capacity kept².
func PartialTraceMulti[T Float](dims []int, keep []bool, rho []Complex[T], out []Complex[T]) (int, error) {
	n, e := checkDims(dims)
	if e != nil {
		return 0, e
	}
	if len(keep) != len(dims) {
		return 0, &InvalidInputError{"keep", "need one entry for each subsystem"}
	}
	if e := checkValues("rho", rho, n*n); e != nil {
		return 0, e
	}
	kept, all := 1, true
	for s, d := range dims {
		if keep[s] {
			kept *= d
		} else {
			all = false
		}
	}
	if e := checkRoom("out", len(out), kept*kept); e != nil {
		return 0, e
	}
	for a := range kept {
		for b := range kept {
			sum := rho[mergeIndex(dims, keep, a, 0)*n+mergeIndex(dims, keep, b, 0)]
			if !all {
				sum = ComplexZero[T]().Add(sum)
			}
			for c := 1; c < n/kept; c++ {
				sum = sum.Add(rho[mergeIndex(dims, keep, a, c)*n+mergeIndex(dims, keep, b, c)])
			}
			out[a*kept+b] = sum
		}
	}
	return kept, nil
}

// PermuteSubsystems writes P rho Pᵀ in rho units, output factor s from perm[s]; buffers must be disjoint.
// InvalidInputError checks positive dims with product<=MaxDim, complete perm, finite rho of length product², then out capacity product².
func PermuteSubsystems[T Float](dims []int, perm []int, rho []Complex[T], out []Complex[T]) error {
	n, e := checkDims(dims)
	if e != nil {
		return e
	}
	if !validPermutation(dims, perm) {
		return &InvalidInputError{"perm", "need a permutation of the subsystems"}
	}
	if e := firstError(checkValues("rho", rho, n*n), checkRoom("out", len(out), n*n)); e != nil {
		return e
	}
	for row := range n {
		from := permutationSource(dims, perm, row)
		for col := range n {
			out[row*n+col] = rho[from*n+permutationSource(dims, perm, col)]
		}
	}
	return nil
}

func validPermutation(dims, perm []int) bool {
	if len(perm) != len(dims) {
		return false
	}
	seen := make([]bool, len(dims))
	for _, p := range perm {
		if p < 0 || p >= len(dims) || seen[p] {
			return false
		}
		seen[p] = true
	}
	return true
}

func permutationSource(dims, perm []int, index int) int {
	from := 0
	for s := len(perm) - 1; s >= 0; s-- {
		p := perm[s]
		d := dims[p]
		digit := index % d
		index /= d
		stride := 1
		for _, v := range dims[p+1:] {
			stride *= v
		}
		from += digit * stride
	}
	return from
}
