package qinfo

import (
	"math"
	"slices"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-qinfo-rust/go/internal/fixture"
)

// Given generated inputs, when both types run, then O/X bounds, named errors and Choi tails hold.
func TestChoiFromKrausChoiFromSuperoperatorKrausFromChoiKrausFromStinespringComplementaryChannelPtmFromKrausDensityFromKetPurityReplay(t *testing.T) {
	representationReplay[float64](t)
	representationReplay[float32](t)
}

func representationReplay[T Float](t *testing.T) {
	for path, want := range map[string]int{replayPath[T](): 67, dataPath[T]("choi_superop"): 114, dataPath[T]("stinespring"): 23} {
		table, e := fixture.Read(path)
		mustOK(t, e)
		r := report{}
		for _, row := range table.Rows {
			name := row[table.Col("function")]
			if !slices.Contains(strings.Split("|choi_from_kraus|superoperator_from_kraus|ptm_from_kraus|kraus_from_choi|superoperator_from_choi|choi_from_superoperator|trace_preserving_defect|unital_defect|stinespring_from_kraus|kraus_from_stinespring|complementary_channel|density_from_ket|purity|", "|"), name) {
				continue
			}
			i := make([]int, 0, 6)
			for _, field := range strings.Split(row[table.Col("ints")], ";") {
				n, err := strconv.ParseUint(field, 10, 64)
				mustOK(t, err)
				i = append(i, int(min(n, uint64(^uint(0)>>1))))
			}
			y, err := representationCase(t, name, i, cm(args[T](row[table.Col("args")])))
			r.rows++
			if expected := row[table.Col("error")]; expected != "-" {
				r.errorRows++
				requireProperty(t, matchesError(expected, err), name, i, err)
				continue
			}
			mustOK(t, err)
			o, x := nums(row[table.Col("o")]), nums(row[table.Col("x")])
			unit := eps[T]() * num(row[table.Col("scale")])
			bound := num(row[table.Col("k")]) * unit
			diff := maxDiff(widen(y), o)
			r.worst = math.Max(r.worst, diff/unit)
			r.xRows++
			requireProperty(t, within(diff, bound) && routeXWithin(widen(y), x, o, bound, strings.Contains(path, "choi_superop")), name, i, diff, bound)
		}
		requireProperty(t, r.rows == want, path, r)
		t.Logf("%s: %+v", path, r)
	}
}

func representationCase[T Float](t *testing.T, name string, i []int, a []Complex[T]) ([]T, error) {
	d := i[0]
	out, work := representationBuffers[T](name, i)
	var e error
	switch name {
	case "density_from_ket":
		return matrixResult(out, DensityFromKet(d, a, out))
	case "purity":
		return scalarResult(Purity(d, a))
	case "trace_preserving_defect":
		return scalarResult(TracePreservingDefect(d, a))
	case "unital_defect":
		return scalarResult(UnitalDefect(d, a))
	case "choi_from_kraus":
		e = ChoiFromKraus(d, a, out)
	case "superoperator_from_kraus":
		e = SuperoperatorFromKraus(d, a, out)
	case "ptm_from_kraus":
		r := make([]T, len(out))
		return r, PtmFromKraus(i[0], a, r, work)
	case "kraus_from_choi":
		n, err := KrausFromChoi(d, a, out, work)
		if err != nil {
			return nil, err
		}
		return choiOf(d, out, n), nil
	case "superoperator_from_choi", "choi_from_superoperator":
		return reshuffleCase(t, name, d, a, out)
	case "stinespring_from_kraus", "complementary_channel":
		var n int
		if name == "stinespring_from_kraus" {
			n, e = StinespringFromKraus(d, a, out)
		} else {
			k, rho := split(a, i[2])
			n, e = ComplementaryChannel(d, k, rho, out, work)
		}
		if e == nil {
			requireProperty(t, n == i[1], name, i, n)
		}
	case "kraus_from_stinespring":
		e = KrausFromStinespring(d, i[1], a, out)
	}
	return flat(out), e
}

// Given identity, X and reset channels, when Choi is diagonalized, then rebuilding preserves Choi and its trace.
func TestChoiFromKrausKrausFromChoiRouteP(t *testing.T) {
	representationProperties[float64](t)
	representationProperties[float32](t)
}

func representationOperators[T Float]() [][]Complex[T] {
	return [][]Complex[T]{cm([]T{1, 0, 0, 0, 0, 0, 1, 0}), cm([]T{0, 0, 1, 0, 1, 0, 0, 0}), cm([]T{1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0})}
}

