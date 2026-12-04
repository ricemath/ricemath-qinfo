package qinfo

// DensityFromKet writes out[i*d+j]=ket[i]*conj(ket[j]), in squared amplitude units, without normalization.
// InvalidInputError checks d in 1..MaxDim, exactly d finite ket entries, then out capacity d²; tails are untouched.
func DensityFromKet[T Float](d int, ket []Complex[T], out []Complex[T]) error {
	if e := firstError(checkDim("d", d), checkValues("ket", ket, d), checkRoom("out", len(out), d*d)); e != nil {
		return e
	}
	for i := range d {
		for j := range d {
			out[i*d+j] = ket[i].Mul(ket[j].Conj())
		}
	}
	return nil
}

// Purity returns Tr(rho²)=sum_ij |rho_ij|² in squared rho units, reading the Hermitian lower triangle.
// InvalidInputError checks d in 1..MaxDim, then exactly d² finite Hermitian rho entries; trace and positivity are unchecked.
func Purity[T Float](d int, rho []Complex[T]) (T, error) {
	if e := checkSpectralInput("rho", d, rho); e != nil {
		return 0, e
	}
	s := T(0)
	for i := range d {
		for j := range d {
			s += hermAt(rho, d, i, j).NormSqr()
		}
	}
	return s, nil
}
