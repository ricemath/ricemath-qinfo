//go:build cgo

package qinfocgo

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"sync"
	"testing"

	qinfo "github.com/ricemath/ricemath-qinfo-rust/go"
	"github.com/ricemath/ricemath-qinfo-rust/go/internal/fixture"
)

type entry struct {
	go64, c64, go32, c32 any
}

var entries = map[string]entry{
	"hermitian_eigenvalues":     {qinfo.HermitianEigenvalues[float64], HermitianEigenvalues, qinfo.HermitianEigenvalues[float32], HermitianEigenvaluesF32},
	"hermitian_eigen":           {qinfo.HermitianEigen[float64], HermitianEigen, qinfo.HermitianEigen[float32], HermitianEigenF32},
	"psd_sqrt":                  {qinfo.PsdSqrt[float64], PsdSqrt, qinfo.PsdSqrt[float32], PsdSqrtF32},
	"density_from_ket":          {qinfo.DensityFromKet[float64], DensityFromKet, qinfo.DensityFromKet[float32], DensityFromKetF32},
	"purity":                    {qinfo.Purity[float64], Purity, qinfo.Purity[float32], PurityF32},
	"kron":                      {qinfo.Kron[float64], Kron, qinfo.Kron[float32], KronF32},
	"partial_trace":             {qinfo.PartialTrace[float64], PartialTrace, qinfo.PartialTrace[float32], PartialTraceF32},
	"partial_transpose":         {qinfo.PartialTranspose[float64], PartialTranspose, qinfo.PartialTranspose[float32], PartialTransposeF32},
	"negativity":                {qinfo.Negativity[float64], Negativity, qinfo.Negativity[float32], NegativityF32},
	"log_negativity":            {qinfo.LogNegativity[float64], LogNegativity, qinfo.LogNegativity[float32], LogNegativityF32},
	"shannon_entropy":           {qinfo.ShannonEntropy[float64], ShannonEntropy, qinfo.ShannonEntropy[float32], ShannonEntropyF32},
	"von_neumann_entropy":       {qinfo.VonNeumannEntropy[float64], VonNeumannEntropy, qinfo.VonNeumannEntropy[float32], VonNeumannEntropyF32},
	"renyi_entropy":             {qinfo.RenyiEntropy[float64], RenyiEntropy, qinfo.RenyiEntropy[float32], RenyiEntropyF32},
	"relative_entropy":          {qinfo.RelativeEntropy[float64], RelativeEntropy, qinfo.RelativeEntropy[float32], RelativeEntropyF32},
	"fidelity":                  {qinfo.Fidelity[float64], Fidelity, qinfo.Fidelity[float32], FidelityF32},
	"trace_distance":            {qinfo.TraceDistance[float64], TraceDistance, qinfo.TraceDistance[float32], TraceDistanceF32},
	"bures_distance":            {qinfo.BuresDistance[float64], BuresDistance, qinfo.BuresDistance[float32], BuresDistanceF32},
	"concurrence":               {qinfo.Concurrence[float64], Concurrence, qinfo.Concurrence[float32], ConcurrenceF32},
	"entanglement_of_formation": {qinfo.EntanglementOfFormation[float64], EntanglementOfFormation, qinfo.EntanglementOfFormation[float32], EntanglementOfFormationF32},
	"bloch_vector":              {qinfo.BlochVector[float64], BlochVector, qinfo.BlochVector[float32], BlochVectorF32},
	"density_from_bloch":        {qinfo.DensityFromBloch[float64], DensityFromBloch, qinfo.DensityFromBloch[float32], DensityFromBlochF32},
	"pauli_expectation":         {qinfo.PauliExpectation[float64], PauliExpectation, qinfo.PauliExpectation[float32], PauliExpectationF32},
	"qubit_channel_kraus":       {qinfo.QubitChannelKraus[float64], QubitChannelKraus, qinfo.QubitChannelKraus[float32], QubitChannelKrausF32},
	"apply_kraus":               {qinfo.ApplyKraus[float64], ApplyKraus, qinfo.ApplyKraus[float32], ApplyKrausF32},
	"depolarize":                {qinfo.Depolarize[float64], Depolarize, qinfo.Depolarize[float32], DepolarizeF32},
	"choi_from_kraus":           {qinfo.ChoiFromKraus[float64], ChoiFromKraus, qinfo.ChoiFromKraus[float32], ChoiFromKrausF32},
	"superoperator_from_kraus":  {qinfo.SuperoperatorFromKraus[float64], SuperoperatorFromKraus, qinfo.SuperoperatorFromKraus[float32], SuperoperatorFromKrausF32},
	"ptm_from_kraus":            {qinfo.PtmFromKraus[float64], PtmFromKraus, qinfo.PtmFromKraus[float32], PtmFromKrausF32},
	"kraus_from_choi":           {qinfo.KrausFromChoi[float64], KrausFromChoi, qinfo.KrausFromChoi[float32], KrausFromChoiF32},
	"haar_state":                {qinfo.HaarState[float64], HaarState, qinfo.HaarState[float32], HaarStateF32},
	"haar_unitary":              {qinfo.HaarUnitary[float64], HaarUnitary, qinfo.HaarUnitary[float32], HaarUnitaryF32},
}

