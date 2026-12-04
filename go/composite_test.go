package qinfo

import (
	"testing"

	"github.com/ricemath/ricemath-qinfo-rust/go/internal/fixture"
)

// Given reference tables, when composite functions run, then O/X bounds and named errors hold.
func TestKronPartialTraceMultiReplay(t *testing.T) {
	replayComposite[float64](t)
	replayComposite[float32](t)
}

func replayComposite[T Float](t *testing.T) {
	for _, group := range []struct {
		path  string
		names []string
		count int
	}{
		{replayPath[T](), []string{"kron", "partial_trace"}, 30},
		{dataPath[T]("multipartite"), []string{"partial_trace_multi", "permute_subsystems"}, 24},
	} {
		table, e := fixture.Read(group.path)
		mustOK(t, e)
		count := 0
		for _, name := range group.names {
			next := 0
			r := replay(t, group.path, name, func(v string, i []int, a []T) ([]T, error) {
				for table.Rows[next][table.Col("function")] != name {
					next++
				}
				caseName := table.Rows[next][table.Col("case")]
				next++
				out := zeros[T](4096)
				switch name {
				case "kron":
					x, y := split(cm(a), i[0]*i[0])
					n := i[0] * i[1]
					return flatAfter(out[:n*n], Kron(i[0], x, i[1], y, out))
				case "partial_trace":
					n := i[0]
					if subsystem(v) == SubsystemB {
						n = i[1]
					}
					return flatAfter(out[:n*n], PartialTrace(i[0], i[1], subsystem(v), cm(a), out))
				default:
					dims, tail := i[1:1+i[0]], i[1+i[0]:]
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
				}
			})
			count += r.rows
		}
		if count != group.count {
			t.Fatal(count, group.count)
		}
	}
}
