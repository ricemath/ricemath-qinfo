package qinfo

import (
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
			if e != nil {
				return nil, e
			}
			if name == "process_fidelity" || name == "average_gate_fidelity" {
				return []T{out[0].Re}, nil
			}
			if name == "qubit_channel_kraus" || name == "pauli_channel_kraus" || name == "generalized_amplitude_damping_kraus" {
				n *= 4
			}
			if name == "partial_trace_multi" {
				n *= n
			}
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
