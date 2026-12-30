<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_qinfo.h.

declare(strict_types=1);

namespace RiceMath\Qinfo;

/** Output entries and the count of the blocks that the library wrote. */
final readonly class Counted
{
    /** @param list<float> $out */
    public function __construct(public int $count, public array $out)
    {
    }
}
