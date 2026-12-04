package qinfo

import "testing"

// Given bipartite fixtures, when both precisions run, then O/X values and named errors agree.
func TestLogNegativityCcnrNormPartialTransposeRealignReplay(t *testing.T) {
	pptReplay[float64](t)
	pptReplay[float32](t)
}

func pptReplay[T Float](t *testing.T) {
	for group, names := range [][]string{{"partial_transpose", "negativity", "log_negativity"}, {"realign", "ccnr_norm"}} {
		path, want := replayPath[T](), 47
		if group == 1 {
			path, want = dataPath[T]("realignment"), 56
		}
		total := 0
		for _, name := range names {
			r := replay(t, path, name, func(v string, i []int, a []T) ([]T, error) {
				n, nw := i[0]*i[1], 2*MaxDim*MaxDim
				if group == 1 {
					nw = i[2]
				}
				out := zeros[T](nw)
				if name == "partial_transpose" {
					e := PartialTranspose(i[0], i[1], subsystem(v), cm(a), out)
					return flat(out[:n*n]), e
				}
				if name == "realign" {
					e := Realign(i[0], i[1], cm(a), out)
					return flat(out[:min(n*n, len(out))]), e
				}
				f := map[string]func(int, int, []Complex[T], []Complex[T]) (T, error){"negativity": Negativity[T], "log_negativity": LogNegativity[T], "ccnr_norm": CcnrNorm[T]}[name]
				y, e := f(i[0], i[1], cm(a), out)
				return []T{y}, e
			})
			total += r.rows
		}
		requireProperty(t, total == want, total, want)
	}
}
