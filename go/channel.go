package qinfo

func checkUnit[T Float](name string, p T) error {
	if !isFinite(p) || p < 0 || p > 1 {
		return &InvalidInputError{name, "must be finite and in [0, 1]"}
	}
	return nil
}

func checkKraus[T Float](d int, k []Complex[T]) error {
	if len(k) == 0 || len(k)%(d*d) != 0 {
		return &InvalidInputError{"kraus", "must contain a nonempty multiple of d*d entries"}
	}
	return checkValues("kraus", k, len(k))
}

func fourKraus[T Float](out []Complex[T], entries [16]T) (int, error) {
	if e := checkRoom("out", len(out), 16); e != nil {
		return 0, e
	}
	for i, v := range entries {
		out[i] = ComplexReal(v)
	}
	return 4, nil
}

// PauliChannelKraus writes sqrt(((1-px)-py)-pz) I, sqrt(px) X, sqrt(py) Y,
// sqrt(pz) Z, returning four dimensionless operators. InvalidInputError checks
// px, py, pz in [0,1], then nonnegative remainder (pz), then 16 entries in out.
func PauliChannelKraus[T Float](px T, py T, pz T, out []Complex[T]) (int, error) {
	for i, p := range [3]T{px, py, pz} {
		if e := checkUnit([3]string{"px", "py", "pz"}[i], p); e != nil {
			return 0, e
		}
	}
	rest := ((1 - px) - py) - pz
	if rest < 0 {
		return 0, &InvalidInputError{"pz", "px + py + pz must not be above 1"}
	}
	a, b, c, d := sqrt(rest), sqrt(px), sqrt(py), sqrt(pz)
	n, e := fourKraus(out, [16]T{0: a, 3: a, 5: b, 6: b, 12: d, 15: -d})
	if e != nil {
		return 0, e
	}
	out[9] = NewComplex(T(0), -c)
	out[10] = NewComplex(T(0), c)
	return n, nil
}

// GeneralizedAmplitudeDampingKraus writes four dimensionless Kraus operators
// sqrt(p) diag(1,sqrt(1-gamma)), sqrt(p*gamma)|0><1|,
// sqrt(1-p) diag(sqrt(1-gamma),1), sqrt((1-p)*gamma)|1><0|.
// InvalidInputError checks gamma, p in [0,1], then out capacity of 16.
func GeneralizedAmplitudeDampingKraus[T Float](gamma T, p T, out []Complex[T]) (int, error) {
	if e := checkUnit("gamma", gamma); e != nil {
		return 0, e
	}
	if e := checkUnit("p", p); e != nil {
		return 0, e
	}
	u, v := sqrt(p), sqrt(1-p)
	s, t := sqrt(1-gamma), sqrt(gamma)
	return fourKraus(out, [16]T{0: u, 3: T(u * s), 5: T(u * t), 8: T(v * s), 11: v, 14: T(v * t)})
}

// QubitChannelKraus writes dimensionless Kraus blocks: sqrt(1-p)I and sqrt(p)P
// for flips, the standard damping sets, or sqrt(1-3p/4)I and sqrt(p/4){X,Y,Z}.
// Damping uses diag(1,sqrt(1-p)) and sqrt(p)|0><1| (amplitude)
// or sqrt(p)|1><1| (phase). Returns two operators, four for depolarizing;
// the unused tail is preserved.
// InvalidInputError checks p in [0,1], out capacity 16, then a known channel.
func QubitChannelKraus[T Float](channel QubitChannel, p T, out []Complex[T]) (int, error) {
	if e := checkUnit("p", p); e != nil {
		return 0, e
	}
	if e := checkRoom("out", len(out), 16); e != nil {
		return 0, e
	}
	if channel < QubitChannelBitFlip || channel > QubitChannelPhaseDamping {
		return 0, &InvalidInputError{"channel", "must be a known qubit channel"}
	}
	n := 2
	if channel == QubitChannelDepolarizing {
		n = 4
	}
	clear(out[:4*n])
	a, b := sqrt(1-p), sqrt(p)
	switch channel {
	case QubitChannelBitFlip:
		out[0], out[3] = ComplexReal(a), ComplexReal(a)
		out[5], out[6] = ComplexReal(b), ComplexReal(b)
	case QubitChannelPhaseFlip:
		out[0], out[3] = ComplexReal(a), ComplexReal(a)
		out[4], out[7] = ComplexReal(b), ComplexReal(-b)
	case QubitChannelBitPhaseFlip:
		out[0], out[3] = ComplexReal(a), ComplexReal(a)
		out[5], out[6] = NewComplex(T(0), -b), NewComplex(T(0), b)

	case QubitChannelDepolarizing:
		c, q := sqrt(1-T(T(0.75)*p)), sqrt(T(T(0.25)*p))
		out[0], out[3] = ComplexReal(c), ComplexReal(c)
		out[5], out[6], out[12] = ComplexReal(q), ComplexReal(q), ComplexReal(q)
		out[9], out[10], out[15] = NewComplex(T(0), -q), NewComplex(T(0), q), ComplexReal(-q)
	case QubitChannelAmplitudeDamping, QubitChannelPhaseDamping:
		out[0], out[3] = ComplexOne[T](), ComplexReal(a)
		i := 7
		if channel == QubitChannelAmplitudeDamping {
			i = 5
		}
		out[i] = ComplexReal(b)
	}
	return n, nil
}

