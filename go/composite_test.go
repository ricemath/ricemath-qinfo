package qinfo

import (
	"math"
	"testing"
)

func replayComposite[T Float](t *testing.T) {
	replayGroup(t, replayPath[T](), 30, map[string]replayCall[T]{
		"kron": func(_ string, i []int, a []T, o []Complex[T]) (int, error) {
			return i[0] * i[1] * i[0] * i[1], Kron(i[0], cm(a[:min(len(a), 2*i[0]*i[0])]), i[1], cm(a[min(len(a), 2*i[0]*i[0]):]), o)
		},
		"partial_trace": func(v string, i []int, a []T, o []Complex[T]) (int, error) {
			return i[int(subsystem(v))] * i[int(subsystem(v))], PartialTrace(i[0], i[1], subsystem(v), cm(a), o)
		},
	})
	replayGroup(t, dataPath[T](t, "multipartite"), 24, map[string]replayCall[T]{
		"partial_trace_multi": func(_ string, i []int, a []T, o []Complex[T]) (int, error) {
			return PartialTraceMulti(i[1:1+i[0]], keepFlags(i[1+i[0]:]), cm(a), o)
		},
		"permute_subsystems": func(_ string, i []int, a []T, o []Complex[T]) (int, error) {
			return len(a) / 2, PermuteSubsystems(i[1:1+i[0]], i[1+i[0]:], cm(a), o)
		},
	})
}

func keepFlags(a []int) []bool {
	keep := make([]bool, len(a))
	for i, v := range a {
		keep[i] = v != 0
	}
	return keep
}

// Given product matrices, when reduced, then partial traces equal the traced factor times its partner.
func TestKronPartialTraceRouteP(t *testing.T) {
	compositeProperties[float64](t)
	compositeProperties[float32](t)
}

func compositeFill[T Float](d, seed int) []Complex[T] {
	a := zeros[T](d * d)
	for at := range a {
		i, j := at/d, at%d
		im := T(0)
		if i < j {
			im = -T(j)
		} else if i > j {
			im = T(i)
		}
		a[at] = NewComplex(T(seed+i+1), im)
	}
	return a
}

func compositeTrace[T Float](d int, a []Complex[T]) Complex[T] {
	s := ComplexZero[T]()
	for i := range d {
		s = s.Add(a[i*d+i])
	}
	return s
}

func compositeProperties[T Float](t *testing.T) {
	for _, dims := range [][2]int{{1, 2}, {2, 3}, {3, 4}} {
		da, db := dims[0], dims[1]
		a, b := compositeFill[T](da, 1), compositeFill[T](db, 5)
		prod := zeros[T](da * db * da * db)
		mustOK(t, Kron(da, a, db, b, prod))
		for _, c := range []struct {
			keep   Subsystem
			d      int
			factor []Complex[T]
			scalar Complex[T]
		}{{SubsystemA, da, a, compositeTrace(db, b)}, {SubsystemB, db, b, compositeTrace(da, a)}} {
			got, want := zeros[T](c.d*c.d), zeros[T](c.d*c.d)
			mustOK(t, PartialTrace(da, db, c.keep, prod, got))
			for i, v := range c.factor {
				want[i] = v.Mul(c.scalar)
			}
			channelNear(t, got, want, 64)
		}
	}
	for _, dims := range [][2]int{{1, 1}, {2, 3}, {4, 2}} {
		da, db := dims[0], dims[1]
		rho := compositeFill[T](da*db, 2)
		for _, keep := range []Subsystem{SubsystemA, SubsystemB} {
			d := dims[int(keep)]
			out := zeros[T](d * d)
			mustOK(t, PartialTrace(da, db, keep, rho, out))
			channelNear(t, []Complex[T]{compositeTrace(d, out)}, []Complex[T]{compositeTrace(da*db, rho)}, 64)
		}
	}
	channelError(t, Kron(5, zeros[T](25), 13, zeros[T](169), zeros[T](1)), "db")
	channelError(t, PartialTrace(5, 13, SubsystemA, nil, zeros[T](1)), "db")
}

