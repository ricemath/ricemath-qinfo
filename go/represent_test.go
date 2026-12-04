package qinfo

import (
	"math"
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
			if !strings.Contains("|choi_from_kraus|superoperator_from_kraus|ptm_from_kraus|kraus_from_choi|superoperator_from_choi|choi_from_superoperator|trace_preserving_defect|unital_defect|stinespring_from_kraus|kraus_from_stinespring|complementary_channel|density_from_ket|purity|", "|"+name+"|") {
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
	size, workspace := 0, 0
	if len(i) == 2 {
		size = i[1]
	} else if len(i) == 6 {
		size, workspace = i[4], i[5]
	} else {
		if name == "ptm_from_kraus" {
			d = 1 << d
		}
		size, workspace = d*d*d*d, max(2*d*d*d*d, 3*d*d)
		if name == "density_from_ket" {
			size = d * d
		}
	}
	out, work := zeros[T](size), zeros[T](workspace)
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
		r := make([]T, size)
		return r, PtmFromKraus(i[0], a, r, work)
	case "kraus_from_choi":
		n, err := KrausFromChoi(d, a, out, work)
		if err != nil {
			return nil, err
		}
		return choiOf(d, out, n), nil
	case "superoperator_from_choi", "choi_from_superoperator":
		sentinel := NewComplex(T(17), T(-19))
		for at := range out {
			out[at] = sentinel
		}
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
			requireProperty(t, z == sentinel, name, i)
		}
		return flat(out[:written]), e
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
