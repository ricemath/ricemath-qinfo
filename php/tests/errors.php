<?php

declare(strict_types=1);

// Errors: kind, field, position and details; the process goes on after an error.
require __DIR__ . '/bootstrap.php';

use RiceMath\Qinfo\ErrorKind;
use RiceMath\Qinfo\Qinfo;
use RiceMath\Qinfo\QinfoException;

$mixed = [0.5, 0, 0, 0, 0, 0, 0.5, 0];
try {
    Qinfo::purity(2, [0.5, 0]);
    fail('a short matrix did not fail');
} catch (QinfoException $e) {
    if ($e->kind !== ErrorKind::InvalidInput || $e->field !== 'rho' || $e->position !== 1) {
        fail('wrong detail: ' . $e->getMessage() . ' position ' . $e->position);
    }
}
try {
    Qinfo::purity(2, [0.5, 0, 0]);
    fail('an odd list did not fail');
} catch (QinfoException $e) {
    if ($e->kind !== ErrorKind::InvalidInput || $e->field !== 'rho') {
        fail('wrong detail for an odd list: ' . $e->getMessage());
    }
}
try {
    Qinfo::purity(0, $mixed);
    fail('d = 0 did not fail');
} catch (QinfoException $e) {
    if ($e->kind !== ErrorKind::InvalidInput) {
        fail('wrong kind for d = 0');
    }
}
if (abs(Qinfo::purity(2, $mixed) - 0.5) > 1e-15) {
    fail('the call after an error gave a wrong value');
}
if (ErrorKind::ofStatus(1 + 256 * 3) !== ErrorKind::InvalidInput || ErrorKind::ofStatus(77) !== ErrorKind::UnknownError) {
    fail('ofStatus is wrong');
}
if (Qinfo::version() === '') {
    fail('empty version');
}
finish('errors', 'kinds, fields, positions');
