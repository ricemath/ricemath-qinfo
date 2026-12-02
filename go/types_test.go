package qinfo

import "testing"

func TestSubsystemPauliQubitChannelTypes(t *testing.T) {
	if MaxDim != 64 || SubsystemA == SubsystemB || PauliX == PauliY || PauliI == PauliZ || QubitChannelBitFlip == QubitChannelPhaseDamping {
		t.Fatal("shared types")
	}
	for i, want := range []string{"A", "B"} {
		if Subsystem(i).String() != want {
			t.Fatal("subsystem name")
		}
	}
	for i, want := range []string{"I", "X", "Y", "Z"} {
		if Pauli(i).String() != want {
			t.Fatal("Pauli name")
		}
	}
	for i, want := range []string{"BitFlip", "PhaseFlip", "BitPhaseFlip", "Depolarizing", "AmplitudeDamping", "PhaseDamping"} {
		if QubitChannel(i).String() != want {
			t.Fatal("channel name")
		}
	}
	if Subsystem(-1).String() != "Subsystem(-1)" || Pauli(4).String() != "Pauli(4)" || QubitChannel(6).String() != "QubitChannel(6)" {
		t.Fatal("unknown enum names")
	}
}
