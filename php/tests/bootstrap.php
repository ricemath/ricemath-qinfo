<?php

declare(strict_types=1);

// Common start of the tests: every notice, warning or deprecation is a failure.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    throw new ErrorException($text, 0, $no, $file, $line);
});
require dirname(__DIR__) . '/src/autoload.php';

/** Print a failure and remember it. */
function fail(string $text): void
{
    $GLOBALS['failures'][] = $text;
}

/** Stop with exit code 1 when a failure was recorded, else print the summary. */
function finish(string $name, string $summary): never
{
    $failures = $GLOBALS['failures'] ?? [];
    if ($failures !== []) {
        fwrite(STDERR, $name . " FAILED:\n" . implode("\n", array_slice($failures, 0, 40)) . "\n");
        exit(1);
    }
    echo $name . ' ok: ' . $summary . "\n";
    exit(0);
}

/** Return the root of the repository. */
function repo_root(): string
{
    return dirname(__DIR__, 2);
}

/** Return the names of the C functions in the header, read now. */
function header_functions(): array
{
    $text = (string) file_get_contents(repo_root() . '/capi/include/ricemath_qinfo.h');
    preg_match_all('/\b(rm_qinfo_[a-z0-9_]+)\s*\(/', $text, $m);

    return array_values(array_unique($m[1]));
}
