package qinfo

import (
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
	replayGroup(t, dataPath[T]("multipartite"), 24, map[string]replayCall[T]{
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
