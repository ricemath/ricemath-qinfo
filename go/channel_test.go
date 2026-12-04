package qinfo

import (
	"errors"
	"math"
	"testing"
)

// Given the reference tables, when each channel API runs, then O/X bounds and error names hold.
func TestApplyKrausReplay(t *testing.T) {
	channelReplay[float64](t)
	channelReplay[float32](t)
	replayGateFidelity[float64](t)
	replayGateFidelity[float32](t)
	replayPauliChannels[float64](t)
	replayPauliChannels[float32](t)
}
func channelReplay[T Float](t *testing.T) {
	t.Helper()
	total := 0
	for j, name := range []string{"qubit_channel_kraus", "apply_kraus", "depolarize"} {
		r := replay(t, replayPath[T](), name, func(v string, i []int, a []T) ([]T, error) {
			if name == "qubit_channel_kraus" {
				out := zeros[T](16)
				n, e := QubitChannelKraus(qubitChannel(v), a[0], out)
				return flat(out[:4*n]), e
			}
			d := i[0]
			out := zeros[T](d * d)
			if name == "depolarize" {
				return flatAfter(out, Depolarize(d, a[0], cm(a[1:]), out))
			}
			k, rho := split(a, max(0, len(a)-2*d*d))
			return flatAfter(out, ApplyKraus(d, cm(k), cm(rho), out, zeros[T](d*d)))
		})
		if r.rows != []int{39, 12, 12}[j] || r.errorRows != []int{3, 3, 2}[j] {
			t.Fatalf("counts: %+v", r)
		}
		total += r.rows
	}
	if total != 63 {
		t.Fatal(total)
	}
}
func replayGateFidelity[T Float](t *testing.T) {
	t.Helper()
	path := "../tests/data/gate_fidelity"
	if is32[T]() {
		path += "_f32"
	}
	path += ".tsv"
	count := 0
	for _, name := range []string{"process_fidelity", "average_gate_fidelity"} {
		r := replay(t, path, name, func(_ string, i []int, a []T) ([]T, error) {
			k, u := split(cm(a), i[1])
			var y T
			var e error
			if name == "process_fidelity" {
				y, e = ProcessFidelity(i[0], k, u)
			} else {
				y, e = AverageGateFidelity(i[0], k, u)
			}
			return []T{y}, e
		})
		count += r.rows
	}
	if count != 380 {
		t.Fatal(count)
	}
}
func replayPauliChannels[T Float](t *testing.T) {
	t.Helper()
	path := "../tests/data/pauli_channels"
	if is32[T]() {
		path += "_f32"
	}
	path += ".tsv"
	count := 0
	for _, name := range []string{"pauli_channel_kraus", "generalized_amplitude_damping_kraus"} {
		r := replay(t, path, name, func(_ string, _ []int, a []T) ([]T, error) {
			out := zeros[T](16)
			var n int
			var e error
			if name == "pauli_channel_kraus" {
				n, e = PauliChannelKraus(a[0], a[1], a[2], out)
			} else {
				n, e = GeneralizedAmplitudeDampingKraus(a[0], a[1], out)
			}
			if e == nil {
				if n != 4 {
					t.Fatal(n)
				}
				completeKraus(t, out)
			}
			return flat(out), e
		})
		count += r.rows
	}
	if count != 33 {
		t.Fatal(count)
	}
}
func flatAfter[T Float](out []Complex[T], err error) ([]T, error) { return flat(out), err }
func nearMatrix[T Float](t *testing.T, a, b []Complex[T], k float64) {
	t.Helper()
	if len(a) != len(b) {
		t.Fatal("lengths")
	}
	for i, z := range a {
		if !closeTo(z.Re, b[i].Re, k) || !closeTo(z.Im, b[i].Im, k) {
			t.Fatalf("entry %d: %v want %v", i, z, b[i])
		}
	}
}
func completeKraus[T Float](t *testing.T, k []Complex[T]) {
	t.Helper()
	sum := zeros[T](4)
	for m := 0; m < len(k); m += 4 {
		for i := range 2 {
			for j := range 2 {
				for l := range 2 {
					sum[i*2+j] = sum[i*2+j].Add(k[m+l*2+i].Conj().Mul(k[m+l*2+j]))
				}
			}
		}
	}
	nearMatrix(t, sum, []Complex[T]{ComplexOne[T](), {}, {}, ComplexOne[T]()}, 16)
}
func actionKraus[T Float](t *testing.T, k, rho []Complex[T]) []Complex[T] {
	t.Helper()
	out := zeros[T](4)
	mustOK(t, ApplyKraus(2, k, rho, out, zeros[T](4)))
	return out
}

