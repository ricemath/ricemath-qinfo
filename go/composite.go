package qinfo

import "slices"

// Kron writes (a⊗b)[i*db+k,j*db+l]=a[i,j]b[k,l], in product units.
//
// InvalidInputError checks da, finite a of length da², db and da*db<=MaxDim, finite b of length db², then out capacity (da*db)².
func Kron[T Float](da int, a []Complex[T], db int, b []Complex[T], out []Complex[T]) error {
	if e := firstError(checkDim("da", da), checkValues("a", a, da*da), checkDim("db", db), invalidUnless(da*db <= MaxDim, "db", "da * db must be at most MAX_DIM"), checkValues("b", b, db*db), checkRoom("out", len(out), da*db*da*db)); e != nil {
		return e
	}
	n := da * db
	for at := range n * n {
		row, col := at/n, at%n
		out[at] = a[(row/db)*da+col/db].Mul(b[(row%db)*db+col%db])
	}
	return nil
}

// PartialTrace writes Tr_B(rho)[i,j]=sum_k rho[i*db+k,j*db+k] when keeping A,
// or Tr_A(rho)[k,l]=sum_i rho[i*db+k,i*db+l] when keeping B, in rho units.
// Sums start at zero and add in ascending order.
//
// InvalidInputError checks da, db and product<=MaxDim, finite rho of length product², keep, then out capacity kept².
func PartialTrace[T Float](da int, db int, keep Subsystem, rho []Complex[T], out []Complex[T]) error {
	if e := firstError(checkDim("da", da), checkDim("db", db), invalidUnless(da*db <= MaxDim, "db", "da * db must be at most MAX_DIM"), checkValues("rho", rho, da*db*da*db), invalidUnless(keep == SubsystemA || keep == SubsystemB, "keep", "must be A or B")); e != nil {
		return e
	}
	_, e := PartialTraceMulti([]int{da, db}, []bool{keep == SubsystemA, keep == SubsystemB}, rho, out)
	return e
}

func checkDims(dims []int) (int, error) {
	n := 1
	for _, d := range dims {
		if d < 1 || d > MaxDim || n > MaxDim/d {
			return 0, &InvalidInputError{"dims", "must be in 1 ..= MAX_DIM"}
		}
		n *= d
	}
	return n, invalidUnless(len(dims) > 0, "dims", "must be in 1 ..= MAX_DIM")
}

func mergeIndex(dims []int, keep []bool, kept, traced int) int {
	index, stride := 0, 1
	for s := len(dims) - 1; s >= 0; s-- {
		d := dims[s]
		digit := &traced
		if keep[s] {
			digit = &kept
		}
		index += (*digit % d) * stride
		*digit /= d
		stride *= d
	}
	return index
}

// PartialTraceMulti writes out[a,b]=sum_c rho[merge(a,c),merge(b,c)] in rho units,
// where merge uses kept digits from a or b and traced digits from c, first factor
// most significant. It returns the kept dimension; keeping all copies signed zeros.
//
// InvalidInputError checks positive dims with product<=MaxDim, keep length, finite rho of length product², then out capacity kept².
func PartialTraceMulti[T Float](dims []int, keep []bool, rho []Complex[T], out []Complex[T]) (int, error) {
	n, e := checkDims(dims)
	if e != nil {
		return 0, e
	}
	if e := firstError(invalidUnless(len(keep) == len(dims), "keep", "need one entry for each subsystem"), checkValues("rho", rho, n*n)); e != nil {
		return 0, e
	}
	kept, all := 1, true
	for s, d := range dims {
		if keep[s] {
			kept *= d
		}
		all = all && keep[s]
	}
	if e := checkRoom("out", len(out), kept*kept); e != nil {
		return 0, e
	}
	if all {
		copy(out, rho)
		return kept, nil
	}
	for at := range kept * kept {
		sum := ComplexZero[T]()
		for c := range n / kept {
			sum = sum.Add(rho[mergeIndex(dims, keep, at/kept, c)*n+mergeIndex(dims, keep, at%kept, c)])
		}
		out[at] = sum
	}
	return kept, nil
}

// PermuteSubsystems writes P rho Pᵀ in rho units, output factor s from perm[s]; buffers must be disjoint.
//
// InvalidInputError checks positive dims with product<=MaxDim, complete perm, finite rho of length product², then out capacity product².
func PermuteSubsystems[T Float](dims []int, perm []int, rho []Complex[T], out []Complex[T]) error {
	n, e := checkDims(dims)
	if e := firstError(e, invalidUnless(validPermutation(dims, perm), "perm", "need a permutation of the subsystems"), checkValues("rho", rho, n*n), checkRoom("out", len(out), n*n)); e != nil {
		return e
	}
	source := make([]int, n)
	tail := n
	for _, p := range perm {
		tail /= dims[p]
		stride := 1
		for _, d := range dims[p+1:] {
			stride *= d
		}
		for j := range n {
			source[j] += (j / tail % dims[p]) * stride
		}
	}
	for at := range n * n {
		out[at] = rho[source[at/n]*n+source[at%n]]
	}
	return nil
}

func validPermutation(dims, perm []int) bool {
	for s := range dims {
		if !slices.Contains(perm, s) {
			return false
		}
	}
	return len(dims) == len(perm)
}
