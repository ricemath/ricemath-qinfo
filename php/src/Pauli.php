<?php

declare(strict_types=1);

namespace RiceMath\Qinfo;

/** One Pauli operator. */
enum Pauli: int
{
    case I = 0;
    case X = 1;
    case Y = 2;
    case Z = 3;
}
