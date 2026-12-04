package qinfo

import (
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-qinfo-rust/go/internal/fixture"
)

// Given generated representations, when both precisions run, then all 44 O/X and error rows pass.
func TestChoiFromKrausKrausFromChoiPtmFromKrausReplay(t *testing.T) {
	representReplay[float64](t)
	representReplay[float32](t)
}

func representReplay[T Float](t *testing.T) {
	for name, want := range map[string][2]int{"choi_from_kraus": {12, 3}, "superoperator_from_kraus": {12, 3}, "ptm_from_kraus": {11, 3}, "kraus_from_choi": {9, 3}} {
		r := replay(t, replayPath[T](), name, func(_ string, i []int, a []T) ([]T, error) {
			d := i[0]
			if name == "ptm_from_kraus" {
				d = 1 << i[0]
			}
			wide := d * d * d * d
			out, work := zeros[T](wide), zeros[T](max(2*wide, 3*d*d))
			switch name {
			case "choi_from_kraus":
				return matrixResult(out, ChoiFromKraus(d, cm(a), out))
			case "superoperator_from_kraus":
				return matrixResult(out, SuperoperatorFromKraus(d, cm(a), out))
			case "ptm_from_kraus":
				r := make([]T, wide)
				return r, PtmFromKraus(i[0], cm(a), r, work)
			default:
				n, e := KrausFromChoi(d, cm(a), out, work)
				if e != nil {
					return nil, e
				}
				return choiOf(d, out, n), nil
			}
		})
		requireProperty(t, r.rows == want[0] && r.errorRows == want[1], name, r)
	}
}

// Given Choi fixture errors and values, when reshuffled, then bounds, input names and untouched tails hold.
func TestChoiFromSuperoperatorSuperoperatorFromChoiDefectsReplay(t *testing.T) {
	choiReplay[float64](t)
	choiReplay[float32](t)
}

func choiReplay[T Float](t *testing.T) {
	table, e := fixture.Read(dataPath[T]("choi_superop"))
	mustOK(t, e)
	counts := map[string]int{}
	r := report{}
	for _, row := range table.Rows {
		name := row[table.Col("function")]
		counts[name]++
		r.rows++
		fields := strings.Split(row[table.Col("ints")], ";")
		dim, e := strconv.ParseUint(fields[0], 10, 64)
		mustOK(t, e)
		d := int(min(dim, uint64(^uint(0)>>1)))
		size, e := strconv.Atoi(fields[1])
		mustOK(t, e)
		sentinel := NewComplex(T(17), T(-19))
		out := zeros[T](size)
		for i := range out {
			out[i] = sentinel
		}
		a := cm(args[T](row[table.Col("args")]))
		var y []T
		switch name {
		case "superoperator_from_choi":
			e = SuperoperatorFromChoi(d, a, out)
		case "choi_from_superoperator":
			e = ChoiFromSuperoperator(d, a, out)
		case "trace_preserving_defect":
			y, e = scalarResult(TracePreservingDefect(d, a))
		case "unital_defect":
			y, e = scalarResult(UnitalDefect(d, a))
		default:
			t.Fatal(name)
		}
		want := row[table.Col("error")]
		if want != "-" {
			r.errorRows++
			requireProperty(t, matchesError(want, e), row[:4], e)
		} else {
			mustOK(t, e)
			if y == nil {
				y = flat(out[:d*d*d*d])
			}
			oracle, x := nums(row[table.Col("o")]), nums(row[table.Col("x")])
			unit := eps[T]() * num(row[table.Col("scale")])
			bound := num(row[table.Col("k")]) * unit
			diff := maxDiff(widen(y), oracle)
			r.worst = math.Max(r.worst, diff/unit)
			r.xRows++
			requireProperty(t, within(diff, bound) && routeXWithin(widen(y), x, oracle, bound, true), row[:4])
		}
		start := 0
		if e == nil && strings.Contains(name, "from_") {
			start = d * d * d * d
		}
		for _, z := range out[start:] {
			requireProperty(t, complexBits(z) == complexBits(sentinel), row[:4])
		}
	}
	requireProperty(t, r.rows == 114 && counts["superoperator_from_choi"] == 29 && counts["choi_from_superoperator"] == 29 && counts["trace_preserving_defect"] == 28 && counts["unital_defect"] == 28, counts)
	t.Logf("%s: %+v", dataPath[T]("choi_superop"), r)
}

func complexBits[T Float](z Complex[T]) [2]uint64 {
	return [2]uint64{math.Float64bits(float64(z.Re)), math.Float64bits(float64(z.Im))}
}

// Given dilation reference rows, when both types run, then the 23 rows match O/X and named errors.
func TestKrausFromStinespringComplementaryChannelReplay(t *testing.T) {
	stinespringReplay[float64](t)
	stinespringReplay[float32](t)
}

