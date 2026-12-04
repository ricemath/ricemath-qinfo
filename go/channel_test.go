package qinfo

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-qinfo-rust/go/internal/fixture"
)

type replayCall[T Float] func(string, []int, []T, []Complex[T]) (int, error)

// Given reference tables, when channel APIs run, then every O/X bound and named error holds.
func TestApplyKrausAverageGateFidelityDepolarizePauliChannelKrausReplay(t *testing.T) {
	replayChannels[float64](t)
	replayChannels[float32](t)
	replayComposite[float64](t)
	replayComposite[float32](t)
}

func replayChannels[T Float](t *testing.T) {
	replayGroup(t, replayPath[T](), 63, map[string]replayCall[T]{
		"qubit_channel_kraus": func(v string, _ []int, a []T, o []Complex[T]) (int, error) {
			return QubitChannelKraus(qubitChannel(v), a[0], o)
		},
		"apply_kraus": func(_ string, i []int, a []T, o []Complex[T]) (int, error) {
			return i[0] * i[0], ApplyKraus(i[0], cm(a[:max(0, len(a)-2*i[0]*i[0])]), cm(a[max(0, len(a)-2*i[0]*i[0]):]), o, zeros[T](i[0]*i[0]))
		},
		"depolarize": func(_ string, i []int, a []T, o []Complex[T]) (int, error) {
			return i[0] * i[0], Depolarize(i[0], a[0], cm(a[1:]), o)
		},
	})
	replayGroup(t, dataPath[T]("gate_fidelity"), 380, map[string]replayCall[T]{
		"process_fidelity": func(_ string, i []int, a []T, o []Complex[T]) (int, error) {
			y, e := ProcessFidelity(i[0], cm(a[:min(len(a), 2*i[1])]), cm(a[min(len(a), 2*i[1]):]))
			o[0] = ComplexReal(y)
			return 1, e
		},
		"average_gate_fidelity": func(_ string, i []int, a []T, o []Complex[T]) (int, error) {
			y, e := AverageGateFidelity(i[0], cm(a[:min(len(a), 2*i[1])]), cm(a[min(len(a), 2*i[1]):]))
			o[0] = ComplexReal(y)
			return 1, e
		},
	})
	replayGroup(t, dataPath[T]("pauli_channels"), 33, map[string]replayCall[T]{
		"pauli_channel_kraus": func(_ string, _ []int, a []T, o []Complex[T]) (int, error) {
			return PauliChannelKraus(a[0], a[1], a[2], o)
		},
		"generalized_amplitude_damping_kraus": func(_ string, _ []int, a []T, o []Complex[T]) (int, error) {
			return GeneralizedAmplitudeDampingKraus(a[0], a[1], o)
		},
	})
}

func replayGroup[T Float](t *testing.T, path string, want int, calls map[string]replayCall[T]) {
	table, e := fixture.Read(path)
	mustOK(t, e)
	count := 0
	for name, f := range calls {
		next := 0
		r := replay(t, path, name, func(v string, i []int, a []T) ([]T, error) {
			for table.Rows[next][table.Col("function")] != name {
				next++
			}
			size := 4096
			if table.Rows[next][table.Col("case")] == "out-short" {
				size = 3
			}
			next++
			out := zeros[T](size)
			n, e := f(v, i, a, out)
			if e == nil && (name == "pauli_channel_kraus" || name == "generalized_amplitude_damping_kraus") {
				if n != 4 {
					t.Fatalf("%s returned %d operators, want 4", name, n)
				}
				completeChannel(t, out[:4*n])
			}
			if e != nil || name == "process_fidelity" || name == "average_gate_fidelity" {
				return []T{out[0].Re}, e
			}
			n *= max(1, map[string]int{"qubit_channel_kraus": 4, "pauli_channel_kraus": 4, "generalized_amplitude_damping_kraus": 4, "partial_trace_multi": n}[name])
			return flat(out[:n]), nil
		})
		count += r.rows
	}
	if count != want {
		t.Fatal(path, count, want)
	}
}

func dataPath[T Float](name string) string {
	return "../tests/data/" + name + map[bool]string{true: "_f32"}[is32[T]()] + ".tsv"
}

// Given each qubit channel, when applied, then completeness and trace preservation hold.
func TestApplyKrausDepolarizeRouteP(t *testing.T) {
	channelProperties[float64](t)
	channelProperties[float32](t)
}