func numbers(s string) []float64 {
	v, e := fixture.Floats(s, ";")
	if e != nil {
		panic(e)
	}
	return v
}

func complexValues[T qinfo.Float](a []float64) []qinfo.Complex[T] {
	z := make([]qinfo.Complex[T], len(a)/2)
	for i := range z {
		z[i] = qinfo.NewComplex(T(a[2*i]), T(a[2*i+1]))
	}
	return z
}

// Each invocation owns its output and scratch buffers, including during concurrent calls.
func arguments[T qinfo.Float](name, variant string, ints, a []float64) ([]any, any) {
	d, db := 0, 0
	if len(ints) > 0 {
		d = int(ints[0])
	}
	if len(ints) > 1 {
		db = int(ints[1])
	}
	z := complexValues[T](a)
	size := max(16, max(d*d*d*d, d*d*db*db))
	out, w := make([]qinfo.Complex[T], size), make([]qinfo.Complex[T], 4*size)
	vals := make([]T, d)
	realArgs := make([]T, len(a))
	for i, v := range a {
		realArgs[i] = T(v)
	}
	split := min(len(z), d*d)
	r, s := z[:split], z[split:]
	sub := qinfo.SubsystemA
	n := d
	if variant == "B" {
		sub = qinfo.SubsystemB
		n = db
	}
	shapes := map[string]struct {
		args []any
		out  any
	}{
		"hermitian_eigenvalues": {[]any{d, z, vals, w}, vals},
		"hermitian_eigen":       {[]any{d, z, vals, out, w}, vals},
		"psd_sqrt":              {[]any{d, z, out[:d*d], w}, out[:d*d]},
		"density_from_ket":      {[]any{d, z, out[:d*d]}, out[:d*d]},
		"purity":                {[]any{d, z}, nil},
		"kron":                  {[]any{d, r, db, s, out[:d*d*db*db]}, out[:d*d*db*db]},
		"partial_trace":         {[]any{d, db, sub, z, out[:n*n]}, out[:n*n]},
		"partial_transpose":     {[]any{d, db, sub, z, out[:d*d*db*db]}, out[:d*d*db*db]},
		"negativity":            {[]any{d, db, z, w}, nil}, "log_negativity": {[]any{d, db, z, w}, nil},
		"shannon_entropy": {[]any{realArgs}, nil}, "von_neumann_entropy": {[]any{d, z, w}, nil},
		"relative_entropy": {[]any{d, r, s, w}, nil}, "fidelity": {[]any{d, r, s, w}, nil},
		"trace_distance": {[]any{d, r, s, w}, nil}, "bures_distance": {[]any{d, r, s, w}, nil},
		"concurrence": {[]any{z, w}, nil}, "entanglement_of_formation": {[]any{z, w}, nil},
		"bloch_vector":             {[]any{z}, nil},
		"choi_from_kraus":          {[]any{d, z, out[:d*d*d*d]}, out[:d*d*d*d]},
		"superoperator_from_kraus": {[]any{d, z, out[:d*d*d*d]}, out[:d*d*d*d]},
		"superoperator_from_choi":  {[]any{d, z, out[:d*d*d*d]}, out[:d*d*d*d]},
		"kraus_from_choi":          {[]any{d, z, out, w}, out},
		"haar_state":               {[]any{d, realArgs, out[:d]}, out[:d]}, "haar_unitary": {[]any{d, realArgs, out[:d*d]}, out[:d*d]},
	}
	if shape, ok := shapes[name]; ok {
		return shape.args, shape.out
	}
	return specialArguments[T](name, variant, a, d, z, out, w)
}

