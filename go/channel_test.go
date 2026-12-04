package qinfo

import (
	"errors"
	"math"
	"testing"
)

// Given reference tables, when channel functions run, then O/X bounds and named errors hold.
func TestApplyKrausAverageGateFidelityDepolarizePauliChannelKrausReplay(t *testing.T) {
	replayChannels[float64](t)
	replayChannels[float32](t)
}

func replayChannels[T Float](t *testing.T) {
	for _, group := range []struct {
		path  string
		names []string
		count int
	}{
		{replayPath[T](), []string{"qubit_channel_kraus", "apply_kraus", "depolarize"}, 63},
		{dataPath[T]("gate_fidelity"), []string{"process_fidelity", "average_gate_fidelity"}, 380},
		{dataPath[T]("pauli_channels"), []string{"pauli_channel_kraus", "generalized_amplitude_damping_kraus"}, 33},
	} {
		count := 0
		for _, name := range group.names {
			r := replay(t, group.path, name, func(v string, i []int, a []T) ([]T, error) {
				out := zeros[T](16)
				switch name {
				case "qubit_channel_kraus":
					n, e := QubitChannelKraus(qubitChannel(v), a[0], out)
					return flat(out[:4*n]), e
				case "pauli_channel_kraus":
					_, e := PauliChannelKraus(a[0], a[1], a[2], out)
					return flat(out), e
				case "generalized_amplitude_damping_kraus":
					_, e := GeneralizedAmplitudeDampingKraus(a[0], a[1], out)
					return flat(out), e
				case "process_fidelity", "average_gate_fidelity":
					k, u := split(cm(a), i[1])
					f := ProcessFidelity[T]
					if name == "average_gate_fidelity" {
						f = AverageGateFidelity[T]
					}
					y, e := f(i[0], k, u)
					return []T{y}, e
				default:
					d := i[0]
					out = zeros[T](d * d)
					if name == "depolarize" {
						return flatAfter(out, Depolarize(d, a[0], cm(a[1:]), out))
					}
					k, rho := split(a, max(0, len(a)-2*d*d))
					return flatAfter(out, ApplyKraus(d, cm(k), cm(rho), out, zeros[T](d*d)))
				}
			})
			count += r.rows
		}
		if count != group.count {
			t.Fatal(count, group.count)
		}
	}
}
func flatAfter[T Float](out []Complex[T], err error) ([]T, error) { return flat(out), err }
func dataPath[T Float](name string) string {
	if is32[T]() {
		name += "_f32"
	}
	return "../tests/data/" + name + ".tsv"
}

// Given invalid probabilities and a short output, when checked, then the first invalid input is named.
func TestPauliChannelKrausInvalidInputs(t *testing.T) {
	for _, c := range []struct {
		x, y, z float64
		n       int
		name    string
	}{
		{math.NaN(), -1, -1, 0, "px"}, {0, math.Inf(1), -1, 0, "py"}, {0, 0, -1, 0, "pz"}, {0.5, 0.5, 0.25, 0, "pz"}, {0, 0, 0, 15, "out"},
	} {
		_, e := PauliChannelKraus(c.x, c.y, c.z, zeros[float64](c.n))
		var bad *InvalidInputError
		if !errors.As(e, &bad) || bad.Name != c.name {
			t.Fatal(c, e)
		}
	}
}
