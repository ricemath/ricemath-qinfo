package qinfo

import "testing"

// Given the reference tables, when composite APIs run, then O/X bounds and named errors hold.
func TestKronPartialTraceMultiReplay(t *testing.T) {
	compositeReplay[float64](t)
	compositeReplay[float32](t)
}
func compositeReplay[T Float](t *testing.T) {
	t.Helper()
	count := 0
	for j, name := range []string{"kron", "partial_trace"} {
		r := replay(t, replayPath[T](), name, func(v string, i []int, a []T) ([]T, error) {
			da, db := i[0], i[1]
			if name == "kron" {
				x, y := split(a, 2*da*da)
				out := zeros[T](da * db * da * db)
				return flatAfter(out, Kron(da, cm(x), db, cm(y), out))
			}
			keep := subsystem(v)
			n := da
			if keep == SubsystemB {
				n = db
			}
			out := zeros[T](n * n)
			return flatAfter(out, PartialTrace(da, db, keep, cm(a), out))
		})
		if r.rows != []int{9, 21}[j] || r.errorRows != 3 {
			t.Fatalf("counts %+v", r)
		}
		count += r.rows
	}
	if count != 30 {
		t.Fatal(count)
	}
	path := "../tests/data/multipartite"
	if is32[T]() {
		path += "_f32"
	}
	path += ".tsv"
	count = 0
	for _, name := range []string{"partial_trace_multi", "permute_subsystems"} {
		r := replay(t, path, name, func(_ string, i []int, a []T) ([]T, error) {
			n := i[0]
			dims, tail := i[1:1+n], i[1+n:]
			out := zeros[T](4096)
			if name == "partial_trace_multi" {
				keep := make([]bool, len(tail))
				for j, v := range tail {
					keep[j] = v != 0
				}
				k, e := PartialTraceMulti(dims, keep, cm(a), out)
				return flat(out[:k*k]), e
			}
			e := PermuteSubsystems(dims, tail, cm(a), out)
			d := 1
			for _, v := range dims {
				d *= v
			}
			return flat(out[:min(4096, d*d)]), e
		})
		count += r.rows
	}
	if count != 24 {
		t.Fatal(count)
	}
}