func representationProperties[T Float](t *testing.T) {
	for _, k := range representationOperators[T]() {
		j, back, ops, work := zeros[T](16), zeros[T](16), zeros[T](16), zeros[T](32)
		mustOK(t, ChoiFromKraus(2, k, j))
		n, err := KrausFromChoi(2, j, ops, work)
		mustOK(t, err)
		mustOK(t, ChoiFromKraus(2, ops[:n*4], back))
		requireProperty(t, within(maxDiff(widen(flat(j)), widen(flat(back))), 64*eps[T]()), n)
		trace := T(0)
		for i := range 4 {
			trace += j[i*4+i].Re
		}
		requireProperty(t, closeTo(trace, T(2), 64), trace)
	}
	cnot := zeros[T](16)
	for _, i := range []int{0, 5, 11, 14} {
		cnot[i] = ComplexOne[T]()
	}
	ops := representationOperators[T]()
	for i, k := range append(append([][]Complex[T]{}, ops[:2]...), cnot) {
		n := 1
		if i == 2 {
			n = 2
		}
		m := 1 << (2 * n)
		out := make([]T, m*m)
		mustOK(t, PtmFromKraus(n, k, out, zeros[T](3*m)))
		requireProperty(t, closeTo(out[0], T(1), 64), out[0])
		for a := range m {
			for b := range m {
				sum, want := T(0), T(0)
				if a == b {
					want = 1
				}
				for j := range m {
					sum = T(sum + T(out[a*m+j]*out[b*m+j]))
				}
				requireProperty(t, closeTo(sum, want, 64), n, a, b, sum)
			}
		}
	}
	requireProperty(t, matchesError("InvalidInput:n_qubits", PtmFromKraus[T](4, nil, nil, nil)), "n_qubits")
}

// Given identity Kraus operators, when their superoperator is built, then every component matches identity bits.
func TestSuperoperatorFromKrausIdentityByBits(t *testing.T) {
	superoperatorIdentity[float64](t)
	superoperatorIdentity[float32](t)
}

func complexBits[T Float](z Complex[T]) [2]uint64 {
	return [2]uint64{math.Float64bits(float64(z.Re)), math.Float64bits(float64(z.Im))}
}

func superoperatorIdentity[T Float](t *testing.T) {
	out := zeros[T](16)
	mustOK(t, SuperoperatorFromKraus(2, representationOperators[T]()[0], out))
	for i, z := range out {
		want := ComplexZero[T]()
		if i%5 == 0 {
			want = ComplexOne[T]()
		}
		requireProperty(t, complexBits(z) == complexBits(want), i, z)
	}
}

// Given a complex Kraus operator, when both precisions run all four representations, then they agree within f32 bounds.
func TestChoiFromKrausF32AgreesWithF64(t *testing.T) {
	wide, narrow := representationPack[float64](t), representationPack[float32](t)
	requireProperty(t, len(wide) == len(narrow), len(wide), len(narrow))
	for i, v := range narrow {
		requireProperty(t, within(math.Abs(v-wide[i]), 256*eps[float32]()*math.Max(1, math.Abs(wide[i]))), i, v, wide[i])
	}
}

func representationPack[T Float](t *testing.T) []float64 {
	k := cm([]T{0.3, -0.1, 0.2, 0, -0.4, 0, 0.5, 0.25})
	j, s, ops, back := zeros[T](16), zeros[T](16), zeros[T](16), zeros[T](16)
	r := make([]T, 16)
	mustOK(t, ChoiFromKraus(2, k, j))
	mustOK(t, SuperoperatorFromKraus(2, k, s))
	mustOK(t, PtmFromKraus(1, k, r, zeros[T](12)))
	n, err := KrausFromChoi(2, j, ops, zeros[T](32))
	mustOK(t, err)
	mustOK(t, ChoiFromKraus(2, ops[:n*4], back))
	y := append(flat(j), flat(s)...)
	y = append(y, r...)
	y = append(y, flat(back)...)
	return widen(y)
}

// Given arbitrary matrices and Kraus operators through d=8, when reshuffled, then copies round-trip by bits and defects match channel properties.
func TestChoiFromSuperoperatorOracleRouteP(t *testing.T) {
	reshuffleProperties[float64](t)
	reshuffleProperties[float32](t)
}

