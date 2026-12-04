package qinfo

import (
	"errors"
	"math"
	"testing"
)

type replayCall[T Float] func(string, []int, []T) ([]T, error)

// Given reference tables, when channel APIs run, then all O/X bounds and named errors hold.
func TestApplyKrausAverageGateFidelityDepolarizePauliChannelKrausReplay(t *testing.T) {
	replayChannels[float64](t)
	replayChannels[float32](t)
}

func replayChannels[T Float](t *testing.T) {
	replayGroup(t, replayPath[T](), 63, map[string]replayCall[T]{
		"qubit_channel_kraus": replayQubitChannelKraus[T],
		"apply_kraus":         replayApplyKraus[T],
		"depolarize":          replayDepolarize[T],
	})
	replayGroup(t, dataPath[T]("gate_fidelity"), 380, map[string]replayCall[T]{
		"process_fidelity":      replayProcessFidelity[T],
		"average_gate_fidelity": replayAverageGateFidelity[T],
	})
	replayGroup(t, dataPath[T]("pauli_channels"), 33, map[string]replayCall[T]{
		"pauli_channel_kraus":                 replayPauliChannelKraus[T],
		"generalized_amplitude_damping_kraus": replayGeneralizedAmplitudeDampingKraus[T],
	})
}

func replayGroup[T Float](t *testing.T, path string, want int, calls map[string]replayCall[T]) {
	n := 0
	for name, f := range calls {
		n += replay(t, path, name, f).rows
	}
	if n != want {
		t.Fatal(path, n, want)
	}
}
func flatAfter[T Float](out []Complex[T], err error) ([]T, error) { return flat(out), err }
func dataPath[T Float](name string) string {
	return "../tests/data/" + name + map[bool]string{true: "_f32"}[is32[T]()] + ".tsv"
}

// Given invalid probabilities, when checked, then errors.As names the first invalid input.
func TestPauliChannelKrausInvalidInputs(t *testing.T) {
	for _, c := range []struct {
		a    [3]float64
		name string
	}{
		{[3]float64{math.NaN(), -1, -1}, "px"}, {[3]float64{0, math.Inf(1), -1}, "py"}, {[3]float64{0, 0, -1}, "pz"}, {[3]float64{0.5, 0.5, 0.25}, "pz"}, {[3]float64{}, "out"},
	} {
		_, e := PauliChannelKraus(c.a[0], c.a[1], c.a[2], zeros[float64](15))
		var bad *InvalidInputError
		if !errors.As(e, &bad) || bad.Name != c.name {
			t.Fatal(c, e)
		}
	}
}

func replayQubitChannelKraus[T Float](v string, _ []int, a []T) ([]T, error) {
	out := zeros[T](16)
	n, e := QubitChannelKraus(qubitChannel(v), a[0], out)
	return flat(out[:4*n]), e
}

func replayApplyKraus[T Float](_ string, i []int, a []T) ([]T, error) {
	d := i[0]
	k, rho := split(a, max(0, len(a)-2*d*d))
	out := zeros[T](d * d)
	return flatAfter(out, ApplyKraus(d, cm(k), cm(rho), out, zeros[T](d*d)))
}

func replayDepolarize[T Float](_ string, i []int, a []T) ([]T, error) {
	out := zeros[T](i[0] * i[0])
	return flatAfter(out, Depolarize(i[0], a[0], cm(a[1:]), out))
}

func replayProcessFidelity[T Float](_ string, i []int, a []T) ([]T, error) {
	k, u := split(cm(a), i[1])
	y, e := ProcessFidelity(i[0], k, u)
	return []T{y}, e
}

func replayAverageGateFidelity[T Float](_ string, i []int, a []T) ([]T, error) {
	k, u := split(cm(a), i[1])
	y, e := AverageGateFidelity(i[0], k, u)
	return []T{y}, e
}

func replayPauliChannelKraus[T Float](_ string, _ []int, a []T) ([]T, error) {
	out := zeros[T](16)
	_, e := PauliChannelKraus(a[0], a[1], a[2], out)
	return flat(out), e
}

func replayGeneralizedAmplitudeDampingKraus[T Float](_ string, _ []int, a []T) ([]T, error) {
	out := zeros[T](16)
	_, e := GeneralizedAmplitudeDampingKraus(a[0], a[1], out)
	return flat(out), e
}