func stinespringReplay[T Float](t *testing.T) {
	total, errors := 0, 0
	for _, name := range []string{"stinespring_from_kraus", "kraus_from_stinespring", "complementary_channel"} {
		r := replay(t, dataPath[T]("stinespring"), name, func(_ string, i []int, a []T) ([]T, error) {
			out, work := zeros[T](i[4]), zeros[T](i[5])
			z := cm(a)
			n := i[1]
			var e error
			switch name {
			case "stinespring_from_kraus":
				n, e = StinespringFromKraus(i[0], z, out)
			case "kraus_from_stinespring":
				e = KrausFromStinespring(i[0], i[1], z, out)
			default:
				k, rho := split(z, i[2])
				n, e = ComplementaryChannel(i[0], k, rho, out, work)
			}
			if e == nil {
				requireProperty(t, n == i[1], n, i)
			}
			return flat(out), e
		})
		total += r.rows
		errors += r.errorRows
	}
	requireProperty(t, total == 23 && errors == 8, total, errors)
}

// Given Kraus operators, when representations are converted, then round trips, trace and Pauli orthogonality hold.
func TestChoiFromKrausKrausFromChoiPtmFromKrausProperties(t *testing.T) {
	representProperties[float64](t)
	representProperties[float32](t)
}

func representProperties[T Float](t *testing.T) {
	for _, at := range [][]int{{0, 3}, {1, 2}, {0, 5}, {0, 5, 11, 14}} {
		d, n := 2, 1
		if len(at) == 4 {
			d = 4
		}
		if at[1] == 5 && d == 2 {
			n = 2
		}
		k := zeros[T](n * d * d)
		for _, i := range at {
			k[i] = ComplexOne[T]()
		}
		wide := d * d * d * d
		j, back, ops, work := zeros[T](wide), zeros[T](wide), zeros[T](wide), zeros[T](2*wide)
		mustOK(t, ChoiFromKraus(d, k, j))
		count, e := KrausFromChoi(d, j, ops, work)
		mustOK(t, e)
		mustOK(t, ChoiFromKraus(d, ops[:count*d*d], back))
		requireProperty(t, maxDiff(widen(flat(j)), widen(flat(back))) <= 64*eps[T]())
		trace := T(0)
		for i := range d * d {
			trace += j[i*d*d+i].Re
		}
		requireProperty(t, closeTo(trace, T(d), 64))
		if n == 2 {
			continue
		}
		nq := 1
		if d == 4 {
			nq = 2
		}
		ptm := make([]T, wide)
		mustOK(t, PtmFromKraus(nq, k, ptm, work))
		requireProperty(t, closeTo(ptm[0], T(1), 64))
		for i := range d * d {
			for j := range d * d {
				sum := T(0)
				for l := range d * d {
					sum = T(ptm[i*d*d+l]*ptm[j*d*d+l]) + sum
				}
				want := T(0)
				if i == j {
					want = 1
				}
				requireProperty(t, closeTo(sum, want, 64))
			}
		}
	}
	requireProperty(t, matchesError("InvalidInput:n_qubits", PtmFromKraus[T](4, nil, nil, nil)))
}

// Given dimensions through eight, when reshuffling arbitrary matrices, then copies round trip by bits, including signed zero.
func TestChoiFromSuperoperatorRoundTripsAndDefects(t *testing.T) {
	choiProperties[float64](t)
	choiProperties[float32](t)
}

func choiProperties[T Float](t *testing.T) {
	for _, d := range []int{1, 2, 3, 4, 8} {
		for family := range 2 {
			k := zeros[T]((1 + 2*family) * d * d)
			for i := range d {
				k[i*d+(i+1)%d] = NewComplex(T(0), T(1))
			}
			if family == 1 {
				for i := range k {
					k[i] = NewComplex(T(i%7)/8, -T(i%11)/16)
				}
			}
			j, s, back := zeros[T](d*d*d*d), zeros[T](d*d*d*d), zeros[T](d*d*d*d)
			mustOK(t, ChoiFromKraus(d, k, j))
			mustOK(t, SuperoperatorFromChoi(d, j, s))
			mustOK(t, SuperoperatorFromKraus(d, k, back))
			for i, z := range s {
				requireProperty(t, closeTo(z.Re, back[i].Re, 2) && closeTo(z.Im, back[i].Im, 2))
			}
			for _, f := range []func(int, []Complex[T]) (T, error){TracePreservingDefect[T], UnitalDefect[T]} {
				defect, e := f(d, j)
				mustOK(t, e)
				requireProperty(t, defect >= 0)
				if family == 0 {
					requireProperty(t, closeTo(defect, T(0), 32))
				}
			}
			for i := range j {
				j[i] = NewComplex(T(i), -T(i+1))
			}
			j[0].Re = T(math.Copysign(0, -1))
			_, e := TracePreservingDefect(d, j)
			mustOK(t, e)
			_, e = UnitalDefect(d, j)
			mustOK(t, e)
			mustOK(t, SuperoperatorFromChoi(d, j, s))
			mustOK(t, ChoiFromSuperoperator(d, s, back))
			for i, z := range j {
				requireProperty(t, complexBits(z) == complexBits(back[i]))
			}
			mustOK(t, SuperoperatorFromChoi(d, back, j))
			for i, z := range j {
				requireProperty(t, complexBits(z) == complexBits(s[i]))
			}
		}
	}
}

