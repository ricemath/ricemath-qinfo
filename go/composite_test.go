package qinfo

import (
	"testing"

	"github.com/ricemath/ricemath-qinfo-rust/go/internal/fixture"
)

// Given reference tables, when composite APIs run, then all O/X bounds and named errors hold.
func TestKronPartialTraceMultiReplay(t *testing.T) {
	replayComposite[float64](t)
	replayComposite[float32](t)
}

func replayComposite[T Float](t *testing.T) {
	replayGroup(t, replayPath[T](), 30, map[string]replayCall[T]{
		"kron": func(_ string, i []int, a []T, o []Complex[T]) (int, error) {
			return i[0] * i[1] * i[0] * i[1], Kron(i[0], cm(a[:min(len(a), 2*i[0]*i[0])]), i[1], cm(a[min(len(a), 2*i[0]*i[0]):]), o)
		},
		"partial_trace": func(v string, i []int, a []T, o []Complex[T]) (int, error) {
			return i[int(subsystem(v))] * i[int(subsystem(v))], PartialTrace(i[0], i[1], subsystem(v), cm(a), o)
		},
	})
	path := dataPath[T]("multipartite")
	table, e := fixture.Read(path)
	mustOK(t, e)
	count := 0
	for _, name := range []string{"partial_trace_multi", "permute_subsystems"} {
		next := 0
		r := replay(t, path, name, func(_ string, i []int, a []T) ([]T, error) {
			for table.Rows[next][table.Col("function")] != name {
				next++
			}
			caseName := table.Rows[next][table.Col("case")]
			next++
			dims, tail := i[1:1+i[0]], i[1+i[0]:]
			out := zeros[T](4096)
			if name == "permute_subsystems" {
				return flatAfter(out[:len(a)/2], PermuteSubsystems(dims, tail, cm(a), out))
			}
			keep := make([]bool, len(tail))
			for j, v := range tail {
				keep[j] = v != 0
			}
			if caseName == "out-short" {
				out = out[:3]
			}
			n, e := PartialTraceMulti(dims, keep, cm(a), out)
			return flat(out[:n*n]), e
		})
		count += r.rows
	}
	if count != 24 {
		t.Fatal(count)
	}
}

func flatAfter[T Float](out []Complex[T], err error) ([]T, error) { return flat(out), err }
