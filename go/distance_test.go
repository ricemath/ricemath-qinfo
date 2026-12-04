package qinfo

import "testing"

// Given generated distance rows, when both precisions run, then O/X bounds and named errors hold.
func TestFidelityBuresDistanceHilbertSchmidtDistanceJensenShannonDivergenceReplay(t *testing.T) {
	distanceReplay[float64](t)
	distanceReplay[float32](t)
}

func distanceReplay[T Float](t *testing.T) {
	for group, names := range []map[string]func(int, []Complex[T], []Complex[T], []Complex[T]) (T, error){
		{"fidelity": Fidelity[T], "trace_distance": TraceDistance[T], "bures_distance": BuresDistance[T]},
		{"jensen_shannon_divergence": JensenShannonDivergence[T], "hilbert_schmidt_distance": func(d int, r, s, _ []Complex[T]) (T, error) { return HilbertSchmidtDistance(d, r, s) }},
	} {
		path, want := replayPath[T](), 42
		if group == 1 {
			path, want = dataPath[T]("hs_jensen_shannon"), 50
		}
		total := 0
		for name, f := range names {
			r := replay(t, path, name, func(_ string, i []int, a []T) ([]T, error) {
				n, nw := i[0]*i[0], 4*i[0]*i[0]
				if group == 1 {
					n, nw = i[1], i[2]
				}
				left, right := split(a, 2*n)
				return scalarResult(f(i[0], cm(left), cm(right), zeros[T](nw)))
			})
			total += r.rows
		}
		requireProperty(t, total == want, total, want)
	}
}

func scalarResult[T Float](y T, e error) ([]T, error)              { return []T{y}, e }
func matrixResult[T Float](out []Complex[T], e error) ([]T, error) { return flat(out), e }
