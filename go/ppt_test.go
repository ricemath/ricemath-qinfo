package qinfo

import "testing"

// Given generated bipartite matrices, when PPT and CCNR run, then O/X bounds and named errors hold.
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
				if name == "partial_transpose" || name == "realign" {
					if group == 0 {
						nw = n * n
					}
					out := zeros[T](nw)
					var e error
					if group == 0 {
						e = PartialTranspose(i[0], i[1], subsystem(v), cm(a), out)
					} else {
						e = Realign(i[0], i[1], cm(a), out)
					}
					return flat(out[:min(n*n, len(out))]), e
				}
				var y T
				var e error
				switch name {
				case "negativity":
					y, e = Negativity(i[0], i[1], cm(a), zeros[T](nw))
				case "log_negativity":
					y, e = LogNegativity(i[0], i[1], cm(a), zeros[T](nw))
				default:
					y, e = CcnrNorm(i[0], i[1], cm(a), zeros[T](nw))
				}
				return []T{y}, e
			})
			total += r.rows
		}
		requireProperty(t, total == want, total, want)
	}
}
