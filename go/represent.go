package qinfo

func representDim(d int) (int, error) {
	if d < 1 || d > MaxDim/d {
		return 0, &InvalidInputError{"d", "must be at least 1 and d * d must be at most MAX_DIM"}
	}
	return d * d, nil
}

// SuperoperatorFromChoi reshuffles J to column-stacking S with S[(j*d+i)*D+l*d+k]=J[(k*d+i)*D+l*d+j], D=d², in input units.
// InvalidInputError checks d>=1 and d²<=MaxDim, exactly d⁴ finite choi entries, then out capacity d⁴. Tails are untouched; buffers must be disjoint.
func SuperoperatorFromChoi[T Float](d int, choi []Complex[T], out []Complex[T]) error {
	block, e := representDim(d)
	if e != nil {
		return e
	}
	if e = firstError(checkValues("choi", choi, block*block), checkRoom("out", len(out), block*block)); e != nil {
		return e
	}
	for row := range block {
		for col := range block {
			out[row*block+col] = choi[(col%d*d+row%d)*block+col/d*d+row/d]
		}
	}
	return nil
}

// ChoiFromSuperoperator applies the inverse column-stacking reshuffle J[(i*d+k)*D+j*d+l]=S[(l*d+k)*D+j*d+i], in input units.
// InvalidInputError checks d>=1 and d²<=MaxDim, exactly d⁴ finite superop entries, then out capacity d⁴. Tails are untouched; buffers must be disjoint.
func ChoiFromSuperoperator[T Float](d int, superop []Complex[T], out []Complex[T]) error {
	block, e := representDim(d)
	if e != nil {
		return e
	}
	if e = checkValues("superop", superop, block*block); e != nil {
		return e
	}
	return SuperoperatorFromChoi(d, superop, out)
}

func choiDefect[T Float](d int, choi []Complex[T], unital bool) (T, error) {
	block, e := representDim(d)
	if e != nil {
		return 0, e
	}
	if e = checkValues("choi", choi, block*block); e != nil {
		return 0, e
	}
	defect := T(0)
	for i := range d {
		for j := range d {
			sum := ComplexZero[T]()
			for k := range d {
				at := (i*d+k)*block + j*d + k
				if unital {
					at = (k*d+i)*block + k*d + j
				}
				sum = sum.Add(choi[at])
			}
			if i == j {
				sum = sum.Sub(ComplexOne[T]())
			}
			defect = fmax(defect, sum.Abs())
		}
	}
	return defect, nil
}

// TracePreservingDefect returns max_ij |sum_k J[(i*d+k)*d²+j*d+k]-delta_ij|, dimensionless.
// InvalidInputError checks d>=1 and d²<=MaxDim, then exactly d⁴ finite choi entries; positivity and Hermiticity are unchecked.
func TracePreservingDefect[T Float](d int, choi []Complex[T]) (T, error) {
	return choiDefect(d, choi, false)
}

// UnitalDefect returns max_ij |sum_k J[(k*d+i)*d²+k*d+j]-delta_ij|, dimensionless.
// InvalidInputError checks d>=1 and d²<=MaxDim, then exactly d⁴ finite choi entries; positivity and Hermiticity are unchecked.
func UnitalDefect[T Float](d int, choi []Complex[T]) (T, error) { return choiDefect(d, choi, true) }

func prepareRepresentation[T Float](d int, kraus, out []Complex[T]) (int, error) {
	block, e := representDim(d)
	if e != nil {
		return 0, e
	}
	if e = firstError(checkKraus(d, kraus), checkRoom("out", len(out), block*block)); e != nil {
		return 0, e
	}
	clear(out[:block*block])
	return block, nil
}

// ChoiFromKraus writes J[(i*d+k)*D+j*d+l]=sum_m K_m[k*d+i]*conj(K_m[l*d+j]), D=d², dimensionless with trace d for TP channels.
// InvalidInputError checks d>=1 and d²<=MaxDim, nonempty finite d² Kraus blocks, then out capacity d⁴. Tails are untouched.
func ChoiFromKraus[T Float](d int, kraus []Complex[T], out []Complex[T]) error {
	block, e := prepareRepresentation(d, kraus, out)
	if e != nil {
		return e
	}
	for m := 0; m < len(kraus); m += block {
		for i := range d {
			for k := range d {
				for j := range d {
					for l := range d {
						at := (i*d+k)*block + j*d + l
						out[at] = out[at].Add(kraus[m+k*d+i].Mul(kraus[m+l*d+j].Conj()))
					}
				}
			}
		}
	}
	return nil
}