// Given the identity channel, when its superoperator is built, then every component has the exact identity bits.
func TestSuperoperatorFromKrausIdentityByBits(t *testing.T) {
	superIdentity[float64](t)
	superIdentity[float32](t)
}

func superIdentity[T Float](t *testing.T) {
	out := zeros[T](16)
	mustOK(t, SuperoperatorFromKraus(2, []Complex[T]{{Re: 1}, {}, {}, {Re: 1}}, out))
	for i, z := range out {
		want := ComplexZero[T]()
		if i%5 == 0 {
			want = ComplexOne[T]()
		}
		requireProperty(t, complexBits(z) == complexBits(want))
	}
}

// Given a complex channel, when both precisions build representations, then their differences fit the f32 bound.
func TestChoiFromKrausF32AgreesWithF64(t *testing.T) {
	a, b := representPack[float64](t), representPack[float32](t)
	for i, v := range a {
		requireProperty(t, within(math.Abs(v-b[i]), 256*eps[float32]()*math.Max(1, math.Abs(v))), i)
	}
}

func representPack[T Float](t *testing.T) []float64 {
	k := []Complex[T]{{Re: .3, Im: -.1}, {Re: .2}, {Re: -.4}, {Re: .5, Im: .25}}
	j, s, back, ops, work := zeros[T](16), zeros[T](16), zeros[T](16), zeros[T](16), zeros[T](32)
	ptm := make([]T, 16)
	mustOK(t, ChoiFromKraus(2, k, j))
	mustOK(t, SuperoperatorFromKraus(2, k, s))
	mustOK(t, PtmFromKraus(1, k, ptm, work))
	count, e := KrausFromChoi(2, j, ops, work)
	mustOK(t, e)
	mustOK(t, ChoiFromKraus(2, ops[:count*4], back))
	return widen(append(append(append(flat(j), flat(s)...), ptm...), flat(back)...))
}

// Given TP channels, when dilated, then isometry, bitwise recovery, environment trace and buffer tails hold.
func TestKrausFromStinespringComplementaryChannelProperties(t *testing.T) {
	dilationProperties[float64](t)
	dilationProperties[float32](t)
}

func dilationProperties[T Float](t *testing.T) {
	for _, channel := range []QubitChannel{QubitChannelAmplitudeDamping, QubitChannelDepolarizing} {
		k := zeros[T](16)
		n, e := QubitChannelKraus(channel, T(.3), k)
		mustOK(t, e)
		k = k[:n*4]
		v, back := zeros[T](n*4+1), zeros[T](n*4)
		v[n*4] = ComplexOne[T]()
		count, e := StinespringFromKraus(2, k, v)
		mustOK(t, e)
		requireProperty(t, count == n && complexBits(v[n*4]) == complexBits(ComplexOne[T]()))
		mustOK(t, KrausFromStinespring(2, n, v[:n*4], back))
		for i, z := range k {
			requireProperty(t, complexBits(z) == complexBits(back[i]))
		}
		for i := range 2 {
			for j := range 2 {
				sum := ComplexZero[T]()
				for r := range 2 * n {
					sum = sum.Add(v[r*2+i].Conj().Mul(v[r*2+j]))
				}
				want := T(0)
				if i == j {
					want = 1
				}
				requireProperty(t, closeTo(sum.Re, want, 16) && closeTo(sum.Im, T(0), 16))
			}
		}
		out, work := zeros[T](n*n+1), zeros[T](n*4+1)
		out[n*n], work[n*4] = ComplexOne[T](), ComplexOne[T]()
		count, e = ComplementaryChannel(2, k, []Complex[T]{{Re: .5}, {Re: .5}, {Re: .5}, {Re: .5}}, out, work)
		mustOK(t, e)
		requireProperty(t, count == n)
		trace := ComplexZero[T]()
		for i := range n {
			trace = trace.Add(out[i*n+i])
		}
		requireProperty(t, closeTo(trace.Re, T(1), 16) && closeTo(trace.Im, T(0), 16))
		requireProperty(t, complexBits(out[n*n]) == complexBits(ComplexOne[T]()) && complexBits(work[n*4]) == complexBits(ComplexOne[T]()))
	}
}
