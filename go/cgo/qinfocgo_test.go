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
	name                 string
	go64, c64, go32, c32 any
}

var entries = []entry{
	{"hermitian_eigenvalues", qinfo.HermitianEigenvalues[float64], HermitianEigenvalues, qinfo.HermitianEigenvalues[float32], HermitianEigenvaluesF32},
	{"hermitian_eigen", qinfo.HermitianEigen[float64], HermitianEigen, qinfo.HermitianEigen[float32], HermitianEigenF32},
	{"psd_sqrt", qinfo.PsdSqrt[float64], PsdSqrt, qinfo.PsdSqrt[float32], PsdSqrtF32},
	{"density_from_ket", qinfo.DensityFromKet[float64], DensityFromKet, qinfo.DensityFromKet[float32], DensityFromKetF32},
	{"purity", qinfo.Purity[float64], Purity, qinfo.Purity[float32], PurityF32},
	{"kron", qinfo.Kron[float64], Kron, qinfo.Kron[float32], KronF32},
	{"partial_trace", qinfo.PartialTrace[float64], PartialTrace, qinfo.PartialTrace[float32], PartialTraceF32},
	{"partial_transpose", qinfo.PartialTranspose[float64], PartialTranspose, qinfo.PartialTranspose[float32], PartialTransposeF32},
	{"negativity", qinfo.Negativity[float64], Negativity, qinfo.Negativity[float32], NegativityF32},
	{"log_negativity", qinfo.LogNegativity[float64], LogNegativity, qinfo.LogNegativity[float32], LogNegativityF32},
	{"shannon_entropy", qinfo.ShannonEntropy[float64], ShannonEntropy, qinfo.ShannonEntropy[float32], ShannonEntropyF32},
	{"von_neumann_entropy", qinfo.VonNeumannEntropy[float64], VonNeumannEntropy, qinfo.VonNeumannEntropy[float32], VonNeumannEntropyF32},
	{"renyi_entropy", qinfo.RenyiEntropy[float64], RenyiEntropy, qinfo.RenyiEntropy[float32], RenyiEntropyF32},
	{"relative_entropy", qinfo.RelativeEntropy[float64], RelativeEntropy, qinfo.RelativeEntropy[float32], RelativeEntropyF32},
	{"fidelity", qinfo.Fidelity[float64], Fidelity, qinfo.Fidelity[float32], FidelityF32},
	{"trace_distance", qinfo.TraceDistance[float64], TraceDistance, qinfo.TraceDistance[float32], TraceDistanceF32},
	{"bures_distance", qinfo.BuresDistance[float64], BuresDistance, qinfo.BuresDistance[float32], BuresDistanceF32},
	{"concurrence", qinfo.Concurrence[float64], Concurrence, qinfo.Concurrence[float32], ConcurrenceF32},
	{"entanglement_of_formation", qinfo.EntanglementOfFormation[float64], EntanglementOfFormation, qinfo.EntanglementOfFormation[float32], EntanglementOfFormationF32},
	{"bloch_vector", qinfo.BlochVector[float64], BlochVector, qinfo.BlochVector[float32], BlochVectorF32},
	{"density_from_bloch", qinfo.DensityFromBloch[float64], DensityFromBloch, qinfo.DensityFromBloch[float32], DensityFromBlochF32},
	{"pauli_expectation", qinfo.PauliExpectation[float64], PauliExpectation, qinfo.PauliExpectation[float32], PauliExpectationF32},
	{"qubit_channel_kraus", qinfo.QubitChannelKraus[float64], QubitChannelKraus, qinfo.QubitChannelKraus[float32], QubitChannelKrausF32},
	{"apply_kraus", qinfo.ApplyKraus[float64], ApplyKraus, qinfo.ApplyKraus[float32], ApplyKrausF32},
	{"depolarize", qinfo.Depolarize[float64], Depolarize, qinfo.Depolarize[float32], DepolarizeF32},
	{"choi_from_kraus", qinfo.ChoiFromKraus[float64], ChoiFromKraus, qinfo.ChoiFromKraus[float32], ChoiFromKrausF32},
	{"superoperator_from_kraus", qinfo.SuperoperatorFromKraus[float64], SuperoperatorFromKraus, qinfo.SuperoperatorFromKraus[float32], SuperoperatorFromKrausF32},
	{"ptm_from_kraus", qinfo.PtmFromKraus[float64], PtmFromKraus, qinfo.PtmFromKraus[float32], PtmFromKrausF32},
	{"kraus_from_choi", qinfo.KrausFromChoi[float64], KrausFromChoi, qinfo.KrausFromChoi[float32], KrausFromChoiF32},
	{"haar_state", qinfo.HaarState[float64], HaarState, qinfo.HaarState[float32], HaarStateF32},
	{"haar_unitary", qinfo.HaarUnitary[float64], HaarUnitary, qinfo.HaarUnitary[float32], HaarUnitaryF32},
	{"gell_mann_vector", qinfo.GellMannVector[float64], GellMannVector, qinfo.GellMannVector[float32], GellMannVectorF32},
	{"density_from_gell_mann", qinfo.DensityFromGellMann[float64], DensityFromGellMann, qinfo.DensityFromGellMann[float32], DensityFromGellMannF32},
	{"pauli_channel_kraus", qinfo.PauliChannelKraus[float64], PauliChannelKraus, qinfo.PauliChannelKraus[float32], PauliChannelKrausF32},
	{"generalized_amplitude_damping_kraus", qinfo.GeneralizedAmplitudeDampingKraus[float64], GeneralizedAmplitudeDampingKraus, qinfo.GeneralizedAmplitudeDampingKraus[float32], GeneralizedAmplitudeDampingKrausF32},
	{"process_fidelity", qinfo.ProcessFidelity[float64], ProcessFidelity, qinfo.ProcessFidelity[float32], ProcessFidelityF32},
	{"average_gate_fidelity", qinfo.AverageGateFidelity[float64], AverageGateFidelity, qinfo.AverageGateFidelity[float32], AverageGateFidelityF32},
	{"partial_trace_multi", qinfo.PartialTraceMulti[float64], PartialTraceMulti, qinfo.PartialTraceMulti[float32], PartialTraceMultiF32},
	{"permute_subsystems", qinfo.PermuteSubsystems[float64], PermuteSubsystems, qinfo.PermuteSubsystems[float32], PermuteSubsystemsF32},
	{"concurrence_pure", qinfo.ConcurrencePure[float64], ConcurrencePure, qinfo.ConcurrencePure[float32], ConcurrencePureF32},
	{"i_concurrence", qinfo.IConcurrence[float64], IConcurrence, qinfo.IConcurrence[float32], IConcurrenceF32},
	{"conditional_entropy", qinfo.ConditionalEntropy[float64], ConditionalEntropy, qinfo.ConditionalEntropy[float32], ConditionalEntropyF32},
	{"mutual_information", qinfo.MutualInformation[float64], MutualInformation, qinfo.MutualInformation[float32], MutualInformationF32},
	{"hilbert_schmidt_distance", qinfo.HilbertSchmidtDistance[float64], HilbertSchmidtDistance, qinfo.HilbertSchmidtDistance[float32], HilbertSchmidtDistanceF32},
	{"jensen_shannon_divergence", qinfo.JensenShannonDivergence[float64], JensenShannonDivergence, qinfo.JensenShannonDivergence[float32], JensenShannonDivergenceF32},
	{"realign", qinfo.Realign[float64], Realign, qinfo.Realign[float32], RealignF32},
	{"ccnr_norm", qinfo.CcnrNorm[float64], CcnrNorm, qinfo.CcnrNorm[float32], CcnrNormF32},
	{"superoperator_from_choi", qinfo.SuperoperatorFromChoi[float64], SuperoperatorFromChoi, qinfo.SuperoperatorFromChoi[float32], SuperoperatorFromChoiF32},
	{"choi_from_superoperator", qinfo.ChoiFromSuperoperator[float64], ChoiFromSuperoperator, qinfo.ChoiFromSuperoperator[float32], ChoiFromSuperoperatorF32},
	{"trace_preserving_defect", qinfo.TracePreservingDefect[float64], TracePreservingDefect, qinfo.TracePreservingDefect[float32], TracePreservingDefectF32},
	{"unital_defect", qinfo.UnitalDefect[float64], UnitalDefect, qinfo.UnitalDefect[float32], UnitalDefectF32},
	{"stinespring_from_kraus", qinfo.StinespringFromKraus[float64], StinespringFromKraus, qinfo.StinespringFromKraus[float32], StinespringFromKrausF32},
	{"kraus_from_stinespring", qinfo.KrausFromStinespring[float64], KrausFromStinespring, qinfo.KrausFromStinespring[float32], KrausFromStinespringF32},
	{"complementary_channel", qinfo.ComplementaryChannel[float64], ComplementaryChannel, qinfo.ComplementaryChannel[float32], ComplementaryChannelF32},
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
	out := make([]qinfo.Complex[T], max(16, max(d*d*d*d, d*d*db*db)))
	w := make([]qinfo.Complex[T], max(64, 4*max(d*d*d*d, d*d*db*db)))
	vals := make([]T, d)
	realArgs := make([]T, len(a))
	for i, v := range a {
		realArgs[i] = T(v)
	}
	split := min(len(z), d*d)
	r, s := z[:split], z[split:]
	sub := qinfo.SubsystemA
	if variant == "B" {
		sub = qinfo.SubsystemB
	}
	switch name {
	case "hermitian_eigenvalues":
		return []any{d, z, vals, w}, vals
	case "hermitian_eigen":
		return []any{d, z, vals, out, w}, vals
	case "psd_sqrt":
		return []any{d, z, out[:d*d], w}, out[:d*d]
	case "density_from_ket":
		return []any{d, z, out[:d*d]}, out[:d*d]
	case "purity":
		return []any{d, z}, nil
	case "kron":
		return []any{d, r, db, s, out[:d*d*db*db]}, out[:d*d*db*db]
	case "partial_trace":
		n := d
		if sub == qinfo.SubsystemB {
			n = db
		}
		return []any{d, db, sub, z, out[:n*n]}, out[:n*n]
	case "partial_transpose":
		return []any{d, db, sub, z, out[:d*d*db*db]}, out[:d*d*db*db]
	case "negativity", "log_negativity":
		return []any{d, db, z, w}, nil
	case "shannon_entropy":
		return []any{realArgs}, nil
	case "von_neumann_entropy":
		return []any{d, z, w}, nil
	case "renyi_entropy":
		return []any{d, T(a[0]), complexValues[T](a[1:]), w}, nil
	case "relative_entropy", "fidelity", "trace_distance", "bures_distance":
		return []any{d, r, s, w}, nil

	}
	return channelArguments[T](name, variant, ints, a)
}

