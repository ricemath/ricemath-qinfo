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

// Kron writes (a ⊗ b)[i*db+k,j*db+l] = a[i,j]b[k,l], in product units.
// InvalidInputError checks da, a length and finiteness, db (including
// da*db <= MaxDim), b length and finiteness, then out capacity (da*db)².
func Kron[T Float](da int, a []Complex[T], db int, b []Complex[T], out []Complex[T]) error {
	if e := checkDim("da", da); e != nil {
		return e
	}
	if e := checkValues("a", a, da*da); e != nil {
		return e
	}
	if e := checkDB(da, db); e != nil {
		return e
	}
	if e := checkValues("b", b, db*db); e != nil {
		return e
	}
	n := da * db
	if e := checkRoom("out", len(out), n*n); e != nil {
		return e
	}
	for i := range da {
		for k := range db {
			for j := range da {
				for l := range db {
					out[(i*db+k)*n+j*db+l] = a[i*da+j].Mul(b[k*db+l])
				}
			}
		}
	}
	return nil
}

// PartialTrace sums rho over the removed subsystem in ascending order, in
// rho's units; A is most significant and keep names the remaining subsystem.
// InvalidInputError checks da, db and product <= MaxDim, finite rho of length
// (da*db)², known keep, then out capacity equal to the kept dimension squared.
func PartialTrace[T Float](da int, db int, keep Subsystem, rho []Complex[T], out []Complex[T]) error {
	if e := checkDim("da", da); e != nil {
		return e
	}
	if e := checkDB(da, db); e != nil {
		return e
	}
	n := da * db
	if e := checkValues("rho", rho, n*n); e != nil {
		return e
	}
	if keep != SubsystemA && keep != SubsystemB {
		return &InvalidInputError{"keep", "must be A or B"}
	}
	kept, traced := da, db
	if keep == SubsystemB {
		kept, traced = db, da
	}
	if e := checkRoom("out", len(out), kept*kept); e != nil {
		return e
	}
	for i := range kept {
		for j := range kept {
			sum := ComplexZero[T]()
			for k := range traced {
				row, col := i*db+k, j*db+k
				if keep == SubsystemB {
					row, col = k*db+i, k*db+j
				}
				sum = sum.Add(rho[row*n+col])
			}
			out[i*kept+j] = sum
		}
	}
	return nil
}

func checkDims(dims []int) (int, error) {
	n := 1
	if len(dims) == 0 {
		n = 0
	}
	for _, d := range dims {
		if d <= 0 {
			return 0, &InvalidInputError{"dims", "must be in 1 ..= MAX_DIM"}
		}
		if n > MaxDim/d {
			n = MaxDim + 1
		} else {
			n *= d
		}
	}
	if e := checkDim("dims", n); e != nil {
		return 0, e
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

// PartialTraceMulti writes the partial trace over false keep flags, in rho's
// units, and returns the kept dimension. The first subsystem is most significant;
// sums ascend from zero, except keeping all copies the input including signed zero.
// InvalidInputError checks nonempty positive dims with product <= MaxDim,
// keep length, finite rho of length product², then out capacity kept².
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

// PermuteSubsystems writes P rho Pᵀ, in rho's units, with output subsystem s
// taken from input perm[s]. InvalidInputError checks nonempty positive dims
// with product <= MaxDim, perm as a complete permutation, finite rho of length
// product², then out capacity product². Input and output must be disjoint.
func PermuteSubsystems[T Float](dims []int, perm []int, rho []Complex[T], out []Complex[T]) error {
	n, e := checkDims(dims)
	if e != nil {
		return e
	}
	if !validPermutation(dims, perm) {
		return &InvalidInputError{"perm", "need a permutation of the subsystems"}
	}
	if e := checkValues("rho", rho, n*n); e != nil {
		return e
	}
	if e := checkRoom("out", len(out), n*n); e != nil {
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
	for s := range dims {
		found := false
		for _, p := range perm {
			if p == s {
				found = true
				break
			}
		}
		if !found {
			return false
		}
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
