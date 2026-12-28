<?php

declare(strict_types=1);

// The page php/README.md: no "in preparation" line, and one table line for each function.
require __DIR__ . '/bootstrap.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
if (str_contains($page, '<!-- package: in preparation -->')) {
    fail('the page still has the line "package: in preparation"');
}
if (!str_contains($page, '## Release notes')) {
    fail('the page has no section Release notes');
}
if (preg_match('/<!-- table:begin[^>]*-->(.*?)<!-- table:end -->/s', $page, $m) !== 1) {
    fail('the page has no function table between its marker comments');
    $table = '';
} else {
    $table = $m[1];
}
$skipped = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    $skipped[] = explode("\t", $line)[0];
}
$checked = 0;
foreach (header_functions() as $name) {
    if (in_array($name, $skipped, true) || $name === 'rm_qinfo_version') {
        continue;
    }
    $parts = explode('_', preg_replace('/_f32$/', '', substr($name, strlen('rm_qinfo_'))) ?? '');
    $method = $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
    ++$checked;
    if (!str_contains($table, "| `{$method}` |")) {
        fail("the function table has no line for {$method} (C function {$name})");
    }
}
if (preg_match('/## Quick start\s+```php\n(.*?)```\s+Output:\s+```\n(.*?)```/s', $page) !== 1) {
    fail('the page has no complete example with its output');
}
finish('page', "table lines checked for {$checked} functions, example and output present");
