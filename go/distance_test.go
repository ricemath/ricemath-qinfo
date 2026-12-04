package qinfo

import "testing"

// Given generated rows, when distances run, then O/X bounds and named errors hold in both precisions.
func TestFidelityBuresDistanceHilbertSchmidtDistanceJensenShannonDivergenceReplay(t *testing.T) {
	distanceReplay[float64](t)
	distanceReplay[float32](t)
}

func distanceReplay[T Float](t *testing.T) {
	for group, names := range [][]string{{"fidelity", "trace_distance", "bures_distance"}, {"hilbert_schmidt_distance", "jensen_shannon_divergence"}} {
		path, want := replayPath[T](), 42
		if group == 1 {
			path, want = dataPath[T]("hs_jensen_shannon"), 50
		}
		total := 0
		for _, name := range names {
			r := replay(t, path, name, func(_ string, i []int, a []T) ([]T, error) {
				n, nw := i[0]*i[0], 4*i[0]*i[0]
				if group == 1 {
					n, nw = i[1], i[2]
				}
				left, right := split(a, 2*n)
				y, e := distanceCall(name, i[0], cm(left), cm(right), zeros[T](nw))
				return []T{y}, e
			})
			total += r.rows
		}
		requireProperty(t, total == want, total, want)
	}
}

func distanceCall[T Float](name string, d int, r, s, w []Complex[T]) (T, error) {
	switch name {
	case "fidelity":
		return Fidelity(d, r, s, w)
	case "trace_distance":
		return TraceDistance(d, r, s, w)
	case "bures_distance":
		return BuresDistance(d, r, s, w)
	case "hilbert_schmidt_distance":
		return HilbertSchmidtDistance(d, r, s)
	default:
		return JensenShannonDivergence(d, r, s, w)
	}
}

// Given states, when distances run, then self fidelity, symmetry, orthogonality and fidelity bounds hold.
func TestFidelityBuresDistanceProperties(t *testing.T) {
	distanceProperties[float64](t)
	distanceProperties[float32](t)
}

func distanceProperties[T Float](t *testing.T) {
	states := [][]Complex[T]{{{1, 0}, {0, 0}, {0, 0}, {0, 0}}, {{0, 0}, {0, 0}, {0, 0}, {1, 0}}, {{.5, 0}, {.5, 0}, {.5, 0}, {.5, 0}}, {{.5, 0}, {0, 0}, {0, 0}, {.5, 0}}, {{.75, 0}, {0, 0}, {0, 0}, {.25, 0}}, {{2, 0}, {0, 0}, {0, 0}, {2, 0}}, {{.625, 0}, {.125, -.25}, {.125, .25}, {.375, 0}}}
	w := zeros[T](16)
	for i, r := range states {
		for j, s := range states {
			f, e := Fidelity(2, r, s, w)
			mustOK(t, e)
			tr, e := TraceDistance(2, r, s, w)
			mustOK(t, e)
			b, e := BuresDistance(2, r, s, w)
			mustOK(t, e)
			for k, name := range []string{"fidelity", "trace_distance", "bures_distance"} {
				rev, e := distanceCall(name, 2, s, r, w)
				mustOK(t, e)
				requireProperty(t, closeTo(rev, []T{f, tr, b}[k], 64), name, i, j)
			}
			if i == j {
				trace := r[0].Re + r[3].Re
				requireProperty(t, closeTo(f, T(trace*trace), 64) && closeTo(tr, T(0), 0), "self", i)
			}
			if i < 4 && j < 4 {
				slack := T(64 * epsilon[T]())
				requireProperty(t, tr+slack >= 1-sqrt(f) && tr <= sqrt(fmax(1-f, 0))+slack, "fidelity bound")
			}
			if i == 0 && j == 1 {
				requireProperty(t, closeTo(f, T(0), 0) && closeTo(tr, T(1), 0) && closeTo(b, sqrt(T(2)), 4), "orthogonal")
			}
		}
	}
	for _, s := range states[:2] {
		h, e := HilbertSchmidtDistance(2, states[0], s)
		mustOK(t, e)
		js, e := JensenShannonDivergence(2, states[0], s, w)
		mustOK(t, e)
		want := s[3].Re
		requireProperty(t, closeTo(h, T(want*sqrt(T(2))), 16) && closeTo(js, want, 16), "HS/JS")
	}
	distanceErrors(t, states[3], w)
}

func distanceErrors[T Float](t *testing.T, r, w []Complex[T]) {
	bad := []Complex[T]{{1, 0}, {0, 0}, {0, 0}, {-.125, 0}}
	for _, name := range []string{"fidelity", "bures_distance", "jensen_shannon_divergence"} {
		for _, c := range []struct {
			d    int
			r, s []Complex[T]
			n    int
			want string
		}{{0, nil, nil, 0, "d"}, {2, r[:1], nil, 0, "rho"}, {2, r, nil, 0, "sigma"}, {2, r, r, 0, "work"}, {2, bad, r, len(w), "rho"}, {2, r, bad, len(w), "sigma"}} {
			_, e := distanceCall(name, c.d, c.r, c.s, w[:c.n])
			expectInput(t, e, c.want)
		}
	}
}

// Given tiny and huge matrices, when HS runs, then scaled squares avoid underflow and overflow.
func TestHilbertSchmidtDistanceBoundaries(t *testing.T) {
	for _, m := range []float64{1e-300, 1e300} {
		y, e := HilbertSchmidtDistance(1, []Complex[float64]{{m, 0}}, zeros[float64](1))
		mustOK(t, e)
		requireProperty(t, within(abs(y/m-1), 16*eps[float64]()), y, m)
	}
}
