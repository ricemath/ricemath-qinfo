package qinfo

import (
	"github.com/ricemath/ricemath-qinfo-rust/go/internal/fixture"
	"math"
	"testing"
)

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
		r := replayCases(t, path, name, func(_ string, caseName string, i []int, a []T) ([]T, error) {
			n := i[0]
			dims, tail := i[1:1+n], i[1+n:]
			out := zeros[T](4096)
			if name == "partial_trace_multi" {
				keep := make([]bool, len(tail))
				for j, v := range tail {
					keep[j] = v != 0
				}
				if caseName == "out-short" {
					out = out[:3]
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

func replayCases[T Float](t *testing.T, path, name string, f func(string, string, []int, []T) ([]T, error)) report {
	t.Helper()
	table, e := fixture.Read(path)
	mustOK(t, e)
	next := 0
	return replay(t, path, name, func(v string, i []int, a []T) ([]T, error) {
		for table.Rows[next][table.Col("function")] != name {
			next++
		}
		row := table.Rows[next]
		next++
		return f(v, row[table.Col("case")], i, a)
	})
}

// Given arbitrary operators, when traced or permuted, then traces and basis ordering agree.
func TestPartialTraceMultiProperties(t *testing.T) {
	compositeProperties[float64](t)
	compositeProperties[float32](t)
}
func compositeProperties[T Float](t *testing.T) {
	t.Helper()
	rho := zeros[T](144)
	for i := range rho {
		rho[i] = NewComplex(T(i+1), T(1)/T(i+1))
	}
	rho[0] = NewComplex(T(math.Copysign(0, -1)), T(math.Copysign(0, -1)))
	out := zeros[T](144)
	k, e := PartialTraceMulti([]int{2, 3, 2}, []bool{true, true, true}, rho, out)
	mustOK(t, e)
	if k != 12 {
		t.Fatal(k)
	}
	sameBits(t, out, rho)
	k, e = PartialTraceMulti([]int{2, 3, 2}, []bool{false, false, false}, rho, out)
	mustOK(t, e)
	if k != 1 {
		t.Fatal(k)
	}
	sameBits(t, out[:1], []Complex[T]{matrixTrace(12, rho)})
	for _, ds := range [][2]int{{3, 4}, {4, 3}, {12, 1}, {1, 12}} {
		for _, which := range []Subsystem{SubsystemA, SubsystemB} {
			want, got := zeros[T](144), zeros[T](144)
			mustOK(t, PartialTrace(ds[0], ds[1], which, rho, want))
			_, e = PartialTraceMulti(ds[:], []bool{which == SubsystemA, which == SubsystemB}, rho, got)
			mustOK(t, e)
			sameBits(t, got, want)
		}
	}
	moved := zeros[T](144)
	mustOK(t, PermuteSubsystems([]int{2, 3, 2}, []int{2, 0, 1}, rho, moved))
	mustOK(t, PermuteSubsystems([]int{2, 2, 3}, []int{1, 2, 0}, moved, out))
	sameBits(t, out, rho)
	for _, ds := range [][2]int{{1, 1}, {2, 3}, {8, 8}, {64, 1}, {1, 64}} {
		n := ds[0] * ds[1]
		out := zeros[T](n * n)
		mustOK(t, Kron(ds[0], identityMatrix[T](ds[0]), ds[1], identityMatrix[T](ds[1]), out))
		sameBits(t, out, identityMatrix[T](n))
	}
}
func matrixTrace[T Float](d int, a []Complex[T]) Complex[T] {
	z := ComplexZero[T]()
	for i := range d {
		z = z.Add(a[i*d+i])
	}
	return z
}
func identityMatrix[T Float](d int) []Complex[T] {
	a := zeros[T](d * d)
	for i := range d {
		a[i*d+i] = ComplexOne[T]()
	}
	return a
}
func sameBits[T Float](t *testing.T, a, b []Complex[T]) {
	t.Helper()
	if len(a) != len(b) {
		t.Fatal("length")
	}
	for i, z := range a {
		if math.Float64bits(float64(z.Re)) != math.Float64bits(float64(b[i].Re)) || math.Float64bits(float64(z.Im)) != math.Float64bits(float64(b[i].Im)) {
			t.Fatalf("bits at %d", i)
		}
	}
}