// ApplyKraus writes sum K rho K†, in rho's units, using work = K rho.
// InvalidInputError checks d in 1..MaxDim, nonempty complete finite kraus
// blocks, exactly d*d finite rho entries, then out and work capacities d*d.
// Hermiticity and completeness are unrestricted; buffers must be disjoint.
func ApplyKraus[T Float](d int, kraus []Complex[T], rho []Complex[T], out []Complex[T], work []Complex[T]) error {
	if e := checkDim("d", d); e != nil {
		return e
	}
	if e := checkKraus(d, kraus); e != nil {
		return e
	}
	if e := checkValues("rho", rho, d*d); e != nil {
		return e
	}
	if e := checkRoom("out", len(out), d*d); e != nil {
		return e
	}
	if e := checkRoom("work", len(work), d*d); e != nil {
		return e
	}
	clear(out[:d*d])
	for m := 0; m < len(kraus); m += d * d {
		applyKrausBlock(d, kraus[m:m+d*d], rho, out, work)
	}
	return nil
}

func applyKrausBlock[T Float](d int, k, rho, out, work []Complex[T]) {
	for at := range d * d {
		i, j := at/d, at%d
		sum := ComplexZero[T]()
		for l := range d {
			sum = sum.Add(k[i*d+l].Mul(rho[l*d+j]))
		}
		work[at] = sum
	}
	for at := range d * d {
		i, j := at/d, at%d
		sum := ComplexZero[T]()
		for l := range d {
			sum = sum.Add(work[i*d+l].Mul(k[j*d+l].Conj()))
		}
		out[at] = out[at].Add(sum)
	}
}

// Depolarize writes (1-p)rho + p Tr(rho)I/d, in rho's units.
// InvalidInputError checks d in 1..MaxDim, p in [0,1], exactly d*d finite rho
// entries, then out capacity d*d. The trace may be complex; no normalization.
func Depolarize[T Float](d int, p T, rho []Complex[T], out []Complex[T]) error {
	if e := checkDim("d", d); e != nil {
		return e
	}
	if e := checkUnit("p", p); e != nil {
		return e
	}
	if e := checkValues("rho", rho, d*d); e != nil {
		return e
	}
	if e := checkRoom("out", len(out), d*d); e != nil {
		return e
	}
	trace := ComplexZero[T]()
	for i := range d {
		trace = trace.Add(rho[i*d+i])
	}
	f := trace.Scale(p / T(d))
	for i := range d {
		for j := range d {
			v := rho[i*d+j].Scale(1 - p)
			if i == j {
				v = v.Add(f)
			}
			out[i*d+j] = v
		}
	}
	return nil
}

// ProcessFidelity returns dimensionless sum |Tr(target† K)|²/d².
// InvalidInputError checks d in 1..MaxDim, nonempty complete finite kraus
// blocks, then exactly d*d finite target entries; unitarity is unrestricted.
func ProcessFidelity[T Float](d int, kraus []Complex[T], target []Complex[T]) (T, error) {
	if e := checkDim("d", d); e != nil {
		return 0, e
	}
	if e := checkKraus(d, kraus); e != nil {
		return 0, e
	}
	if e := checkValues("target", target, d*d); e != nil {
		return 0, e
	}
	sum := T(0)
	for m := 0; m < len(kraus); m += d * d {
		trace := ComplexZero[T]()
		for at := range d * d {
			trace = trace.Add(target[at].Conj().Mul(kraus[m+at]))
		}
		sum += trace.NormSqr()
	}
	return sum / T(d*d), nil
}

// AverageGateFidelity returns dimensionless (d*ProcessFidelity+1)/(d+1).
// InvalidInputError uses the same checks and order as ProcessFidelity.
func AverageGateFidelity[T Float](d int, kraus []Complex[T], target []Complex[T]) (T, error) {
	pro, e := ProcessFidelity(d, kraus, target)
	if e != nil {
		return 0, e
	}
	return (T(T(d)*pro) + 1) / T(d+1), nil
}