func invokeFixture[T qinfo.Float](e entry, f any, variant string, ints, a []float64) ([]float64, error) {
	inputs, output := arguments[T](e.name, variant, ints, a)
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
	if e.name == "qubit_channel_kraus" {
		n := results[0].Interface().(int)
		output = inputs[2].([]qinfo.Complex[T])[:4*n]
	}
	if e.name == "kraus_from_choi" {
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
		return []float64{v.Field(0).Convert(reflect.TypeFor[float64]()).Float(), v.Field(1).Convert(reflect.TypeFor[float64]()).Float()}
	default:
		return []float64{v.Convert(reflect.TypeFor[float64]()).Float()}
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
		var e entry
		for _, v := range entries {
			if v.name == name {
				e = v
				break
			}
		}
		if e.name == "" {
			t.Fatal("unwrapped function", name)
		}
		a, ints := numbers(row[table.Col("args")]), numbers(row[table.Col("ints")])
		f, g := e.go64, e.c64
		if suffix != "" {
			f, g = e.go32, e.c32
		}
		y, ge := invokeFixture[T](e, f, row[table.Col("variant")], ints, a)
		z, ce := invokeFixture[T](e, g, row[table.Col("variant")], ints, a)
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
				var bad *qinfo.InvalidInputError
				name := "rho"
				if id%2 == 0 {
					name = "d"
				}
				if !errors.As(e, &bad) || bad.Name != name {
					t.Error(id, e)
				}
			}
		}()
	}
	wg.Wait()
}

