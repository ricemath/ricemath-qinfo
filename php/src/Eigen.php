<?php
// DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_qinfo.h.

declare(strict_types=1);

namespace RiceMath\Qinfo;

/** Eigenvalues and eigenvectors of a Hermitian matrix. */
final readonly class Eigen
{
    /**
     * @param list<float> $values
     * @param list<float> $vectors
     */
    public function __construct(public array $values, public array $vectors)
    {
    }
}
