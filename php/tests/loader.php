<?php

declare(strict_types=1);

// The loader order and the text of the exception.
require __DIR__ . '/bootstrap.php';

use RiceMath\Qinfo\Core;
use RiceMath\Qinfo\ErrorKind;
use RiceMath\Qinfo\QinfoException;

$list = Core::candidates('/nowhere/lib-a.so');
if (count($list) !== 3 || $list[0] !== '/nowhere/lib-a.so') {
    fail('the first place is not RICEMATH_QINFO_LIB');
}
if (!str_ends_with($list[1], '/php/lib/' . Core::libraryName())) {
    fail('the second place is not php/lib: ' . $list[1]);
}
if ($list[2] !== Core::libraryName()) {
    fail('the third place is not the system search');
}
if (count(Core::candidates('')) !== 2) {
    fail('an empty RICEMATH_QINFO_LIB must be ignored');
}
try {
    Core::load(['/nowhere/lib-a.so', '/nowhere/lib-b.so']);
    fail('a missing library did not raise an exception');
} catch (QinfoException $e) {
    if ($e->kind !== ErrorKind::LibraryNotFound) {
        fail('wrong kind: ' . $e->kind->name);
    }
    foreach (['/nowhere/lib-a.so', '/nowhere/lib-b.so'] as $path) {
        if (!str_contains($e->getMessage(), $path)) {
            fail("the message does not name {$path}");
        }
    }
}
$real = getenv('RICEMATH_QINFO_LIB');
if (is_string($real) && $real !== '') {
    $ffi = Core::load([$real]);
    if (!($ffi instanceof FFI)) {
        fail('the library did not load');
    }
    $fallback = Core::load(['/nowhere/lib-a.so', $real]);
    if (!($fallback instanceof FFI)) {
        fail('the second place was not tried');
    }
}
finish('loader', 'order of places and exception text');
