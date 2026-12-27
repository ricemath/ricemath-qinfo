<?php

declare(strict_types=1);

namespace RiceMath\Qinfo;

/**
 * The one exception of the package. It has the kind and the fields of the error detail of the
 * C library. A count that the library did not set is -1, and a value that it did not set is NAN.
 */
final class QinfoException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly int $position = -1,
        public readonly int $expected = -1,
        public readonly int $found = -1,
        public readonly int $index = -1,
        public readonly float $expectedValue = NAN,
        public readonly float $foundValue = NAN,
    ) {
        $text = $kind->name . ($field === '' ? '' : " ({$field})") . ($reason === '' ? '' : ": {$reason}");
        parent::__construct($text);
    }
}