func TestPauliChannelKrausInvalidInputs(t *testing.T) {
	for _, c := range []struct {
		x, y, z float64
		n       int
		name    string
	}{{math.NaN(), -1, -1, 0, "px"}, {0, math.Inf(1), -1, 0, "py"}, {0, 0, -1, 0, "pz"}, {0.5, 0.5, 0.25, 0, "pz"}, {0, 0, 0, 15, "out"}} {
		out := zeros[float64](c.n + 1)
		for i := range out {
			out[i] = ComplexOne[float64]()
		}
		_, e := PauliChannelKraus(c.x, c.y, c.z, out[:c.n])
		var bad *InvalidInputError
		if !errors.As(e, &bad) || bad.Name != c.name {
			t.Fatalf("%+v: %v", c, e)
		}
		for _, z := range out {
			if z != ComplexOne[float64]() {
				t.Fatal("output changed on error")
			}
		}
	}
}

// Given standard channels, when applied, then Kraus completeness, trace and gate formulas hold.
func TestAverageGateFidelityDepolarizeProperties(t *testing.T) {
	channelProperties[float64](t)
	channelProperties[float32](t)
}
func channelProperties[T Float](t *testing.T) {
	t.Helper()
	id := identityMatrix[T](2)
	rho := []Complex[T]{ComplexReal(T(0.5)), NewComplex(T(0.125), T(-0.25)), NewComplex(T(0.125), T(0.25)), ComplexReal(T(0.5))}
	for channel := QubitChannelBitFlip; channel <= QubitChannelPhaseDamping; channel++ {
		for _, p := range []T{0, 0.3, 1} {
			k := zeros[T](16)
			n, e := QubitChannelKraus(channel, p, k)
			mustOK(t, e)
			completeKraus(t, k[:4*n])
			out := actionKraus(t, k[:4*n], rho)
			nearMatrix(t, []Complex[T]{matrixTrace(2, out)}, []Complex[T]{matrixTrace(2, rho)}, 16)
			if channel == QubitChannelDepolarizing {
				want := zeros[T](4)
				mustOK(t, Depolarize(2, p, rho, want))
				nearMatrix(t, out, want, 64)
				pro, e := ProcessFidelity(2, k, id)
				mustOK(t, e)
				if !closeTo(pro, 1-T(T(0.75)*p), 16) {
					t.Fatal(pro)
				}
				avg, e := AverageGateFidelity(2, k, id)
				mustOK(t, e)
				if avg < T(1)/3 || avg > 1 {
					t.Fatal(avg)
				}
			}
		}
	}
	for _, u := range [][]Complex[T]{id, {ComplexOne[T](), {}, {}, NewComplex(T(0), T(1))}, {{}, ComplexOne[T](), ComplexOne[T](), {}}} {
		pro, e := ProcessFidelity(2, u, u)
		mustOK(t, e)
		avg, e := AverageGateFidelity(2, u, u)
		mustOK(t, e)
		if !closeTo(pro, 1, 16) || !closeTo(avg, 1, 16) {
			t.Fatal(pro, avg)
		}
	}
	for _, p := range []T{0, 0.1, 0.3, 1} {
		k, q := zeros[T](16), zeros[T](16)
		for _, c := range []QubitChannel{QubitChannelBitFlip, QubitChannelPhaseFlip, QubitChannelAmplitudeDamping} {
			if c == QubitChannelAmplitudeDamping {
				_, e := GeneralizedAmplitudeDampingKraus(p, T(1), k)
				mustOK(t, e)
			} else {
				x, z := p, T(0)
				if c == QubitChannelPhaseFlip {
					x, z = 0, p
				}
				_, e := PauliChannelKraus(x, T(0), z, k)
				mustOK(t, e)
			}
			n, e := QubitChannelKraus(c, p, q)
			mustOK(t, e)
			nearMatrix(t, actionKraus(t, k, rho), actionKraus(t, q[:4*n], rho), 16)
		}
	}
}
