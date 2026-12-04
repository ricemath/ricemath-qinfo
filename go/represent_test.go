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