// SuperoperatorFromKraus writes S[(j*d+i)*D+l*d+k]=sum_m conj(K_m[j*d+l])*K_m[i*d+k], D=d², dimensionless.
// InvalidInputError checks d>=1 and d²<=MaxDim, nonempty finite d² Kraus blocks, then out capacity d⁴. Tails are untouched.
func SuperoperatorFromKraus[T Float](d int, kraus []Complex[T], out []Complex[T]) error {
	block, e := prepareRepresentation(d, kraus, out)
	if e != nil {
		return e
	}
	for m := 0; m < len(kraus); m += block {
		for j := range d {
			for i := range d {
				for l := range d {
					for k := range d {
						at := (j*d+i)*block + l*d + k
						out[at] = out[at].Add(kraus[m+j*d+l].Conj().Mul(kraus[m+i*d+k]))
					}
				}
			}
		}
	}
	return nil
}

func representPauli[T Float](n, index, k int) (Complex[T], int) {
	phi, pi := ComplexOne[T](), k
	for q := range n {
		shift := n - 1 - q
		digit := (index >> (2 * shift)) & 3
		bit := (k >> shift) & 1
		if digit == 1 || digit == 2 {
			pi ^= 1 << shift
		}
		z := ComplexOne[T]()
		if digit == 2 {
			z = NewComplex(T(0), T(1))
			if bit != 0 {
				z = z.Neg()
			}
		} else if digit == 3 && bit == 1 {
			z = ComplexReal(T(-1))
		}
		phi = phi.Mul(z)
	}
	return phi, pi
}

func ptmColumn[T Float](n, b, d int, kraus []Complex[T], out []T, work []Complex[T]) {
	block := d * d
	pauli, prod, image := work[:block], work[block:2*block], work[2*block:3*block]
	for row := range d {
		for col := range d {
			z := ComplexOne[T]()
			for q := range n {
				shift := n - 1 - q
				digit := Pauli((b >> (2 * shift)) & 3)
				bit, phase := pauliAct[T](digit, (col>>shift)&1)
				if bit != (row>>shift)&1 {
					phase = ComplexZero[T]()
				}
				z = z.Mul(phase)
			}
			pauli[row*d+col] = z
		}
	}
	// ApplyKraus uses the same ascending products and sums as the Rust PTM helper.
	_ = ApplyKraus(d, kraus, pauli, image, prod)
	for a := range block {
		sum := ComplexZero[T]()
		for k := range d {
			phi, pi := representPauli[T](n, a, k)
			sum = sum.Add(phi.Mul(image[k*d+pi]))
		}
		out[a*block+b] = sum.Re / T(d)
	}
}

// PtmFromKraus writes R[a,b]=Re Tr(P_a E(P_b))/d, d=2^nQubits, dimensionless in I,X,Y,Z base-4 order.
// InvalidInputError checks n_qubits in 1..3, nonempty finite d² Kraus blocks, out capacity d⁴, then work capacity 3d². Tails are untouched.
func PtmFromKraus[T Float](nQubits int, kraus []Complex[T], out []T, work []Complex[T]) error {
	if nQubits < 1 || nQubits > 3 {
		return &InvalidInputError{"n_qubits", "must be in 1 ..= 3"}
	}
	d := 1 << nQubits
	block := d * d
	if e := firstError(checkKraus(d, kraus), checkRoom("out", len(out), block*block), checkRoom("work", len(work), 3*block)); e != nil {
		return e
	}
	for b := range block {
		ptmColumn(nQubits, b, d, kraus, out, work)
	}
	return nil
}

