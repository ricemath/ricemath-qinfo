<?php

declare(strict_types=1);

// Replay the test table of the repository (the table that the Java ReplayTest replays) in double
// (values.tsv) and in float (values_f32.tsv), with the same bound: k * eps * scale.
require __DIR__ . '/bootstrap.php';

use RiceMath\Qinfo\ErrorKind;
use RiceMath\Qinfo\Pauli;
use RiceMath\Qinfo\Qinfo;
use RiceMath\Qinfo\QinfoException;
use RiceMath\Qinfo\QubitChannel;
use RiceMath\Qinfo\Subsystem;

/** Read a ';' list of numbers. */
function nums(string $s): array
{
    if ($s === '-') {
        return [];
    }

    return array_map(static fn (string $x): float => match (strtolower($x)) {
        'nan' => NAN,
        'inf', '+inf', 'infinity' => INF,
        '-inf', '-infinity' => -INF,
        default => (float) $x,
    }, explode(';', $s));
}

/** Return the Choi matrix that the Kraus operators rebuild, with the count first. */
function choi_of(int $d, array $kraus, int $count): array
{
    $dd = $d * $d;
    $j = array_fill(0, 2 * $dd * $dd + 1, 0.0);
    $j[0] = (float) $count;
    for ($m = 0; $m < $count; ++$m) {
        $base = $m * $dd;
        for ($i = 0; $i < $d; ++$i) {
            for ($k = 0; $k < $d; ++$k) {
                for ($jj = 0; $jj < $d; ++$jj) {
                    for ($l = 0; $l < $d; ++$l) {
                        $at = 1 + 2 * (($i * $d + $k) * $dd + $jj * $d + $l);
                        $p = 2 * ($base + $k * $d + $i);
                        $q = 2 * ($base + $l * $d + $jj);
                        $j[$at] += $kraus[$p] * $kraus[$q] + $kraus[$p + 1] * $kraus[$q + 1];
                        $j[$at + 1] += $kraus[$p + 1] * $kraus[$q] - $kraus[$p] * $kraus[$q + 1];
                    }
                }
            }
        }
    }

    return $j;
}

/** Return the values of a row, or null when the function has no mapping here. */
function run_row(string $f, string $v, array $i, array $a, string $s): ?array
{
    $d = (int) ($i[0] ?? 0);
    $sub = static fn (): Subsystem => constant(Subsystem::class . '::' . $v);
    $n2 = 2 * $d * $d;
    $head = static fn (int $n): array => array_slice($a, 0, $n);
    $tail = static fn (int $n): array => array_slice($a, $n);
    $q = static fn (string $m): string => Qinfo::class . '::' . $m . $s;
    return match ($f) {
        'hermitian_eigenvalues' => $q('hermitianEigenvalues')($d, $a),
        'hermitian_eigen' => $q('hermitianEigen')($d, $a)->values,
        'psd_sqrt' => $q('psdSqrt')($d, $a),
        'density_from_ket' => $q('densityFromKet')($d, $a),
        'purity' => [$q('purity')($d, $a)],
        'kron' => $q('kron')($i[0], $head(2 * $i[0] * $i[0]), $i[1], $tail(2 * $i[0] * $i[0])),
        'partial_trace' => $q('partialTrace')($i[0], $i[1], $sub(), $a),
        'partial_transpose' => $q('partialTranspose')($i[0], $i[1], $sub(), $a),
        'negativity' => [$q('negativity')($i[0], $i[1], $a)],
        'log_negativity' => [$q('logNegativity')($i[0], $i[1], $a)],
        'shannon_entropy' => [$q('shannonEntropy')($a)],
        'von_neumann_entropy' => [$q('vonNeumannEntropy')($d, $a)],
        'renyi_entropy' => [$q('renyiEntropy')($d, $a[0], $tail(1))],
        'relative_entropy' => [$q('relativeEntropy')($d, $head($n2), $tail($n2))],
        'fidelity' => [$q('fidelity')($d, $head($n2), $tail($n2))],
        'trace_distance' => [$q('traceDistance')($d, $head($n2), $tail($n2))],
        'bures_distance' => [$q('buresDistance')($d, $head($n2), $tail($n2))],
        'concurrence' => [$q('concurrence')($a)],
        'entanglement_of_formation' => [$q('entanglementOfFormation')($a)],
        'bloch_vector' => $q('blochVector')($a),
        'density_from_bloch' => $q('densityFromBloch')($a),
        'pauli_expectation' => [$q('pauliExpectation')(
            $v === '-' ? [] : array_map(static fn (string $c): Pauli => constant(Pauli::class . '::' . $c), str_split($v)),
            $a,
        )],
        'qubit_channel_kraus' => $q('qubitChannelKraus')(constant(QubitChannel::class . '::' . ucfirst($v)), $a[0])->out,
        'apply_kraus' => $q('applyKraus')($d, $head(count($a) - $n2), $tail(count($a) - $n2)),
        'depolarize' => $q('depolarize')($d, $a[0], $tail(1)),
        'choi_from_kraus' => $q('choiFromKraus')($d, $a),
        'superoperator_from_kraus' => $q('superoperatorFromKraus')($d, $a),
        'ptm_from_kraus' => $q('ptmFromKraus')($d, $a),
        'kraus_from_choi' => (static function () use ($q, $d, $a): array {
            $c = $q('krausFromChoi')($d, $a);

            return choi_of($d, $c->out, $c->count);
        })(),
        'haar_state' => $q('haarState')($d, $a),
        'haar_unitary' => $q('haarUnitary')($d, $a),
        default => null,
    };
}

