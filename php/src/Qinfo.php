<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_qinfo.h.

declare(strict_types=1);

namespace RiceMath\Qinfo;

/** The functions of the C library as static methods. */
final class Qinfo
{
    /** Return the version of the native library. */
    public static function version(): string
    {
        return Core::version(); // rm_qinfo_version
    }

    /** Call rm_qinfo_hermitian_eigenvalues (double precision). */
    public static function hermitianEigenvalues(int $d, array $a): array
    {
        $o = Core::call('rm_qinfo_hermitian_eigenvalues', false, [
            ['size', 'd', $d],
            ['cin', 'a', $a],
            ['rout', 'values'],
            ['cout', 'work'],
        ]);

        return $o['arrays']['values'];
    }

    /** Call rm_qinfo_hermitian_eigenvalues_f32 (single precision). */
    public static function hermitianEigenvaluesF32(int $d, array $a): array
    {
        $o = Core::call('rm_qinfo_hermitian_eigenvalues_f32', true, [
            ['size', 'd', $d],
            ['cin', 'a', $a],
            ['rout', 'values'],
            ['cout', 'work'],
        ]);

        return $o['arrays']['values'];
    }

    /** Call rm_qinfo_hermitian_eigen (double precision). */
    public static function hermitianEigen(int $d, array $a): Eigen
    {
        $o = Core::call('rm_qinfo_hermitian_eigen', false, [
            ['size', 'd', $d],
            ['cin', 'a', $a],
            ['rout', 'values'],
            ['cout', 'vectors'],
            ['cout', 'work'],
        ]);

        return new Eigen($o['arrays']['values'], $o['arrays']['vectors']);
    }

    /** Call rm_qinfo_hermitian_eigen_f32 (single precision). */
    public static function hermitianEigenF32(int $d, array $a): Eigen
    {
        $o = Core::call('rm_qinfo_hermitian_eigen_f32', true, [
            ['size', 'd', $d],
            ['cin', 'a', $a],
            ['rout', 'values'],
            ['cout', 'vectors'],
            ['cout', 'work'],
        ]);

        return new Eigen($o['arrays']['values'], $o['arrays']['vectors']);
    }