// Given identity factors including boundary dimensions, when tensored, then the result is identity by bits.
func TestKronOfIdentitiesIsTheIdentity(t *testing.T) {
	compositeIdentities[float64](t)
	compositeIdentities[float32](t)
}

func compositeEye[T Float](d int) []Complex[T] {
	a := zeros[T](d * d)
	for i := range d {
		a[i*d+i] = ComplexOne[T]()
	}
	return a
}

func compositeIdentities[T Float](t *testing.T) {
	for _, dims := range [][2]int{{1, 1}, {2, 3}, {8, 8}, {64, 1}, {1, 64}} {
		da, db := dims[0], dims[1]
		out := zeros[T](da * db * da * db)
		mustOK(t, Kron(da, compositeEye[T](da), db, compositeEye[T](db), out))
		channelBits(t, out, compositeEye[T](da*db))
	}
}

// Given a multipartite operator, when traced or permuted, then copy, trace and inverse identities hold by bits.
func TestPartialTraceMultiPermuteSubsystemsRouteP(t *testing.T) {
	multipartiteProperties[float64](t)
	multipartiteProperties[float32](t)
}

func multipartiteProperties[T Float](t *testing.T) {
	rho, out, moved := zeros[T](144), zeros[T](144), zeros[T](144)
	for i := range rho {
		x := T(i + 1)
		rho[i] = NewComplex(x, 1/x)
	}
	rho[0] = NewComplex(T(math.Copysign(0, -1)), T(math.Copysign(0, -1)))
	dims := []int{2, 3, 2}
	k, e := PartialTraceMulti(dims, []bool{true, true, true}, rho, out)
	mustOK(t, e)
	if k != 12 {
		t.Fatal("all kept dimension", k)
	}
	channelBits(t, out, rho)
	k, e = PartialTraceMulti(dims, []bool{false, false, false}, rho, out)
	mustOK(t, e)
	if k != 1 {
		t.Fatal("none kept dimension", k)
	}
	channelBits(t, out[:1], []Complex[T]{compositeTrace(12, rho)})
	for _, pair := range [][2]int{{3, 4}, {4, 3}, {12, 1}, {1, 12}} {
		for _, keep := range []Subsystem{SubsystemA, SubsystemB} {
			want, got := zeros[T](144), zeros[T](144)
			mustOK(t, PartialTrace(pair[0], pair[1], keep, rho, want))
			k, e = PartialTraceMulti(pair[:], []bool{keep == SubsystemA, keep == SubsystemB}, rho, got)
			mustOK(t, e)
			if k != pair[int(keep)] {
				t.Fatal("bipartite dimension", k)
			}
			channelBits(t, got, want)
		}
	}
	mustOK(t, PermuteSubsystems(dims, []int{2, 0, 1}, rho, moved))
	if maxDiff(widen(flat(moved)), widen(flat(rho))) <= 0 {
		t.Fatal("nontrivial permutation did not move entries")
	}
	mustOK(t, PermuteSubsystems([]int{2, 2, 3}, []int{1, 2, 0}, moved, out))
	channelBits(t, out, rho)
}

// Given the same representable inputs, when both precisions run, then results agree within 64 f32 eps.
func TestKronPartialTraceF32AgreesWithF64(t *testing.T) {
	for _, dims := range [][2]int{{1, 2}, {2, 2}, {3, 4}} {
		da, db := dims[0], dims[1]
		wide, narrow := zeros[float64](da*db*da*db), zeros[float32](da*db*da*db)
		mustOK(t, Kron(da, compositeFill[float64](da, 1), db, compositeFill[float64](db, 4), wide))
		mustOK(t, Kron(da, compositeFill[float32](da, 1), db, compositeFill[float32](db, 4), narrow))
		channelCrossPrecision(t, narrow, wide)
		for _, keep := range []Subsystem{SubsystemA, SubsystemB} {
			d := dims[int(keep)]
			a, b := zeros[float64](d*d), zeros[float32](d*d)
			mustOK(t, PartialTrace(da, db, keep, wide, a))
			mustOK(t, PartialTrace(da, db, keep, narrow, b))
			channelCrossPrecision(t, b, a)
		}
	}
}
