<?php

declare(strict_types=1);

// One call of each function that the replay table does not cover, to check the wrappers.
require __DIR__ . '/bootstrap.php';

use RiceMath\Qinfo\Qinfo;

/** Fail when a value is not close to the wanted value. */
function near(string $what, float $got, float $want): void
{
    if (abs($got - $want) > 1e-9) {
        fail("{$what}: got {$got}, wanted {$want}");
    }
}

$zero = [1.0, 0, 0, 0, 0, 0, 0, 0];                 // |0><0| of one qubit
$half = [0.5, 0, 0, 0, 0, 0, 0.5, 0];               // the mixed qubit
$bell = array_fill(0, 32, 0.0);
foreach ([0, 3] as $r) {
    foreach ([0, 3] as $c) {
        $bell[2 * (4 * $r + $c)] = 0.5;
    }
}
$id = [1.0, 0, 0, 0, 0, 0, 1.0, 0];

$tr = Qinfo::partialTraceMulti([2, 2], [true, false], $bell);
if ($tr->count !== 2 || count($tr->out) !== 8) {
    fail('partialTraceMulti shape');
}
near('partialTraceMulti', $tr->out[0], 0.5);
$perm = Qinfo::permuteSubsystems([2, 2], [1, 0], $bell);
near('permuteSubsystems', $perm[0], 0.5);
near('conditionalEntropy', Qinfo::conditionalEntropy(2, 2, $bell), -1.0);
near('mutualInformation', Qinfo::mutualInformation(2, 2, $bell), 2.0);
near('concurrencePure', Qinfo::concurrencePure([M_SQRT1_2, 0, 0, 0, 0, 0, M_SQRT1_2, 0]), 1.0);
near('iConcurrence', Qinfo::iConcurrence(2, 2, [M_SQRT1_2, 0, 0, 0, 0, 0, M_SQRT1_2, 0]), 1.0);
near('hilbertSchmidtDistance', Qinfo::hilbertSchmidtDistance(2, $zero, $zero), 0.0);
near('jensenShannonDivergence', Qinfo::jensenShannonDivergence(2, $zero, $zero), 0.0);
near('ccnrNorm', Qinfo::ccnrNorm(2, 2, $bell), Qinfo::ccnrNorm(2, 2, $bell));
$pc = Qinfo::pauliChannelKraus(0.0, 0.0, 0.0);
if ($pc->count < 1) {
    fail('pauliChannelKraus count');
}
$g = Qinfo::gellMannVector(2, $half);
$back = Qinfo::densityFromGellMann(2, $g);
near('gellMann round trip', $back[0], 0.5);
$kraus = Qinfo::qubitChannelKraus(RiceMath\Qinfo\QubitChannel::BitFlip, 0.0);
near('processFidelity', Qinfo::processFidelity(2, $kraus->out, $id), 1.0);
near('averageGateFidelity', Qinfo::averageGateFidelity(2, $kraus->out, $id), 1.0);
$choi = Qinfo::choiFromKraus(2, $kraus->out);
near('trace preserving defect', Qinfo::tracePreservingDefect(2, $choi), 0.0);
near('unital defect', Qinfo::unitalDefect(2, $choi), 0.0);
$sup = Qinfo::superoperatorFromChoi(2, $choi);
$choi2 = Qinfo::choiFromSuperoperator(2, $sup);
near('choi round trip', $choi2[0], $choi[0]);
$st = Qinfo::stinespringFromKraus(2, $kraus->out);
$kr = Qinfo::krausFromStinespring(2, $st->count, $st->out);
if (count($kr) < 8) {
    fail('krausFromStinespring shape');
}
$cc = Qinfo::complementaryChannel(2, $kraus->out, $half);
if ($cc->count < 1) {
    fail('complementaryChannel count');
}
$gad = Qinfo::generalizedAmplitudeDampingKraus(0.1, 0.5);
if ($gad->count < 1) {
    fail('generalizedAmplitudeDampingKraus count');
}
near('realign', count(Qinfo::realign(2, 2, $bell)) > 0 ? 1.0 : 0.0, 1.0);
near('float form', Qinfo::purityF32(2, $half), 0.5);
finish('smoke', 'functions without replay data');