func channelProperties[T Float](t *testing.T) {
	z, one, h := ComplexZero[T](), ComplexOne[T](), ComplexReal(T(0.5))
	off := NewComplex(T(0.125), T(-0.25))
	states := [][]Complex[T]{{one, z, z, z}, {h, h, h, h}, {h, off, off.Conj(), h}}
	for channel := QubitChannelBitFlip; channel <= QubitChannelPhaseDamping; channel++ {
		for _, p := range []T{0, 0.3, 1} {
			k := zeros[T](16)
			n, e := QubitChannelKraus(channel, p, k)
			mustOK(t, e)
			want := 2
			if channel == QubitChannelDepolarizing {
				want = 4
			}
			if n != want {
				t.Fatalf("%v: count %d, want %d", channel, n, want)
			}
			completeChannel(t, k[:4*n])
			for _, rho := range states {
				out := channelAction(t, k[:4*n], rho)
				channelNear(t, []Complex[T]{out[0].Add(out[3])}, []Complex[T]{rho[0].Add(rho[3])}, 16)
				dep := zeros[T](4)
				if channel == QubitChannelDepolarizing {
					mustOK(t, Depolarize(2, p, rho, dep))
					channelNear(t, out, dep, 64)
				}
				mustOK(t, Depolarize(2, 0, rho, dep))
				channelBits(t, dep, rho)
			}
			_, e = QubitChannelKraus(channel, T(1.5), k)
			channelError(t, e, "p")
		}
	}
	channelError(t, Depolarize(2, T(1.5), states[0], zeros[T](4)), "p")
}

func channelAction[T Float](t *testing.T, k, rho []Complex[T]) []Complex[T] {
	t.Helper()
	out := zeros[T](4)
	mustOK(t, ApplyKraus(2, k, rho, out, zeros[T](4)))
	return out
}

func completeChannel[T Float](t *testing.T, k []Complex[T]) {
	t.Helper()
	sum := zeros[T](4)
	for at := range 4 {
		i, j := at/2, at%2
		for m := 0; m < len(k); m += 4 {
			for row := range 2 {
				sum[at] = sum[at].Add(k[m+2*row+i].Conj().Mul(k[m+2*row+j]))
			}
		}
	}
	channelNear(t, sum, []Complex[T]{ComplexOne[T](), {}, {}, ComplexOne[T]()}, 16)
}

func channelNear[T Float](t *testing.T, got, want []Complex[T], factor float64) {
	t.Helper()
	if len(got) != len(want) {
		t.Fatalf("lengths %d != %d", len(got), len(want))
	}
	for i, g := range got {
		if !closeTo(g.Re, want[i].Re, factor) || !closeTo(g.Im, want[i].Im, factor) {
			t.Fatalf("entry %d: %v, want %v", i, g, want[i])
		}
	}
}

func channelBits[T Float](t *testing.T, got, want []Complex[T]) {
	t.Helper()
	if len(got) != len(want) {
		t.Fatalf("lengths %d != %d", len(got), len(want))
	}
	wantFlat := flat(want)
	for i, g := range flat(got) {
		if math.Float64bits(float64(g)) != math.Float64bits(float64(wantFlat[i])) {
			t.Fatalf("component %d: bits differ", i)
		}
	}
}

func channelError(t *testing.T, e error, name string) {
	t.Helper()
	var bad *InvalidInputError
	if !errors.As(e, &bad) || bad.Name != name {
		t.Fatalf("error %v, want InvalidInput:%s", e, name)
	}
}

// Given equivalent channel definitions, when evaluated, then Pauli and GAD actions agree.
func TestPauliChannelKrausGeneralizedAmplitudeDampingKrausProperties(t *testing.T) {
	pauliProperties[float64](t)
	pauliProperties[float32](t)
}

func pauliProperties[T Float](t *testing.T) {
	rho := cm([]T{0.5, 0, 0.125, -0.25, 0.125, 0.25, 0.5, 0})
	k, q := zeros[T](16), zeros[T](16)
	for _, p := range []T{0, 0.1, 0.3, 1} {
		for _, c := range []struct {
			px, pz T
			kind   QubitChannel
		}{{p, 0, QubitChannelBitFlip}, {0, p, QubitChannelPhaseFlip}} {
			_, e := PauliChannelKraus(c.px, T(0), c.pz, k)
			mustOK(t, e)
			completeChannel(t, k)
			n, e := QubitChannelKraus(c.kind, p, q)
			mustOK(t, e)
			channelNear(t, channelAction(t, k, rho), channelAction(t, q[:4*n], rho), 16)
		}
		_, e := GeneralizedAmplitudeDampingKraus(p, T(1), k)
		mustOK(t, e)
		_, e = QubitChannelKraus(QubitChannelAmplitudeDamping, p, q)
		mustOK(t, e)
		channelNear(t, k[:8], q[:8], 16)
		channelNear(t, k[8:], zeros[T](8), 16)
		for _, gamma := range []T{0, 0.3, 1} {
			_, e := GeneralizedAmplitudeDampingKraus(gamma, p, k)
			mustOK(t, e)
			completeChannel(t, k)
			fixed := []Complex[T]{ComplexReal(p), {}, {}, ComplexReal(1 - p)}
			channelNear(t, channelAction(t, k, fixed), fixed, 16)
		}
	}
	_, e := PauliChannelKraus(T(0), T(0), T(0), k[:15])
	channelError(t, e, "out")
	_, e = GeneralizedAmplitudeDampingKraus(T(0), T(0), k[:15])
	channelError(t, e, "out")
}

