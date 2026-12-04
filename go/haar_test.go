package qinfo

import "testing"

// Given normal samples, when Haar runs in both precisions, then O/X values and errors agree.
func TestHaarStateHaarUnitaryReplay(t *testing.T) { haarReplay[float64](t); haarReplay[float32](t) }

func haarReplay[T Float](t *testing.T) {
	total := 0
	for name, f := range map[string]func(int, []T, []Complex[T]) error{"haar_state": HaarState[T], "haar_unitary": HaarUnitary[T]} {
		r := replay(t, replayPath[T](), name, func(_ string, i []int, a []T) ([]T, error) {
			n := i[0]
			if name == "haar_unitary" {
				n *= n
			}
			out := zeros[T](n)
			e := f(i[0], a, out)
			return flat(out), e
		})
		total += r.rows
	}
	requireProperty(t, total == 15, total)
}
