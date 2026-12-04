package qinfo

func checkUnit[T Float](name string, p T) error {
	return invalidUnless(isFinite(p) && p >= 0 && p <= 1, name, "must be finite and in [0, 1]")
}

func checkKraus[T Float](d int, k []Complex[T]) error {
	if e := checkDim("d", d); e != nil {
		return e
	}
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

// PauliChannelKraus writes sqrt(((1-px)-py)-pz)I, sqrt(px)X, sqrt(py)Y, sqrt(pz)Z (unitless).
// InvalidInputError checks px, py, pz in [0,1], remainder (pz), then out capacity 16.
func PauliChannelKraus[T Float](px T, py T, pz T, out []Complex[T]) (int, error) {
	rest := ((1 - px) - py) - pz
	if e := firstError(checkUnit("px", px), checkUnit("py", py), checkUnit("pz", pz), invalidUnless(rest >= 0, "pz", "px + py + pz must not be above 1")); e != nil {
		return 0, e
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

// GeneralizedAmplitudeDampingKraus writes sqrt(p){diag(1,s),t|0><1|}, sqrt(1-p){diag(s,1),t|1><0|}, s=sqrt(1-gamma), t=sqrt(gamma) (unitless).
// InvalidInputError checks gamma, p in [0,1], then out capacity 16.
func GeneralizedAmplitudeDampingKraus[T Float](gamma T, p T, out []Complex[T]) (int, error) {
	if e := firstError(checkUnit("gamma", gamma), checkUnit("p", p)); e != nil {
		return 0, e
	}
	u, v := sqrt(p), sqrt(1-p)
	s, t := sqrt(1-gamma), sqrt(gamma)
	return fourKraus(out, [16]T{0: u, 3: T(u * s), 5: T(u * t), 8: T(v * s), 11: v, 14: T(v * t)})
}

// QubitChannelKraus writes sqrt(1-p)I,sqrt(p)P for flips; diag(1,sqrt(1-p)),sqrt(p)|0><1| or sqrt(p)|1><1| for damping; sqrt(1-3p/4)I,sqrt(p/4){X,Y,Z} otherwise (unitless).
// InvalidInputError checks p in [0,1], out capacity 16, then channel; returns 2 blocks (4 for depolarizing), preserving the tail.
func QubitChannelKraus[T Float](channel QubitChannel, p T, out []Complex[T]) (int, error) {
	if e := firstError(checkUnit("p", p), checkRoom("out", len(out), 16), invalidUnless(channel >= QubitChannelBitFlip && channel <= QubitChannelPhaseDamping, "channel", "must be a known qubit channel")); e != nil {
		return 0, e
	}
	n := 2
	if channel == QubitChannelDepolarizing {
		n = 4
	}
	clear(out[:4*n])
	a, b := sqrt(1-p), sqrt(p)
	switch channel {
	case QubitChannelBitFlip, QubitChannelPhaseFlip, QubitChannelBitPhaseFlip:
		out[0], out[3] = ComplexReal(a), ComplexReal(a)
		i, j, x, y := 5, 6, ComplexReal(b), ComplexReal(b)
		if channel == QubitChannelPhaseFlip {
			i, j, y = 4, 7, ComplexReal(-b)
		}
		if channel == QubitChannelBitPhaseFlip {
			x, y = NewComplex(T(0), -b), NewComplex(T(0), b)
		}
		out[i], out[j] = x, y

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

// ApplyKraus writes sum K rho K† via work=K rho, in rho units; buffers must be disjoint.
// InvalidInputError checks d, nonempty finite Kraus blocks, finite rho of length d², then out/work capacities d².
func ApplyKraus[T Float](d int, kraus []Complex[T], rho []Complex[T], out []Complex[T], work []Complex[T]) error {
	if e := firstError(checkKraus(d, kraus), checkValues("rho", rho, d*d), checkRoom("out", len(out), d*d), checkRoom("work", len(work), d*d)); e != nil {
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

// Depolarize writes (1-p)rho+p Tr(rho)I/d in rho units, without normalization.
// InvalidInputError checks d, p in [0,1], finite rho of length d², then out capacity d².
func Depolarize[T Float](d int, p T, rho []Complex[T], out []Complex[T]) error {
	if e := firstError(checkDim("d", d), checkUnit("p", p), checkValues("rho", rho, d*d), checkRoom("out", len(out), d*d)); e != nil {
		return e
	}
	trace := ComplexZero[T]()
	for i := range d {
		trace = trace.Add(rho[i*d+i])
	}
	f := trace.Scale(p / T(d))
	for at := range d * d {
		out[at] = rho[at].Scale(1 - p)
		if at/d == at%d {
			out[at] = out[at].Add(f)
		}
	}
	return nil
}

// ProcessFidelity returns sum |Tr(target† K)|²/d² (unitless).
// InvalidInputError checks d, nonempty finite Kraus blocks, then finite target of length d².
func ProcessFidelity[T Float](d int, kraus []Complex[T], target []Complex[T]) (T, error) {
	if e := firstError(checkKraus(d, kraus), checkValues("target", target, d*d)); e != nil {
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

// AverageGateFidelity returns (d*ProcessFidelity+1)/(d+1) (unitless).
// InvalidInputError checks the same inputs in the same order as ProcessFidelity.
func AverageGateFidelity[T Float](d int, kraus []Complex[T], target []Complex[T]) (T, error) {
	pro, e := ProcessFidelity(d, kraus, target)
	if e != nil {
		return 0, e
	}
	return (T(T(d)*pro) + 1) / T(d+1), nil
}

// Pure validators run left to right; preserve the first invalid argument.
func firstError(errs ...error) error {
	for _, e := range errs {
		if e != nil {
			return e
		}
	}
	return nil
}

func invalidUnless(ok bool, name, reason string) error {
	if !ok {
		return &InvalidInputError{name, reason}
	}
	return nil
}
