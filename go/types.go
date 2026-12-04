package qinfo

import "strconv"

// MaxDim is the largest matrix dimension d (d × d entries), a unitless count.
const MaxDim = 64

// Subsystem selects a factor in A × B with basis index i db + k; unitless, no errors.
type Subsystem int

const (
	// SubsystemA selects the first factor of dimension da; unitless, no errors.
	SubsystemA Subsystem = iota
	// SubsystemB selects the second factor of dimension db; unitless, no errors.
	SubsystemB
)

// String returns A or B, or Subsystem(n) for unknown n; unitless, no errors.
func (s Subsystem) String() string {
	if s >= SubsystemA && s <= SubsystemB {
		return [...]string{"A", "B"}[s]
	}
	return "Subsystem(" + strconv.Itoa(int(s)) + ")"
}

// Pauli selects a factor of P0 ⊗ P1 ⊗ …, most significant first; unitless, no errors.
type Pauli int

const (
	// PauliI is [[1,0],[0,1]]; unitless, no errors.
	PauliI Pauli = iota
	// PauliX is [[0,1],[1,0]]; unitless, no errors.
	PauliX
	// PauliY is [[0,-i],[i,0]]; unitless, no errors.
	PauliY
	// PauliZ is [[1,0],[0,-1]]; unitless, no errors.
	PauliZ
)

// String returns I, X, Y or Z, or Pauli(n) for unknown n; unitless, no errors.
func (p Pauli) String() string {
	if p >= PauliI && p <= PauliZ {
		return [...]string{"I", "X", "Y", "Z"}[p]
	}
	return "Pauli(" + strconv.Itoa(int(p)) + ")"
}

// QubitChannel selects a map with probability p ∈ [0,1]; unitless, no errors.
type QubitChannel int

const (
	// QubitChannelBitFlip maps rho to (1-p)rho + p X rho X; unitless, no errors.
	QubitChannelBitFlip QubitChannel = iota
	// QubitChannelPhaseFlip maps rho to (1-p)rho + p Z rho Z; unitless, no errors.
	QubitChannelPhaseFlip
	// QubitChannelBitPhaseFlip maps rho to (1-p)rho + p Y rho Y; unitless, no errors.
	QubitChannelBitPhaseFlip
	// QubitChannelDepolarizing maps rho to (1-p)rho + p Tr(rho)I/2; unitless, no errors.
	QubitChannelDepolarizing
	// QubitChannelAmplitudeDamping decays |1> to |0> with probability p; unitless, no errors.
	QubitChannelAmplitudeDamping
	// QubitChannelPhaseDamping damps phase with probability p; unitless, no errors.
	QubitChannelPhaseDamping
)

// String returns the channel name or QubitChannel(n) for unknown n; unitless, no errors.
func (c QubitChannel) String() string {
	if c >= QubitChannelBitFlip && c <= QubitChannelPhaseDamping {
		return [...]string{"BitFlip", "PhaseFlip", "BitPhaseFlip", "Depolarizing", "AmplitudeDamping", "PhaseDamping"}[c]
	}
	return "QubitChannel(" + strconv.Itoa(int(c)) + ")"
}