func reshuffleProperties[T Float](t *testing.T) {
	for _, d := range []int{1, 2, 3, 4, 8} {
		for trial := range 2 {
			k := zeros[T](d * d)
			for i := range d {
				k[i*d+(i+1)%d] = NewComplex(T(0), T(1))
			}
			if trial == 1 {
				k = zeros[T](3 * d * d)
				for i := range k {
					k[i] = NewComplex(T(i%7)/8, -T(i%11)/16)
				}
			}
			j, s, back := zeros[T](d*d*d*d), zeros[T](d*d*d*d), zeros[T](d*d*d*d)
			mustOK(t, ChoiFromKraus(d, k, j))
			mustOK(t, SuperoperatorFromChoi(d, j, s))
			mustOK(t, SuperoperatorFromKraus(d, k, back))
			for i, z := range s {
				requireProperty(t, closeTo(z.Re, back[i].Re, 2) && closeTo(z.Im, back[i].Im, 2), d, trial, i)
			}
			for _, f := range []func(int, []Complex[T]) (T, error){TracePreservingDefect[T], UnitalDefect[T]} {
				defect, err := f(d, j)
				mustOK(t, err)
				requireProperty(t, defect >= 0 && (trial == 1 || closeTo(defect, T(0), 32)), d, trial, defect)
			}
			for i := range j {
				j[i] = NewComplex(T(i), -T(i+1))
			}
			j[0].Re = T(math.Copysign(0, -1))
			_, err := TracePreservingDefect(d, j)
			mustOK(t, err)
			_, err = UnitalDefect(d, j)
			mustOK(t, err)
			mustOK(t, SuperoperatorFromChoi(d, j, s))
			mustOK(t, ChoiFromSuperoperator(d, s, back))
			for i, z := range j {
				requireProperty(t, complexBits(z) == complexBits(back[i]), d, i)
			}
			mustOK(t, SuperoperatorFromChoi(d, back, j))
			for i, z := range j {
				requireProperty(t, complexBits(z) == complexBits(s[i]), d, i)
			}
		}
	}
}

// Given damping and depolarizing channels, when dilated, then isometry, exact Kraus recovery, complementary trace and tails hold.
func TestKrausFromStinespringComplementaryChannelProperties(t *testing.T) {
	stinespringProperties[float64](t)
	stinespringProperties[float32](t)
}

func stinespringProperties[T Float](t *testing.T) {
	for _, channel := range []QubitChannel{QubitChannelAmplitudeDamping, QubitChannelDepolarizing} {
		k := zeros[T](16)
		n, err := QubitChannelKraus(channel, T(0.3), k)
		mustOK(t, err)
		k = k[:n*4]
		sentinel := NewComplex(T(17), T(-19))
		v, back := zeros[T](n*4+1), zeros[T](n*4)
		v[n*4] = sentinel
		count, err := StinespringFromKraus(2, k, v)
		mustOK(t, err)
		requireProperty(t, count == n && v[n*4] == sentinel, channel, count)
		mustOK(t, KrausFromStinespring(2, n, v[:n*4], back))
		for i, z := range k {
			requireProperty(t, complexBits(z) == complexBits(back[i]), channel, i)
		}
		for i := range 2 {
			for j := range 2 {
				sum, want := ComplexZero[T](), T(0)
				if i == j {
					want = 1
				}
				for r := range 2 * n {
					sum = sum.Add(v[r*2+i].Conj().Mul(v[r*2+j]))
				}
				requireProperty(t, closeTo(sum.Re, want, 16) && closeTo(sum.Im, T(0), 16), channel, i, j, sum)
			}
		}
		out, work := zeros[T](n*n+1), zeros[T](n*4+1)
		out[n*n], work[n*4] = sentinel, sentinel
		count, err = ComplementaryChannel(2, k, cm([]T{0.5, 0, 0.5, 0, 0.5, 0, 0.5, 0}), out, work)
		mustOK(t, err)
		trace := ComplexZero[T]()
		for i := range n {
			trace = trace.Add(out[i*n+i])
		}
		requireProperty(t, count == n && closeTo(trace.Re, T(1), 16) && closeTo(trace.Im, T(0), 16), channel, trace)
		requireProperty(t, out[n*n] == sentinel && work[n*4] == sentinel, channel, "tails")
	}
}

func representationBuffers[T Float](name string, i []int) ([]Complex[T], []Complex[T]) {
	d := i[0]
	size, workspace := 0, 0
	switch len(i) {
	case 2:
		size = i[1]
	case 6:
		size, workspace = i[4], i[5]
	default:
		if name == "ptm_from_kraus" {
			d = 1 << d
		}
		size, workspace = d*d*d*d, max(2*d*d*d*d, 3*d*d)
		if name == "density_from_ket" {
			size = d * d
		}
	}
	return zeros[T](size), zeros[T](workspace)
}

func reshuffleCase[T Float](t *testing.T, name string, d int, a, out []Complex[T]) ([]T, error) {
	sentinel := NewComplex(T(17), T(-19))
	for at := range out {
		out[at] = sentinel
	}
	var e error
	if name == "superoperator_from_choi" {
		e = SuperoperatorFromChoi(d, a, out)
	} else {
		e = ChoiFromSuperoperator(d, a, out)
	}
	written := 0
	if e == nil {
		written = d * d * d * d
	}
	for _, z := range out[written:] {
		requireProperty(t, z == sentinel, name, d)
	}
	return flat(out[:written]), e
}