// Given target unitaries and depolarizing channels, when fidelity runs, then known values hold.
func TestAverageGateFidelityChannelProperties(t *testing.T) {
	gateProperties[float64](t)
	gateProperties[float32](t)
}

func gateProperties[T Float](t *testing.T) {
	one, z := ComplexOne[T](), ComplexZero[T]()
	identity := []Complex[T]{one, z, z, one}
	for _, u := range [][]Complex[T]{identity, {one, z, z, NewComplex(T(0), T(1))}, {z, one, one, z}} {
		pro, e := ProcessFidelity(2, u, u)
		mustOK(t, e)
		avg, e := AverageGateFidelity(2, u, u)
		mustOK(t, e)
		if !closeTo(pro, T(1), 16) || !closeTo(avg, T(1), 16) {
			t.Fatal("unitary self fidelity", pro, avg)
		}
	}
	for _, p := range []T{0, 0.1, 0.5, 1} {
		k := zeros[T](16)
		_, e := QubitChannelKraus(QubitChannelDepolarizing, p, k)
		mustOK(t, e)
		pro, e := ProcessFidelity(2, k, identity)
		mustOK(t, e)
		avg, e := AverageGateFidelity(2, k, identity)
		mustOK(t, e)
		if !closeTo(pro, 1-T(T(0.75)*p), 16) || avg < T(1)/3 || avg > 1 {
			t.Fatal("depolarizing fidelity", pro, avg)
		}
	}
}

// Given the same channel inputs, when both precisions run, then Kraus operators and actions agree.
func TestApplyKrausDepolarizeF32AgreesWithF64(t *testing.T) {
	rho := cm([]float64{0.5, 0, 0.125, -0.25, 0.125, 0.25, 0.5, 0})
	rho32 := cm([]float32{0.5, 0, 0.125, -0.25, 0.125, 0.25, 0.5, 0})
	for c := QubitChannelBitFlip; c <= QubitChannelPhaseDamping; c++ {
		for _, p := range []float32{0, 0.3, 1} {
			k, k32 := zeros[float64](16), zeros[float32](16)
			n, e := QubitChannelKraus(c, float64(p), k)
			mustOK(t, e)
			n32, e := QubitChannelKraus(c, p, k32)
			mustOK(t, e)
			if n != n32 {
				t.Fatal("count differs between precisions")
			}
			channelCrossPrecision(t, k32, k)
			channelCrossPrecision(t, channelAction(t, k32[:4*n], rho32), channelAction(t, k[:4*n], rho))
			a, b := zeros[float64](4), zeros[float32](4)
			mustOK(t, Depolarize(2, float64(p), rho, a))
			mustOK(t, Depolarize(2, p, rho32, b))
			channelCrossPrecision(t, b, a)
		}
	}
}

func channelCrossPrecision(t *testing.T, narrow []Complex[float32], wide []Complex[float64]) {
	t.Helper()
	want := zeros[float32](len(wide))
	for i, v := range wide {
		want[i] = NewComplex(float32(v.Re), float32(v.Im))
	}
	channelNear(t, narrow, want, 64)
}

// Given invalid probabilities, when PauliChannelKraus runs, then errors.As names the first Rust argument.
func TestPauliChannelKrausValidationOrder(t *testing.T) {
	pauliValidation[float64](t)
	pauliValidation[float32](t)
}

func pauliValidation[T Float](t *testing.T) {
	nan, inf := T(math.NaN()), T(math.Inf(1))
	for _, c := range []struct {
		px, py, pz T
		name       string
	}{
		{nan, nan, nan, "px"},
		{inf, 0, 0, "px"},
		{-1, -1, -1, "px"},
		{0, nan, nan, "py"},
		{0, inf, 0, "py"},
		{0, -1, -1, "py"},
		{0, 0, nan, "pz"},
		{0, 0, inf, "pz"},
		{0, 0, -1, "pz"},
		{2, 0, 0, "px"},
		{0, 2, 0, "py"},
		{0, 0, 2, "pz"},
		{0.5, 0.5, 0.25, "pz"},
	} {
		out := []Complex[T]{NewComplex(T(7), T(-3))}
		n, e := PauliChannelKraus(c.px, c.py, c.pz, out)
		channelError(t, e, c.name)
		if n != 0 {
			t.Fatal("invalid call returned operators", n)
		}
		channelBits(t, out, []Complex[T]{NewComplex(T(7), T(-3))})
	}
	_, e := PauliChannelKraus(T(0), T(0), T(0), zeros[T](15))
	channelError(t, e, "out")
}