// KrausFromChoi writes sqrt(lambda)*unvec(v) in descending eigenvalue order, returning rank; units are square-root Choi units.
// InvalidInputError checks d>=1 and d²<=MaxDim, finite Hermitian choi, out capacity d⁴, work capacity 2d⁴, then positivity at cutoff 8d² eps max|lambda|. NoValueError means no convergence. Tails are untouched.
func KrausFromChoi[T Float](d int, choi []Complex[T], out, work []Complex[T]) (int, error) {
	block, e := representDim(d)
	if e != nil {
		return 0, e
	}
	wide := block * block
	if e = firstError(checkHermitian("choi", block, choi), checkRoom("out", len(out), wide), checkRoom("work", len(work), 2*wide)); e != nil {
		return 0, e
	}
	var buf [MaxDim]T
	values := buf[:block]
	vectors := work[wide : 2*wide]
	if e = eigenLower(block, choi, values, vectors, work[:wide]); e != nil {
		return 0, e
	}
	top := T(0)
	for _, x := range values {
		top = fmax(top, abs(x))
	}
	limit := cutoff(block, top)
	for _, x := range values {
		if x < -limit {
			return 0, &InvalidInputError{"choi", "is not completely positive"}
		}
	}
	count := 0
	for column := block - 1; column >= 0; column-- {
		if values[column] > limit {
			scale := sqrt(values[column])
			for i := range d {
				for r := range d {
					out[count*block+r*d+i] = vectors[(i*d+r)*block+column].Scale(scale)
				}
			}
			count++
		}
	}
	return count, nil
}

func dilationKraus[T Float](d int, kraus []Complex[T]) (int, error) {
	if e := checkKraus(d, kraus); e != nil {
		return 0, e
	}
	n := len(kraus) / (d * d)
	if e := checkDim("kraus", d*n); e != nil {
		return 0, e
	}
	return n, nil
}

// StinespringFromKraus writes V[(i*n+m)*d+j]=K_m[i*d+j], returning n, in Kraus units.
// InvalidInputError checks d in 1..MaxDim, nonempty finite d² Kraus blocks with d*n<=MaxDim, then out capacity len(kraus). Tails are untouched.
func StinespringFromKraus[T Float](d int, kraus []Complex[T], out []Complex[T]) (int, error) {
	n, e := dilationKraus(d, kraus)
	if e != nil {
		return 0, e
	}
	if e = checkRoom("out", len(out), len(kraus)); e != nil {
		return 0, e
	}
	for at, z := range kraus {
		m, ij := at/(d*d), at%(d*d)
		out[(ij/d*n+m)*d+ij%d] = z
	}
	return n, nil
}

// KrausFromStinespring writes K_m[i*d+j]=V[(i*n+m)*d+j] in dilation units; no isometry check is made.
// InvalidInputError checks d in 1..MaxDim, positive n with d*n<=MaxDim, exactly n*d² finite v entries, then out capacity len(v). Tails are untouched.
func KrausFromStinespring[T Float](d, n int, v []Complex[T], out []Complex[T]) error {
	if e := checkDim("d", d); e != nil {
		return e
	}
	if n < 1 || n > MaxDim/d {
		return &InvalidInputError{"n", "must be in 1 ..= MAX_DIM"}
	}
	if e := firstError(checkValues("v", v, n*d*d), checkRoom("out", len(out), len(v))); e != nil {
		return e
	}
	for at := range v {
		m, ij := at/(d*d), at%(d*d)
		out[at] = v[(ij/d*n+m)*d+ij%d]
	}
	return nil
}

// ComplementaryChannel writes out[m*n+l]=Tr(K_m rho K_l†), returning n, in rho times squared Kraus units.
// InvalidInputError checks d, finite nonempty Kraus blocks with d*n<=MaxDim, exactly d² finite rho entries, out capacity n², then work capacity len(kraus). Tails are untouched.
func ComplementaryChannel[T Float](d int, kraus, rho, out, work []Complex[T]) (int, error) {
	n, e := dilationKraus(d, kraus)
	if e != nil {
		return 0, e
	}
	if e = firstError(checkValues("rho", rho, d*d), checkRoom("out", len(out), n*n), checkRoom("work", len(work), len(kraus))); e != nil {
		return 0, e
	}
	for m := range n {
		for i := range d {
			for j := range d {
				sum := ComplexZero[T]()
				for k := range d {
					sum = sum.Add(kraus[m*d*d+i*d+k].Mul(rho[k*d+j]))
				}
				work[m*d*d+i*d+j] = sum
			}
		}
		for l := range n {
			sum := ComplexZero[T]()
			for ij := range d * d {
				sum = sum.Add(work[m*d*d+ij].Mul(kraus[l*d*d+ij].Conj()))
			}
			out[m*n+l] = sum
		}
	}
	return n, nil
}