func specialArguments[T qinfo.Float](name, variant string, a []float64, d int, z, out, w []qinfo.Complex[T]) ([]any, any) {
	switch name {
	case "renyi_entropy":
		return []any{d, T(a[0]), complexValues[T](a[1:]), w}, nil
	case "density_from_bloch":
		return []any{[3]T{T(a[0]), T(a[1]), T(a[2])}, out[:4]}, out[:4]
	case "pauli_expectation":
		p := make([]qinfo.Pauli, len(variant))
		for i, c := range variant {
			p[i] = qinfo.Pauli(strings.IndexRune("IXYZ", c))
		}
		if variant == "-" {
			p = nil
		}
		return []any{p, z}, nil
	case "qubit_channel_kraus":
		c := qinfo.QubitChannelBitFlip
		for ; c <= qinfo.QubitChannelPhaseDamping; c++ {
			if c.String() == variant {
				break
			}
		}
		return []any{c, T(a[0]), out}, out
	case "apply_kraus":
		split := max(0, len(z)-d*d)
		return []any{d, z[:split], z[split:], out[:d*d], w}, out[:d*d]
	case "depolarize":
		return []any{d, T(a[0]), complexValues[T](a[1:]), out[:d*d]}, out[:d*d]
	case "ptm_from_kraus":
		vals := make([]T, 1<<(4*d))
		return []any{d, z, vals, w}, vals
	}
	panic(name)
}

func invokeFixture[T qinfo.Float](name string, f any, variant string, ints, a []float64) ([]float64, error) {
	inputs, output := arguments[T](name, variant, ints, a)
	args := make([]reflect.Value, len(inputs))
	for i, v := range inputs {
		args[i] = reflect.ValueOf(v)
	}
	results := reflect.ValueOf(f).Call(args)
	last := results[len(results)-1]
	if !last.IsNil() {
		return nil, last.Interface().(error)
	}
	if len(results) > 1 {
		output = results[0].Interface()
	}
	if name == "qubit_channel_kraus" {
		n := results[0].Interface().(int)
		output = inputs[2].([]qinfo.Complex[T])[:4*n]
	}
	if name == "kraus_from_choi" {
		n := results[0].Interface().(int)
		d := int(ints[0])
		back := make([]qinfo.Complex[T], d*d*d*d)
		if err := qinfo.ChoiFromKraus(d, inputs[2].([]qinfo.Complex[T])[:n*d*d], back); err != nil {
			return nil, err
		}
		return append([]float64{float64(n)}, flatten(reflect.ValueOf(back))...), nil
	}
	return flatten(reflect.ValueOf(output)), nil
}

func flatten(v reflect.Value) []float64 {
	switch {
	case v.Kind() == reflect.Array || v.Kind() == reflect.Slice:
		var out []float64
		for i := 0; i < v.Len(); i++ {
			out = append(out, flatten(v.Index(i))...)
		}
		return out
	case v.Kind() == reflect.Struct:
		return []float64{v.Field(0).Float(), v.Field(1).Float()}
	default:
		return []float64{v.Float()}
	}
}

func errorKind(err error) string {
	if err == nil {
		return "-"
	}
	var bad *qinfo.InvalidInputError
	var no *qinfo.NoValueError
	if errors.As(err, &bad) {
		return "InvalidInput:" + bad.Name
	}
	if errors.As(err, &no) {
		return "NoValue"
	}
	return err.Error()
}

// Given every main fixture row, when both implementations run, then oracle and mutual bounds hold.
func TestAgreement(t *testing.T) {
	agreement[float64](t, "", math.Ldexp(1, -52))
	agreement[float32](t, "_f32", math.Ldexp(1, -23))
}

