package qinfo

import "testing"

// Given generated samples, when Haar APIs run, then both precisions match O/X and error kinds.
func TestHaarStateHaarUnitaryReplay(t *testing.T) { haarReplay[float64](t); haarReplay[float32](t) }
func haarReplay[T Float](t *testing.T) {
	for _, unitary := range []bool{false, true} {
		name, want := "haar_state", 7
		if unitary {
			name, want = "haar_unitary", 8
		}
		r := replay(t, replayPath[T](), name, func(_ string, i []int, a []T) ([]T, error) {
			n := i[0]
			if unitary {
				n *= n
			}
			out := zeros[T](n)
			e := HaarState(i[0], a, out)
			if unitary {
				e = HaarUnitary(i[0], a, out)
			}
			return flat(out), e
		})
		requireProperty(t, r.rows == want && r.errorRows == 3, r)
	}
}
