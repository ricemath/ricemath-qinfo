<?php

declare(strict_types=1);

namespace RiceMath\Qinfo;

/**
 * The call engine. It makes the buffers of one call, makes an output buffer larger when the
 * library says that it is too short, and turns a status code into an exception.
 */
final class Core
{
    private const MAX_TRIES = 40;
    private const MAX_ENTRIES = 1 << 26;

    private static ?\FFI $ffi = null;

    /** Return the file name of the library on this system. */
    public static function libraryName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_qinfo_capi.dylib',
            'Windows' => 'ricemath_qinfo_capi.dll',
            default => 'libricemath_qinfo_capi.so',
        };
    }

    /**
     * Return the places to try, in order: RICEMATH_QINFO_LIB, the folder php/lib, the system.
     *
     * @return list<string>
     */
    public static function candidates(?string $env = null): array
    {
        $env ??= getenv('RICEMATH_QINFO_LIB');
        $list = [];
        if (is_string($env) && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . '/lib/' . self::libraryName();
        $list[] = self::libraryName();

        return $list;
    }

    /**
     * Load the library from the first place that works.
     *
     * @param list<string> $paths
     */
    public static function load(array $paths): \FFI
    {
        $decl = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach ($paths as $path) {
            try {
                return \FFI::cdef($decl, $path);
            } catch (\FFI\Exception $e) {
                $tried[] = $path . ' (' . $e->getMessage() . ')';
            }
        }
        $text = 'the library was not found; tried: ' . implode('; ', $tried);
        throw new QinfoException(ErrorKind::LibraryNotFound, 'RICEMATH_QINFO_LIB', $text);
    }

    /** Return the loaded library. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load(self::candidates());
    }

    /** Return the version text of the native library. */
    public static function version(): string
    {
        return (string) self::ffi()->rm_qinfo_version();
    }

    /**
     * Call a C function and return its outputs.
     *
     * @param list<array{0: string, 1: string, 2?: mixed}> $slots
     * @return array{arrays: array<string, list<float>>, count: int}
     */
    public static function call(string $symbol, bool $f32, array $slots): array
    {
        $sizes = [];
        foreach ($slots as $slot) {
            if ($slot[0] === 'cout' || $slot[0] === 'rout') {
                $sizes[$slot[1]] = 0; // the library names the size that it needs
            }
        }
        $short = [];
        for ($try = 0; $try < self::MAX_TRIES; ++$try) {
            $r = self::once($symbol, $f32, $slots, $sizes);
            if ($r['ok']) {
                break;
            }
            $e = $r['error'];
            $have = $sizes[$e->field] ?? null;
            $named = $e->expected > ($have ?? 0);
            if (
                $e->kind === ErrorKind::InvalidInput && $have !== null && $have < self::MAX_ENTRIES
                && ($named || str_contains($e->reason, 'too short'))
            ) {
                // the library names the size when it knows it; otherwise the buffer doubles
                if (!$named) {
                    $short[$e->field] = $have;
                }
                $sizes[$e->field] = $named ? $e->expected : max(1, $have * 2);
                continue;
            }
            throw $e;
        }
        if (!isset($r) || !$r['ok']) {
            throw new QinfoException(ErrorKind::UnknownError, '', 'the buffer size did not settle');
        }
        // After doubling, find the smallest size that works, so that the result has no padding.
        foreach ($short as $field => $low) {
            $high = $sizes[$field];
            while ($high - $low > 1) {
                $sizes[$field] = intdiv($low + $high, 2);
                $again = self::once($symbol, $f32, $slots, $sizes);
                if ($again['ok']) {
                    $high = $sizes[$field];
                    $r = $again;
                } else {
                    $low = $sizes[$field];
                }
            }
            $sizes[$field] = $high;
        }

        return $r['result'];
    }

    /**
     * Make the buffers and call once.
     *
     * @param list<array{0: string, 1: string, 2?: mixed}> $slots
     * @param array<string, int> $sizes
     * @return array{ok: true, result: array{arrays: array<string, list<float>>, count: int}}|array{ok: false, error: QinfoException}
     */
    private static function once(string $symbol, bool $f32, array $slots, array $sizes): array
    {
        $ffi = self::ffi();
        $real = $f32 ? 'float' : 'double';
        $cplx = $f32 ? 'rm_qinfo_complex_f32' : 'rm_qinfo_complex';
        $args = [];
        $outs = [];
        $count = null;
        foreach ($slots as $slot) {
            $value = $slot[2] ?? null;
            switch ($slot[0]) {
                case 'size':
                case 'i32':
                    $args[] = (int) $value;
                    break;
                case 'real':
                    $args[] = (float) $value;
                    break;
                case 'cin':
                    $list = array_values((array) $value);
                    if (count($list) % 2 !== 0) {
                        $text = 'a complex array holds re, im pairs, so its length must be even';
                        throw new QinfoException(ErrorKind::InvalidInput, $slot[1], $text);
                    }
                    $buf = $ffi->new($cplx . '[' . max(1, intdiv(count($list), 2)) . ']');
                    for ($i = 0; $i + 1 < count($list); $i += 2) {
                        $buf[$i >> 1]->re = (float) $list[$i];
                        $buf[$i >> 1]->im = (float) $list[$i + 1];
                    }
                    $args[] = $buf;
                    $args[] = intdiv(count($list), 2);
                    break;
                case 'rin':
                case 'r3in':
                case 'i32in':
                case 'sizein':
                    $type = ['rin' => $real, 'r3in' => $real, 'i32in' => 'int32_t', 'sizein' => 'size_t'][$slot[0]];
                    $list = array_values((array) $value);
                    $buf = $ffi->new($type . '[' . max(1, count($list)) . ']');
                    foreach ($list as $i => $x) {
                        $buf[$i] = $type === $real ? (float) $x : (int) $x;
                    }
                    $args[] = $buf;
                    if ($slot[0] !== 'r3in') {
                        $args[] = count($list);
                    }
                    break;
                case 'cout':
                    $n = $sizes[$slot[1]];
                    $outs[$slot[1]] = ['c', $buf = $ffi->new($cplx . '[' . max(1, $n) . ']'), $n];
                    $args[] = $buf;
                    $args[] = $n;
                    break;
                case 'rout':
                    $n = $sizes[$slot[1]];
                    $outs[$slot[1]] = ['r', $buf = $ffi->new($real . '[' . max(1, $n) . ']'), $n];
                    $args[] = $buf;
                    $args[] = $n;
                    break;
                case 'res':
                    $n = (int) $value;
                    $outs[$slot[1]] = ['r', $buf = $ffi->new($real . '[' . $n . ']'), $n];
                    $args[] = $buf;
                    break;
                case 'cnt':
                    $count = $ffi->new('size_t[1]');
                    $args[] = $count;
                    break;
                default:
                    throw new \LogicException('unknown slot ' . $slot[0]);
            }
        }
        $detail = $ffi->new('rm_qinfo_error_detail[1]');
        $args[] = $detail;
        $status = $ffi->$symbol(...$args);
        if ($status === 0) {
            return ['ok' => true, 'result' => self::collect($outs, $count)];
        }
        $set = (int) $detail[0]->set;
        $error = new QinfoException(
            ErrorKind::ofStatus($status),
            \FFI::string($detail[0]->field),
            \FFI::string($detail[0]->reason),
            $status >= 256 ? ($status >> 8) - 1 : -1,
            ($set & 1) !== 0 ? (int) $detail[0]->expected : -1,
            ($set & 2) !== 0 ? (int) $detail[0]->found : -1,
            ($set & 4) !== 0 ? (int) $detail[0]->index : -1,
            ($set & 8) !== 0 ? (float) $detail[0]->expected_value : NAN,
            ($set & 16) !== 0 ? (float) $detail[0]->found_value : NAN,
        );

        return ['ok' => false, 'error' => $error];
    }

    /**
     * Read the output buffers after a successful call.
     *
     * @param array<string, array{0: string, 1: \FFI\CData, 2: int}> $outs
     * @return array{arrays: array<string, list<float>>, count: int}
     */
    private static function collect(array $outs, ?\FFI\CData $count): array
    {
        $arrays = [];
        foreach ($outs as $name => [$type, $buf, $n]) {
            $list = [];
            for ($i = 0; $i < $n; ++$i) {
                if ($type === 'c') {
                    $list[] = (float) $buf[$i]->re;
                    $list[] = (float) $buf[$i]->im;
                } else {
                    $list[] = (float) $buf[$i];
                }
            }
            $arrays[$name] = $list;
        }

        return ['arrays' => $arrays, 'count' => $count === null ? 0 : (int) $count[0]];
    }
}