func agreement[T qinfo.Float](t *testing.T, suffix string, eps float64) {
	table, err := fixture.Read("../../tests/fixtures/values" + suffix + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	equal, total := 0, 0
	for _, row := range table.Rows {
		name := row[table.Col("function")]
		e, ok := entries[name]
		if !ok {
			t.Fatal("unwrapped function", name)
		}
		a, ints := numbers(row[table.Col("args")]), numbers(row[table.Col("ints")])
		f, g := e.go64, e.c64
		if suffix != "" {
			f, g = e.go32, e.c32
		}
		y, ge := invokeFixture[T](name, f, row[table.Col("variant")], ints, a)
		z, ce := invokeFixture[T](name, g, row[table.Col("variant")], ints, a)
		want := row[table.Col("error")]
		if errorKind(ge) != want || errorKind(ce) != want {
			t.Errorf("%s %s: want %s, Go %v, C %v", name, row[table.Col("case")], want, ge, ce)
			continue
		}
		if ge != nil {
			continue
		}
		oracle := numbers(row[table.Col("o")])
		bound := numbers(row[table.Col("k")])[0] * eps * numbers(row[table.Col("scale")])[0]
		if len(y) != len(oracle) || len(z) != len(oracle) {
			t.Fatalf("%s lengths %d %d %d", name, len(y), len(z), len(oracle))
		}
		bits := true
		for i, o := range oracle {
			if !(math.Abs(y[i]-o) <= bound && math.Abs(z[i]-o) <= bound && math.Abs(y[i]-z[i]) <= 2*bound) {
				t.Errorf("%s %s[%d]: Go %g C %g oracle %g bound %g", name, row[table.Col("case")], i, y[i], z[i], o, bound)
			}
			bits = bits && math.Float64bits(y[i]) == math.Float64bits(z[i])
		}
		total++
		if bits {
			equal++
		}
	}
	t.Logf("%s: equal-bit value rows %d/%d", suffix, equal, total)
}

// Given eight concurrent callers, when valid and invalid calls interleave, then details remain local.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for id := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 20 {
				rho := []qinfo.Complex[float64]{{Re: float64(id + 1)}, {}, {}, {}}
				y, e := Purity(2, rho)
				if e != nil || math.Float64bits(y) != math.Float64bits(float64((id+1)*(id+1))) {
					t.Error(id, y, e)
				}
				_, e = Purity(id%2, rho)
				_, want := qinfo.Purity(id%2, rho)
				if errorKind(e) != errorKind(want) {
					t.Error(id, e, want)
				}
			}
		}()
	}
	wg.Wait()
}

func benchmark(b *testing.B, name string, cgo bool) {
	path := "../../tests/fixtures/values.tsv"
	if name == "superoperator_from_choi" {
		path = "../../tests/data/choi_superop.tsv"
	}
	table, e := fixture.Read(path)
	if e != nil {
		b.Fatal(e)
	}
	for _, row := range table.Rows {
		if row[table.Col("function")] != name || row[table.Col("error")] != "-" {
			continue
		}
		a := complexValues[float64](numbers(row[table.Col("args")]))
		f := benchmarkCall(name, cgo, a, numbers(row[table.Col("ints")]))
		b.ResetTimer()
		for b.Loop() {
			if err := f(); err != nil {
				b.Fatal(err)
			}
		}
		return
	}
	b.Fatal("no benchmark row", name)
}
func BenchmarkBlochVectorGo(b *testing.B)           { benchmark(b, "bloch_vector", false) }
func BenchmarkBlochVectorCgo(b *testing.B)          { benchmark(b, "bloch_vector", true) }
func BenchmarkSuperoperatorFromChoiGo(b *testing.B) { benchmark(b, "superoperator_from_choi", false) }

func BenchmarkSuperoperatorFromChoiCgo(b *testing.B) { benchmark(b, "superoperator_from_choi", true) }

func benchmarkCall(name string, cgo bool, a []qinfo.Complex[float64], ints []float64) func() error {
	if name == "bloch_vector" {
		f := qinfo.BlochVector[float64]
		if cgo {
			f = BlochVector
		}
		return func() error { _, e := f(a); return e }
	}
	d := int(ints[0])
	out := make([]qinfo.Complex[float64], len(a))
	f := qinfo.SuperoperatorFromChoi[float64]
	if cgo {
		f = SuperoperatorFromChoi
	}
	return func() error { return f(d, a, out) }
}