    /** Call rm_qinfo_psd_sqrt (double precision). */
    public static function psdSqrt(int $d, array $a): array
    {
        $o = Core::call('rm_qinfo_psd_sqrt', false, [
            ['size', 'd', $d],
            ['cin', 'a', $a],
            ['cout', 'out'],
            ['cout', 'work'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_psd_sqrt_f32 (single precision). */
    public static function psdSqrtF32(int $d, array $a): array
    {
        $o = Core::call('rm_qinfo_psd_sqrt_f32', true, [
            ['size', 'd', $d],
            ['cin', 'a', $a],
            ['cout', 'out'],
            ['cout', 'work'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_density_from_ket (double precision). */
    public static function densityFromKet(int $d, array $ket): array
    {
        $o = Core::call('rm_qinfo_density_from_ket', false, [
            ['size', 'd', $d],
            ['cin', 'ket', $ket],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_density_from_ket_f32 (single precision). */
    public static function densityFromKetF32(int $d, array $ket): array
    {
        $o = Core::call('rm_qinfo_density_from_ket_f32', true, [
            ['size', 'd', $d],
            ['cin', 'ket', $ket],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_purity (double precision). */
    public static function purity(int $d, array $rho): float
    {
        $o = Core::call('rm_qinfo_purity', false, [
            ['size', 'd', $d],
            ['cin', 'rho', $rho],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_purity_f32 (single precision). */
    public static function purityF32(int $d, array $rho): float
    {
        $o = Core::call('rm_qinfo_purity_f32', true, [
            ['size', 'd', $d],
            ['cin', 'rho', $rho],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_kron (double precision). */
    public static function kron(int $da, array $a, int $db, array $b): array
    {
        $o = Core::call('rm_qinfo_kron', false, [
            ['size', 'da', $da],
            ['cin', 'a', $a],
            ['size', 'db', $db],
            ['cin', 'b', $b],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_kron_f32 (single precision). */
    public static function kronF32(int $da, array $a, int $db, array $b): array
    {
        $o = Core::call('rm_qinfo_kron_f32', true, [
            ['size', 'da', $da],
            ['cin', 'a', $a],
            ['size', 'db', $db],
            ['cin', 'b', $b],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_partial_trace (double precision). */
    public static function partialTrace(int $da, int $db, Subsystem $keep, array $rho): array
    {
        $o = Core::call('rm_qinfo_partial_trace', false, [
            ['size', 'da', $da],
            ['size', 'db', $db],
            ['i32', 'keep', $keep->value],
            ['cin', 'rho', $rho],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_partial_trace_f32 (single precision). */
    public static function partialTraceF32(int $da, int $db, Subsystem $keep, array $rho): array
    {
        $o = Core::call('rm_qinfo_partial_trace_f32', true, [
            ['size', 'da', $da],
            ['size', 'db', $db],
            ['i32', 'keep', $keep->value],
            ['cin', 'rho', $rho],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_partial_transpose (double precision). */
    public static function partialTranspose(int $da, int $db, Subsystem $which, array $rho): array
    {
        $o = Core::call('rm_qinfo_partial_transpose', false, [
            ['size', 'da', $da],
            ['size', 'db', $db],
            ['i32', 'which', $which->value],
            ['cin', 'rho', $rho],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_partial_transpose_f32 (single precision). */
    public static function partialTransposeF32(int $da, int $db, Subsystem $which, array $rho): array
    {
        $o = Core::call('rm_qinfo_partial_transpose_f32', true, [
            ['size', 'da', $da],
            ['size', 'db', $db],
            ['i32', 'which', $which->value],
            ['cin', 'rho', $rho],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_negativity (double precision). */
    public static function negativity(int $da, int $db, array $rho): float
    {
        $o = Core::call('rm_qinfo_negativity', false, [
            ['size', 'da', $da],
            ['size', 'db', $db],
            ['cin', 'rho', $rho],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_negativity_f32 (single precision). */
    public static function negativityF32(int $da, int $db, array $rho): float
    {
        $o = Core::call('rm_qinfo_negativity_f32', true, [
            ['size', 'da', $da],
            ['size', 'db', $db],
            ['cin', 'rho', $rho],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_log_negativity (double precision). */
    public static function logNegativity(int $da, int $db, array $rho): float
    {
        $o = Core::call('rm_qinfo_log_negativity', false, [
            ['size', 'da', $da],
            ['size', 'db', $db],
            ['cin', 'rho', $rho],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_log_negativity_f32 (single precision). */
    public static function logNegativityF32(int $da, int $db, array $rho): float
    {
        $o = Core::call('rm_qinfo_log_negativity_f32', true, [
            ['size', 'da', $da],
            ['size', 'db', $db],
            ['cin', 'rho', $rho],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_shannon_entropy (double precision). */
    public static function shannonEntropy(array $p): float
    {
        $o = Core::call('rm_qinfo_shannon_entropy', false, [
            ['rin', 'p', $p],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_shannon_entropy_f32 (single precision). */
    public static function shannonEntropyF32(array $p): float
    {
        $o = Core::call('rm_qinfo_shannon_entropy_f32', true, [
            ['rin', 'p', $p],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_von_neumann_entropy (double precision). */
    public static function vonNeumannEntropy(int $d, array $rho): float
    {
        $o = Core::call('rm_qinfo_von_neumann_entropy', false, [
            ['size', 'd', $d],
            ['cin', 'rho', $rho],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_von_neumann_entropy_f32 (single precision). */
    public static function vonNeumannEntropyF32(int $d, array $rho): float
    {
        $o = Core::call('rm_qinfo_von_neumann_entropy_f32', true, [
            ['size', 'd', $d],
            ['cin', 'rho', $rho],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_renyi_entropy (double precision). */
    public static function renyiEntropy(int $d, float $alpha, array $rho): float
    {
        $o = Core::call('rm_qinfo_renyi_entropy', false, [
            ['size', 'd', $d],
            ['real', 'alpha', $alpha],
            ['cin', 'rho', $rho],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_renyi_entropy_f32 (single precision). */
    public static function renyiEntropyF32(int $d, float $alpha, array $rho): float
    {
        $o = Core::call('rm_qinfo_renyi_entropy_f32', true, [
            ['size', 'd', $d],
            ['real', 'alpha', $alpha],
            ['cin', 'rho', $rho],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_relative_entropy (double precision). */
    public static function relativeEntropy(int $d, array $rho, array $sigma): float
    {
        $o = Core::call('rm_qinfo_relative_entropy', false, [
            ['size', 'd', $d],
            ['cin', 'rho', $rho],
            ['cin', 'sigma', $sigma],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_relative_entropy_f32 (single precision). */
    public static function relativeEntropyF32(int $d, array $rho, array $sigma): float
    {
        $o = Core::call('rm_qinfo_relative_entropy_f32', true, [
            ['size', 'd', $d],
            ['cin', 'rho', $rho],
            ['cin', 'sigma', $sigma],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_fidelity (double precision). */
    public static function fidelity(int $d, array $rho, array $sigma): float
    {
        $o = Core::call('rm_qinfo_fidelity', false, [
            ['size', 'd', $d],
            ['cin', 'rho', $rho],
            ['cin', 'sigma', $sigma],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_fidelity_f32 (single precision). */
    public static function fidelityF32(int $d, array $rho, array $sigma): float
    {
        $o = Core::call('rm_qinfo_fidelity_f32', true, [
            ['size', 'd', $d],
            ['cin', 'rho', $rho],
            ['cin', 'sigma', $sigma],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_trace_distance (double precision). */
    public static function traceDistance(int $d, array $rho, array $sigma): float
    {
        $o = Core::call('rm_qinfo_trace_distance', false, [
            ['size', 'd', $d],
            ['cin', 'rho', $rho],
            ['cin', 'sigma', $sigma],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_trace_distance_f32 (single precision). */
    public static function traceDistanceF32(int $d, array $rho, array $sigma): float
    {
        $o = Core::call('rm_qinfo_trace_distance_f32', true, [
            ['size', 'd', $d],
            ['cin', 'rho', $rho],
            ['cin', 'sigma', $sigma],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_bures_distance (double precision). */
    public static function buresDistance(int $d, array $rho, array $sigma): float
    {
        $o = Core::call('rm_qinfo_bures_distance', false, [
            ['size', 'd', $d],
            ['cin', 'rho', $rho],
            ['cin', 'sigma', $sigma],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_bures_distance_f32 (single precision). */
    public static function buresDistanceF32(int $d, array $rho, array $sigma): float
    {
        $o = Core::call('rm_qinfo_bures_distance_f32', true, [
            ['size', 'd', $d],
            ['cin', 'rho', $rho],
            ['cin', 'sigma', $sigma],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_concurrence (double precision). */
    public static function concurrence(array $rho): float
    {
        $o = Core::call('rm_qinfo_concurrence', false, [
            ['cin', 'rho', $rho],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_concurrence_f32 (single precision). */
    public static function concurrenceF32(array $rho): float
    {
        $o = Core::call('rm_qinfo_concurrence_f32', true, [
            ['cin', 'rho', $rho],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_entanglement_of_formation (double precision). */
    public static function entanglementOfFormation(array $rho): float
    {
        $o = Core::call('rm_qinfo_entanglement_of_formation', false, [
            ['cin', 'rho', $rho],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_entanglement_of_formation_f32 (single precision). */
    public static function entanglementOfFormationF32(array $rho): float
    {
        $o = Core::call('rm_qinfo_entanglement_of_formation_f32', true, [
            ['cin', 'rho', $rho],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_bloch_vector (double precision). */
    public static function blochVector(array $rho): array
    {
        $o = Core::call('rm_qinfo_bloch_vector', false, [
            ['cin', 'rho', $rho],
            ['res', 'result', 3],
        ]);

        return $o['arrays']['result'];
    }

    /** Call rm_qinfo_bloch_vector_f32 (single precision). */
    public static function blochVectorF32(array $rho): array
    {
        $o = Core::call('rm_qinfo_bloch_vector_f32', true, [
            ['cin', 'rho', $rho],
            ['res', 'result', 3],
        ]);

        return $o['arrays']['result'];
    }

    /** Call rm_qinfo_density_from_bloch (double precision). */
    public static function densityFromBloch(array $r): array
    {
        $o = Core::call('rm_qinfo_density_from_bloch', false, [
            ['r3in', 'r', $r],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_density_from_bloch_f32 (single precision). */
    public static function densityFromBlochF32(array $r): array
    {
        $o = Core::call('rm_qinfo_density_from_bloch_f32', true, [
            ['r3in', 'r', $r],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_pauli_expectation (double precision). */
    public static function pauliExpectation(array $paulis, array $rho): float
    {
        $o = Core::call('rm_qinfo_pauli_expectation', false, [
            ['i32in', 'paulis', array_map(static fn (Pauli $p): int => $p->value, $paulis)],
            ['cin', 'rho', $rho],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_pauli_expectation_f32 (single precision). */
    public static function pauliExpectationF32(array $paulis, array $rho): float
    {
        $o = Core::call('rm_qinfo_pauli_expectation_f32', true, [
            ['i32in', 'paulis', array_map(static fn (Pauli $p): int => $p->value, $paulis)],
            ['cin', 'rho', $rho],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_qubit_channel_kraus (double precision). */
    public static function qubitChannelKraus(QubitChannel $channel, float $p): Counted
    {
        $o = Core::call('rm_qinfo_qubit_channel_kraus', false, [
            ['i32', 'channel', $channel->value],
            ['real', 'p', $p],
            ['cout', 'out'],
            ['cnt', 'count'],
        ]);

        return new Counted($o['count'], $o['arrays']['out']);
    }

    /** Call rm_qinfo_qubit_channel_kraus_f32 (single precision). */
    public static function qubitChannelKrausF32(QubitChannel $channel, float $p): Counted
    {
        $o = Core::call('rm_qinfo_qubit_channel_kraus_f32', true, [
            ['i32', 'channel', $channel->value],
            ['real', 'p', $p],
            ['cout', 'out'],
            ['cnt', 'count'],
        ]);

        return new Counted($o['count'], $o['arrays']['out']);
    }

    /** Call rm_qinfo_apply_kraus (double precision). */
    public static function applyKraus(int $d, array $kraus, array $rho): array
    {
        $o = Core::call('rm_qinfo_apply_kraus', false, [
            ['size', 'd', $d],
            ['cin', 'kraus', $kraus],
            ['cin', 'rho', $rho],
            ['cout', 'out'],
            ['cout', 'work'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_apply_kraus_f32 (single precision). */
    public static function applyKrausF32(int $d, array $kraus, array $rho): array
    {
        $o = Core::call('rm_qinfo_apply_kraus_f32', true, [
            ['size', 'd', $d],
            ['cin', 'kraus', $kraus],
            ['cin', 'rho', $rho],
            ['cout', 'out'],
            ['cout', 'work'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_depolarize (double precision). */
    public static function depolarize(int $d, float $p, array $rho): array
    {
        $o = Core::call('rm_qinfo_depolarize', false, [
            ['size', 'd', $d],
            ['real', 'p', $p],
            ['cin', 'rho', $rho],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_depolarize_f32 (single precision). */
    public static function depolarizeF32(int $d, float $p, array $rho): array
    {
        $o = Core::call('rm_qinfo_depolarize_f32', true, [
            ['size', 'd', $d],
            ['real', 'p', $p],
            ['cin', 'rho', $rho],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_choi_from_kraus (double precision). */
    public static function choiFromKraus(int $d, array $kraus): array
    {
        $o = Core::call('rm_qinfo_choi_from_kraus', false, [
            ['size', 'd', $d],
            ['cin', 'kraus', $kraus],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_choi_from_kraus_f32 (single precision). */
    public static function choiFromKrausF32(int $d, array $kraus): array
    {
        $o = Core::call('rm_qinfo_choi_from_kraus_f32', true, [
            ['size', 'd', $d],
            ['cin', 'kraus', $kraus],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_superoperator_from_kraus (double precision). */
    public static function superoperatorFromKraus(int $d, array $kraus): array
    {
        $o = Core::call('rm_qinfo_superoperator_from_kraus', false, [
            ['size', 'd', $d],
            ['cin', 'kraus', $kraus],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_superoperator_from_kraus_f32 (single precision). */
    public static function superoperatorFromKrausF32(int $d, array $kraus): array
    {
        $o = Core::call('rm_qinfo_superoperator_from_kraus_f32', true, [
            ['size', 'd', $d],
            ['cin', 'kraus', $kraus],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_ptm_from_kraus (double precision). */
    public static function ptmFromKraus(int $n_qubits, array $kraus): array
    {
        $o = Core::call('rm_qinfo_ptm_from_kraus', false, [
            ['size', 'n_qubits', $n_qubits],
            ['cin', 'kraus', $kraus],
            ['rout', 'out'],
            ['cout', 'work'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_ptm_from_kraus_f32 (single precision). */
    public static function ptmFromKrausF32(int $n_qubits, array $kraus): array
    {
        $o = Core::call('rm_qinfo_ptm_from_kraus_f32', true, [
            ['size', 'n_qubits', $n_qubits],
            ['cin', 'kraus', $kraus],
            ['rout', 'out'],
            ['cout', 'work'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_kraus_from_choi (double precision). */
    public static function krausFromChoi(int $d, array $choi): Counted
    {
        $o = Core::call('rm_qinfo_kraus_from_choi', false, [
            ['size', 'd', $d],
            ['cin', 'choi', $choi],
            ['cout', 'out'],
            ['cout', 'work'],
            ['cnt', 'count'],
        ]);

        return new Counted($o['count'], $o['arrays']['out']);
    }

    /** Call rm_qinfo_kraus_from_choi_f32 (single precision). */
    public static function krausFromChoiF32(int $d, array $choi): Counted
    {
        $o = Core::call('rm_qinfo_kraus_from_choi_f32', true, [
            ['size', 'd', $d],
            ['cin', 'choi', $choi],
            ['cout', 'out'],
            ['cout', 'work'],
            ['cnt', 'count'],
        ]);

        return new Counted($o['count'], $o['arrays']['out']);
    }

    /** Call rm_qinfo_haar_state (double precision). */
    public static function haarState(int $d, array $normals): array
    {
        $o = Core::call('rm_qinfo_haar_state', false, [
            ['size', 'd', $d],
            ['rin', 'normals', $normals],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_haar_state_f32 (single precision). */
    public static function haarStateF32(int $d, array $normals): array
    {
        $o = Core::call('rm_qinfo_haar_state_f32', true, [
            ['size', 'd', $d],
            ['rin', 'normals', $normals],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_haar_unitary (double precision). */
    public static function haarUnitary(int $d, array $normals): array
    {
        $o = Core::call('rm_qinfo_haar_unitary', false, [
            ['size', 'd', $d],
            ['rin', 'normals', $normals],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_haar_unitary_f32 (single precision). */
    public static function haarUnitaryF32(int $d, array $normals): array
    {
        $o = Core::call('rm_qinfo_haar_unitary_f32', true, [
            ['size', 'd', $d],
            ['rin', 'normals', $normals],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_gell_mann_vector (double precision). */
    public static function gellMannVector(int $d, array $rho): array
    {
        $o = Core::call('rm_qinfo_gell_mann_vector', false, [
            ['size', 'd', $d],
            ['cin', 'rho', $rho],
            ['rout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_gell_mann_vector_f32 (single precision). */
    public static function gellMannVectorF32(int $d, array $rho): array
    {
        $o = Core::call('rm_qinfo_gell_mann_vector_f32', true, [
            ['size', 'd', $d],
            ['cin', 'rho', $rho],
            ['rout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_density_from_gell_mann (double precision). */
    public static function densityFromGellMann(int $d, array $r): array
    {
        $o = Core::call('rm_qinfo_density_from_gell_mann', false, [
            ['size', 'd', $d],
            ['rin', 'r', $r],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_density_from_gell_mann_f32 (single precision). */
    public static function densityFromGellMannF32(int $d, array $r): array
    {
        $o = Core::call('rm_qinfo_density_from_gell_mann_f32', true, [
            ['size', 'd', $d],
            ['rin', 'r', $r],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_pauli_channel_kraus (double precision). */
    public static function pauliChannelKraus(float $px, float $py, float $pz): Counted
    {
        $o = Core::call('rm_qinfo_pauli_channel_kraus', false, [
            ['real', 'px', $px],
            ['real', 'py', $py],
            ['real', 'pz', $pz],
            ['cout', 'out'],
            ['cnt', 'count'],
        ]);

        return new Counted($o['count'], $o['arrays']['out']);
    }

    /** Call rm_qinfo_pauli_channel_kraus_f32 (single precision). */
    public static function pauliChannelKrausF32(float $px, float $py, float $pz): Counted
    {
        $o = Core::call('rm_qinfo_pauli_channel_kraus_f32', true, [
            ['real', 'px', $px],
            ['real', 'py', $py],
            ['real', 'pz', $pz],
            ['cout', 'out'],
            ['cnt', 'count'],
        ]);

        return new Counted($o['count'], $o['arrays']['out']);
    }

    /** Call rm_qinfo_generalized_amplitude_damping_kraus (double precision). */
    public static function generalizedAmplitudeDampingKraus(float $gamma, float $p): Counted
    {
        $o = Core::call('rm_qinfo_generalized_amplitude_damping_kraus', false, [
            ['real', 'gamma', $gamma],
            ['real', 'p', $p],
            ['cout', 'out'],
            ['cnt', 'count'],
        ]);

        return new Counted($o['count'], $o['arrays']['out']);
    }

    /** Call rm_qinfo_generalized_amplitude_damping_kraus_f32 (single precision). */
    public static function generalizedAmplitudeDampingKrausF32(float $gamma, float $p): Counted
    {
        $o = Core::call('rm_qinfo_generalized_amplitude_damping_kraus_f32', true, [
            ['real', 'gamma', $gamma],
            ['real', 'p', $p],
            ['cout', 'out'],
            ['cnt', 'count'],
        ]);

        return new Counted($o['count'], $o['arrays']['out']);
    }

    /** Call rm_qinfo_process_fidelity (double precision). */
    public static function processFidelity(int $d, array $kraus, array $target): float
    {
        $o = Core::call('rm_qinfo_process_fidelity', false, [
            ['size', 'd', $d],
            ['cin', 'kraus', $kraus],
            ['cin', 'target', $target],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_process_fidelity_f32 (single precision). */
    public static function processFidelityF32(int $d, array $kraus, array $target): float
    {
        $o = Core::call('rm_qinfo_process_fidelity_f32', true, [
            ['size', 'd', $d],
            ['cin', 'kraus', $kraus],
            ['cin', 'target', $target],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_average_gate_fidelity (double precision). */
    public static function averageGateFidelity(int $d, array $kraus, array $target): float
    {
        $o = Core::call('rm_qinfo_average_gate_fidelity', false, [
            ['size', 'd', $d],
            ['cin', 'kraus', $kraus],
            ['cin', 'target', $target],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_average_gate_fidelity_f32 (single precision). */
    public static function averageGateFidelityF32(int $d, array $kraus, array $target): float
    {
        $o = Core::call('rm_qinfo_average_gate_fidelity_f32', true, [
            ['size', 'd', $d],
            ['cin', 'kraus', $kraus],
            ['cin', 'target', $target],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_partial_trace_multi (double precision). */
    public static function partialTraceMulti(array $dims, array $keep, array $rho): Counted
    {
        $o = Core::call('rm_qinfo_partial_trace_multi', false, [
            ['sizein', 'dims', $dims],
            ['i32in', 'keep', array_map(static fn (bool $b): int => $b ? 1 : 0, $keep)],
            ['cin', 'rho', $rho],
            ['cout', 'out'],
            ['cnt', 'count'],
        ]);

        return new Counted($o['count'], $o['arrays']['out']);
    }

    /** Call rm_qinfo_partial_trace_multi_f32 (single precision). */
    public static function partialTraceMultiF32(array $dims, array $keep, array $rho): Counted
    {
        $o = Core::call('rm_qinfo_partial_trace_multi_f32', true, [
            ['sizein', 'dims', $dims],
            ['i32in', 'keep', array_map(static fn (bool $b): int => $b ? 1 : 0, $keep)],
            ['cin', 'rho', $rho],
            ['cout', 'out'],
            ['cnt', 'count'],
        ]);

        return new Counted($o['count'], $o['arrays']['out']);
    }

    /** Call rm_qinfo_permute_subsystems (double precision). */
    public static function permuteSubsystems(array $dims, array $perm, array $rho): array
    {
        $o = Core::call('rm_qinfo_permute_subsystems', false, [
            ['sizein', 'dims', $dims],
            ['sizein', 'perm', $perm],
            ['cin', 'rho', $rho],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_permute_subsystems_f32 (single precision). */
    public static function permuteSubsystemsF32(array $dims, array $perm, array $rho): array
    {
        $o = Core::call('rm_qinfo_permute_subsystems_f32', true, [
            ['sizein', 'dims', $dims],
            ['sizein', 'perm', $perm],
            ['cin', 'rho', $rho],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_concurrence_pure (double precision). */
    public static function concurrencePure(array $psi): float
    {
        $o = Core::call('rm_qinfo_concurrence_pure', false, [
            ['cin', 'psi', $psi],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_concurrence_pure_f32 (single precision). */
    public static function concurrencePureF32(array $psi): float
    {
        $o = Core::call('rm_qinfo_concurrence_pure_f32', true, [
            ['cin', 'psi', $psi],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_i_concurrence (double precision). */
    public static function iConcurrence(int $da, int $db, array $psi): float
    {
        $o = Core::call('rm_qinfo_i_concurrence', false, [
            ['size', 'da', $da],
            ['size', 'db', $db],
            ['cin', 'psi', $psi],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_i_concurrence_f32 (single precision). */
    public static function iConcurrenceF32(int $da, int $db, array $psi): float
    {
        $o = Core::call('rm_qinfo_i_concurrence_f32', true, [
            ['size', 'da', $da],
            ['size', 'db', $db],
            ['cin', 'psi', $psi],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_conditional_entropy (double precision). */
    public static function conditionalEntropy(int $da, int $db, array $rho): float
    {
        $o = Core::call('rm_qinfo_conditional_entropy', false, [
            ['size', 'da', $da],
            ['size', 'db', $db],
            ['cin', 'rho', $rho],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_conditional_entropy_f32 (single precision). */
    public static function conditionalEntropyF32(int $da, int $db, array $rho): float
    {
        $o = Core::call('rm_qinfo_conditional_entropy_f32', true, [
            ['size', 'da', $da],
            ['size', 'db', $db],
            ['cin', 'rho', $rho],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_mutual_information (double precision). */
    public static function mutualInformation(int $da, int $db, array $rho): float
    {
        $o = Core::call('rm_qinfo_mutual_information', false, [
            ['size', 'da', $da],
            ['size', 'db', $db],
            ['cin', 'rho', $rho],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_mutual_information_f32 (single precision). */
    public static function mutualInformationF32(int $da, int $db, array $rho): float
    {
        $o = Core::call('rm_qinfo_mutual_information_f32', true, [
            ['size', 'da', $da],
            ['size', 'db', $db],
            ['cin', 'rho', $rho],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_hilbert_schmidt_distance (double precision). */
    public static function hilbertSchmidtDistance(int $d, array $rho, array $sigma): float
    {
        $o = Core::call('rm_qinfo_hilbert_schmidt_distance', false, [
            ['size', 'd', $d],
            ['cin', 'rho', $rho],
            ['cin', 'sigma', $sigma],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_hilbert_schmidt_distance_f32 (single precision). */
    public static function hilbertSchmidtDistanceF32(int $d, array $rho, array $sigma): float
    {
        $o = Core::call('rm_qinfo_hilbert_schmidt_distance_f32', true, [
            ['size', 'd', $d],
            ['cin', 'rho', $rho],
            ['cin', 'sigma', $sigma],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_jensen_shannon_divergence (double precision). */
    public static function jensenShannonDivergence(int $d, array $rho, array $sigma): float
    {
        $o = Core::call('rm_qinfo_jensen_shannon_divergence', false, [
            ['size', 'd', $d],
            ['cin', 'rho', $rho],
            ['cin', 'sigma', $sigma],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_jensen_shannon_divergence_f32 (single precision). */
    public static function jensenShannonDivergenceF32(int $d, array $rho, array $sigma): float
    {
        $o = Core::call('rm_qinfo_jensen_shannon_divergence_f32', true, [
            ['size', 'd', $d],
            ['cin', 'rho', $rho],
            ['cin', 'sigma', $sigma],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_realign (double precision). */
    public static function realign(int $da, int $db, array $rho): array
    {
        $o = Core::call('rm_qinfo_realign', false, [
            ['size', 'da', $da],
            ['size', 'db', $db],
            ['cin', 'rho', $rho],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_realign_f32 (single precision). */
    public static function realignF32(int $da, int $db, array $rho): array
    {
        $o = Core::call('rm_qinfo_realign_f32', true, [
            ['size', 'da', $da],
            ['size', 'db', $db],
            ['cin', 'rho', $rho],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_ccnr_norm (double precision). */
    public static function ccnrNorm(int $da, int $db, array $rho): float
    {
        $o = Core::call('rm_qinfo_ccnr_norm', false, [
            ['size', 'da', $da],
            ['size', 'db', $db],
            ['cin', 'rho', $rho],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_ccnr_norm_f32 (single precision). */
    public static function ccnrNormF32(int $da, int $db, array $rho): float
    {
        $o = Core::call('rm_qinfo_ccnr_norm_f32', true, [
            ['size', 'da', $da],
            ['size', 'db', $db],
            ['cin', 'rho', $rho],
            ['cout', 'work'],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_superoperator_from_choi (double precision). */
    public static function superoperatorFromChoi(int $d, array $choi): array
    {
        $o = Core::call('rm_qinfo_superoperator_from_choi', false, [
            ['size', 'd', $d],
            ['cin', 'choi', $choi],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_superoperator_from_choi_f32 (single precision). */
    public static function superoperatorFromChoiF32(int $d, array $choi): array
    {
        $o = Core::call('rm_qinfo_superoperator_from_choi_f32', true, [
            ['size', 'd', $d],
            ['cin', 'choi', $choi],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_choi_from_superoperator (double precision). */
    public static function choiFromSuperoperator(int $d, array $superop): array
    {
        $o = Core::call('rm_qinfo_choi_from_superoperator', false, [
            ['size', 'd', $d],
            ['cin', 'superop', $superop],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_choi_from_superoperator_f32 (single precision). */
    public static function choiFromSuperoperatorF32(int $d, array $superop): array
    {
        $o = Core::call('rm_qinfo_choi_from_superoperator_f32', true, [
            ['size', 'd', $d],
            ['cin', 'superop', $superop],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_trace_preserving_defect (double precision). */
    public static function tracePreservingDefect(int $d, array $choi): float
    {
        $o = Core::call('rm_qinfo_trace_preserving_defect', false, [
            ['size', 'd', $d],
            ['cin', 'choi', $choi],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_trace_preserving_defect_f32 (single precision). */
    public static function tracePreservingDefectF32(int $d, array $choi): float
    {
        $o = Core::call('rm_qinfo_trace_preserving_defect_f32', true, [
            ['size', 'd', $d],
            ['cin', 'choi', $choi],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_unital_defect (double precision). */
    public static function unitalDefect(int $d, array $choi): float
    {
        $o = Core::call('rm_qinfo_unital_defect', false, [
            ['size', 'd', $d],
            ['cin', 'choi', $choi],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_unital_defect_f32 (single precision). */
    public static function unitalDefectF32(int $d, array $choi): float
    {
        $o = Core::call('rm_qinfo_unital_defect_f32', true, [
            ['size', 'd', $d],
            ['cin', 'choi', $choi],
            ['res', 'result', 1],
        ]);

        return $o['arrays']['result'][0];
    }

    /** Call rm_qinfo_stinespring_from_kraus (double precision). */
    public static function stinespringFromKraus(int $d, array $kraus): Counted
    {
        $o = Core::call('rm_qinfo_stinespring_from_kraus', false, [
            ['size', 'd', $d],
            ['cin', 'kraus', $kraus],
            ['cout', 'out'],
            ['cnt', 'count'],
        ]);

        return new Counted($o['count'], $o['arrays']['out']);
    }

    /** Call rm_qinfo_stinespring_from_kraus_f32 (single precision). */
    public static function stinespringFromKrausF32(int $d, array $kraus): Counted
    {
        $o = Core::call('rm_qinfo_stinespring_from_kraus_f32', true, [
            ['size', 'd', $d],
            ['cin', 'kraus', $kraus],
            ['cout', 'out'],
            ['cnt', 'count'],
        ]);

        return new Counted($o['count'], $o['arrays']['out']);
    }

    /** Call rm_qinfo_kraus_from_stinespring (double precision). */
    public static function krausFromStinespring(int $d, int $n, array $v): array
    {
        $o = Core::call('rm_qinfo_kraus_from_stinespring', false, [
            ['size', 'd', $d],
            ['size', 'n', $n],
            ['cin', 'v', $v],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_kraus_from_stinespring_f32 (single precision). */
    public static function krausFromStinespringF32(int $d, int $n, array $v): array
    {
        $o = Core::call('rm_qinfo_kraus_from_stinespring_f32', true, [
            ['size', 'd', $d],
            ['size', 'n', $n],
            ['cin', 'v', $v],
            ['cout', 'out'],
        ]);

        return $o['arrays']['out'];
    }

    /** Call rm_qinfo_complementary_channel (double precision). */
    public static function complementaryChannel(int $d, array $kraus, array $rho): Counted
    {
        $o = Core::call('rm_qinfo_complementary_channel', false, [
            ['size', 'd', $d],
            ['cin', 'kraus', $kraus],
            ['cin', 'rho', $rho],
            ['cout', 'out'],
            ['cout', 'work'],
            ['cnt', 'count'],
        ]);

        return new Counted($o['count'], $o['arrays']['out']);
    }

    /** Call rm_qinfo_complementary_channel_f32 (single precision). */
    public static function complementaryChannelF32(int $d, array $kraus, array $rho): Counted
    {
        $o = Core::call('rm_qinfo_complementary_channel_f32', true, [
            ['size', 'd', $d],
            ['cin', 'kraus', $kraus],
            ['cin', 'rho', $rho],
            ['cout', 'out'],
            ['cout', 'work'],
            ['cnt', 'count'],
        ]);

        return new Counted($o['count'], $o['arrays']['out']);
    }
}
