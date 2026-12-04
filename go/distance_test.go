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