/** Replay one table; return rows, error rows, failures and the functions that were replayed. */
function replay(string $file, string $suffix, float $eps): array
{
    $rows = 0;
    $errors = 0;
    $seen = [];
    $failures = [];
    foreach (file($file, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if ($line === '' || $line[0] === '#' || str_starts_with($line, "function\t")) {
            continue;
        }
        $c = explode("\t", $line);
        $want = $c[5];
        $o = nums($c[6]);
        $at = "{$c[0]} {$c[1]} {$c[2]} ints={$c[3]}";
        $ints = $c[3] === '-' ? [] : array_map('intval', explode(';', $c[3]));
        try {
            $y = run_row($c[0], $c[1], $ints, nums($c[4]), $suffix);
        } catch (QinfoException $e) {
            $okInvalid = str_starts_with($want, 'InvalidInput:') && $e->kind === ErrorKind::InvalidInput
                && $e->field === substr($want, strlen('InvalidInput:'));
            if ($okInvalid || ($want === 'NoValue' && $e->kind === ErrorKind::NoValue)) {
                ++$errors;
                ++$rows;
                $seen[$c[0]] = true;
            } else {
                $failures[] = "{$at}: expected {$want}, got " . $e->getMessage();
            }
            continue;
        }
        if ($y === null) {
            continue;
        }
        ++$rows;
        $seen[$c[0]] = true;
        if ($want !== '-') {
            $failures[] = "{$at}: expected error {$want}";
            continue;
        }
        if (count($y) < count($o)) {
            $failures[] = "{$at}: result too short";
            continue;
        }
        $bound = (float) $c[8] * $eps * (float) $c[7];
        $worst = 0.0;
        foreach ($y as $k => $value) {
            $w = $o[$k] ?? 0.0;
            if (is_nan($w) ? is_nan($value) : (is_infinite($w) && $value === $w)) {
                continue;
            }
            $diff = abs($value - $w);
            $worst = is_nan($diff) ? INF : max($worst, $diff);
        }
        if (!($worst <= $bound)) {
            $failures[] = "{$at}: error {$worst} above {$bound}";
        }
    }

    return [$rows, $errors, $failures, array_keys($seen)];
}

$fixtures = repo_root() . '/tests/fixtures/';
$summary = [];
$replayed = [];
foreach ([['values.tsv', '', 2.0 ** -52], ['values_f32.tsv', 'F32', 2.0 ** -23]] as [$file, $suffix, $eps]) {
    [$rows, $errors, $failures, $seen] = replay($fixtures . $file, $suffix, $eps);
    if ($rows < 400) {
        $failures[] = "only {$rows} rows were replayed from {$file}";
    }
    foreach ($failures as $text) {
        fail(($suffix === '' ? 'double ' : 'float ') . $text);
    }
    $replayed = array_merge($replayed, $seen);
    $summary[] = ($suffix === '' ? 'double' : 'float') . ": {$rows} rows, {$errors} error rows";
}
$without = [];
foreach (header_functions() as $name) {
    $base = preg_replace('/_f32$/', '', substr($name, strlen('rm_qinfo_')));
    if (!in_array($base, $replayed, true) && !in_array($base, $without, true)) {
        $without[] = $base;
    }
}
sort($without);
echo 'no replay data (no row of the test table, so no comparison; not a failure): ' . implode(', ', $without) . "\n";
finish('replay', implode('; ', $summary));