func benchmark(b *testing.B, name string, f any) {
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
		inputs, _ := arguments[float64](name, row[table.Col("variant")], numbers(row[table.Col("ints")]), numbers(row[table.Col("args")]))
		args := make([]reflect.Value, len(inputs))
		for i, v := range inputs {
			args[i] = reflect.ValueOf(v)
		}
		fun := reflect.ValueOf(f)
		b.ResetTimer()
		for b.Loop() {
			r := fun.Call(args)
			if !r[len(r)-1].IsNil() {
				b.Fatal(r[len(r)-1].Interface())
			}
		}
		return
	}
	b.Fatal("no benchmark row", name)
}

func BenchmarkBlochVectorGo(b *testing.B)  { benchmark(b, "bloch_vector", qinfo.BlochVector[float64]) }
func BenchmarkBlochVectorCgo(b *testing.B) { benchmark(b, "bloch_vector", BlochVector) }
func BenchmarkSuperoperatorFromChoiGo(b *testing.B) {
	benchmark(b, "superoperator_from_choi", qinfo.SuperoperatorFromChoi[float64])
}

func BenchmarkSuperoperatorFromChoiCgo(b *testing.B) {
	benchmark(b, "superoperator_from_choi", SuperoperatorFromChoi)
}

func channelArguments[T qinfo.Float](name, variant string, ints, a []float64) ([]any, any) {
	d := 0
	if len(ints) > 0 {
		d = int(ints[0])
	}
	z := complexValues[T](a)
	out := make([]qinfo.Complex[T], max(16, d*d*d*d))
	w := make([]qinfo.Complex[T], max(64, 4*d*d*d*d))
	var vals []T
	realArgs := make([]T, len(a))
	for i, v := range a {
		realArgs[i] = T(v)
	}
	var split int

	switch name {
	case "concurrence", "entanglement_of_formation":
		return []any{z, w}, nil
	case "bloch_vector":
		return []any{z}, nil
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
		split = max(0, len(z)-d*d)
		return []any{d, z[:split], z[split:], out[:d*d], w}, out[:d*d]
	case "depolarize":
		return []any{d, T(a[0]), complexValues[T](a[1:]), out[:d*d]}, out[:d*d]
	case "choi_from_kraus", "superoperator_from_kraus", "superoperator_from_choi":
		return []any{d, z, out[:d*d*d*d]}, out[:d*d*d*d]
	case "ptm_from_kraus":
		vals = make([]T, 1<<(4*d))
		return []any{d, z, vals, w}, vals
	case "kraus_from_choi":
		return []any{d, z, out, w}, out
	case "haar_state":
		return []any{d, realArgs, out[:d]}, out[:d]
	case "haar_unitary":
		return []any{d, realArgs, out[:d*d]}, out[:d*d]
	}
	panic(name)
}
