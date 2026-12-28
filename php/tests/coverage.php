<?php

declare(strict_types=1);

// Each C function needs a call in the wrapper or a line in php/not-in-this-package.tsv.
require __DIR__ . '/bootstrap.php';

$names = header_functions();
if ($names === []) {
    fail('no function found in the C headers');
}
$wrapper = (string) file_get_contents(dirname(__DIR__) . '/src/Qinfo.php')
    . (string) file_get_contents(dirname(__DIR__) . '/src/Core.php');
$reasons = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    $parts = explode("\t", $line, 2);
    if (count($parts) !== 2 || trim($parts[1]) === '') {
        fail("line without a reason in not-in-this-package.tsv: {$line}");
        continue;
    }
    $reasons[$parts[0]] = $parts[1];
}
$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
$skipped = [];
foreach ($names as $name) {
    $called = str_contains($wrapper, "'{$name}'") || str_contains($wrapper, "// {$name}");
    if (isset($reasons[$name])) {
        $skipped[] = $name;
    } elseif (!$called) {
        fail("function {$name} has no PHP call and no line in php/not-in-this-package.tsv");
    }
}
foreach (array_keys($reasons) as $name) {
    if (!in_array($name, $names, true)) {
        fail("php/not-in-this-package.tsv names {$name}, which is not in the headers");
    }
}
finish('coverage', count($names) . ' header functions read, not in this package: ' . implode(', ', $skipped));
