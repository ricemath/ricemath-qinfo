package qinfo

import "testing"

// Given generated entropy rows, when APIs run, then O/X bounds and named errors hold in both precisions.
func TestConditionalEntropyMutualInformationEntropyReplay(t *testing.T) {
	entropyReplay[float64](t)
	entropyReplay[float32](t)
}

func entropyReplay[T Float](t *testing.T) {
	total := 0
	for group, path := range []string{replayPath[T](), dataPath[T]("bipartite_entropy")} {
		for _, name := range [][]string{{"shannon_entropy", "von_neumann_entropy", "renyi_entropy", "relative_entropy"}, {"conditional_entropy", "mutual_information"}}[group] {
			r := replay(t, path, name, func(_ string, i []int, a []T) ([]T, error) {
				var y T
				var e error
				w := zeros[T](3 * MaxDim * MaxDim)
				switch name {
				case "shannon_entropy":
					y, e = ShannonEntropy(a)
				case "von_neumann_entropy":
					y, e = VonNeumannEntropy(i[0], cm(a), w)
				case "renyi_entropy":
					y, e = RenyiEntropy(i[0], a[0], cm(a[1:]), w)
				case "relative_entropy":
					r, s := split(a, 2*i[0]*i[0])
					y, e = RelativeEntropy(i[0], cm(r), cm(s), w)
				case "conditional_entropy":
					y, e = ConditionalEntropy(i[0], i[1], cm(a), w[:i[2]])
				case "mutual_information":
					y, e = MutualInformation(i[0], i[1], cm(a), w[:i[2]])
				}
				return []T{y}, e
			})
			total += r.rows
		}
	}
	if total != 136 {
		t.Fatal(total)
	}
}

// Given pure and mixed states, when entropy runs, then extremal values and Renyi order hold.
func TestConditionalEntropyMutualInformationProperties(t *testing.T) {
	entropyProperties[float64](t)
	entropyProperties[float32](t)
}

func entropyProperties[T Float](t *testing.T) {
	for _, d := range []int{2, 3, 8} {
		pure, mixed, w := zeros[T](d*d), zeros[T](d*d), zeros[T](3*d*d)
		for i := range pure {
			pure[i] = ComplexReal(T(1) / T(d))
		}
		for i := range d {
			mixed[i*d+i] = ComplexReal(T(1) / T(d))
		}
		for _, rho := range [][]Complex[T]{pure, mixed} {
			want := T(0)
			if &rho[0] == &mixed[0] {
				want = log2(T(d))
			}
			h, e := VonNeumannEntropy(d, rho, w)
			mustOK(t, e)
			requireProperty(t, closeTo(h, want, 64), h, want)
			for _, alpha := range []T{.5, 1, 2, 4} {
				r, e := RenyiEntropy(d, alpha, rho, w)
				mustOK(t, e)
				requireProperty(t, closeTo(r, want, 64), r, want)
			}
		}
	}
	states := [][]Complex[T]{{{.75, 0}, {0, 0}, {0, 0}, {.25, 0}}, {{.5, 0}, {.25, 0}, {.25, 0}, {.5, 0}}, {{.5, 0}, {0, 0}, {0, 0}, {.5, 0}}}
	w := zeros[T](12)
	for i, rho := range states {
		previous := T(10)
		for _, alpha := range []T{.5, 1, 2, 4} {
			r, e := RenyiEntropy(2, alpha, rho, w)
			mustOK(t, e)
			requireProperty(t, r <= previous+64*epsilon[T](), "Renyi monotonicity")
			previous = r
		}
		r, e := RenyiEntropy(2, T(1), rho, w)
		mustOK(t, e)
		h, e := VonNeumannEntropy(2, rho, w)
		mustOK(t, e)
		requireProperty(t, closeTo(r, h, 0), "alpha one")
		r, e = RelativeEntropy(2, rho, rho, w)
		mustOK(t, e)
		requireProperty(t, closeTo(r, T(0), 64), "relative self")
		r, e = RelativeEntropy(2, rho, states[(i+1)%3], w)
		mustOK(t, e)
		requireProperty(t, r >= -64*epsilon[T](), "relative nonnegative")
	}
	rho, work := zeros[T](16), zeros[T](49)
	for _, i := range []int{0, 3, 12, 15} {
		rho[i] = ComplexReal(T(.5))
	}
	work[48] = ComplexOne[T]()
	h, e := ConditionalEntropy(2, 2, rho, work)
	mustOK(t, e)
	m, e := MutualInformation(2, 2, rho, work)
	mustOK(t, e)
	requireProperty(t, closeTo(h, T(-1), 64) && closeTo(m, T(2), 64), "Bell entropies")
	requireProperty(t, closeTo(work[48].Re, T(1), 0), "scratch tail")
	clear(rho)
	for _, i := range []int{0, 5, 10, 15} {
		rho[i] = ComplexReal(T(.25))
	}
	m, e = MutualInformation(2, 2, rho, work)
	mustOK(t, e)
	requireProperty(t, closeTo(m, T(0), 64), "product mutual information")
}

// Given identical two-level states, when entropy runs at both precisions, then the results agree.
func TestConditionalEntropyPrecisionAgreement(t *testing.T) {
	states := [][]Complex[float64]{{{.75, 0}, {0, 0}, {0, 0}, {.25, 0}}, {{.5, 0}, {.25, 0}, {.25, 0}, {.5, 0}}, {{.5, 0}, {0, 0}, {0, 0}, {.5, 0}}}
	for i, rho := range states {
		r32, s32 := zeros[float32](4), zeros[float32](4)
		for j, z := range rho {
			r32[j] = NewComplex(float32(z.Re), float32(z.Im))
		}
		for j, z := range states[(i+1)%3] {
			s32[j] = NewComplex(float32(z.Re), float32(z.Im))
		}
		for _, alpha := range []float64{0, .5, 1, 2, 4, 8} {
			var x float64
			var y float32
			var e64, e32 error
			switch alpha {
			case 0:
				x, e64 = ShannonEntropy([]float64{rho[0].Re, rho[3].Re})
				y, e32 = ShannonEntropy([]float32{r32[0].Re, r32[3].Re})
			case 8:
				x, e64 = RelativeEntropy(2, rho, states[(i+1)%3], zeros[float64](12))
				y, e32 = RelativeEntropy(2, r32, s32, zeros[float32](12))
			default:
				x, e64 = RenyiEntropy(2, alpha, rho, zeros[float64](4))
				y, e32 = RenyiEntropy(2, float32(alpha), r32, zeros[float32](4))
			}
			mustOK(t, e64)
			mustOK(t, e32)
			requireProperty(t, closeTo(y, float32(x), 256), x, y)
		}
	}
}
