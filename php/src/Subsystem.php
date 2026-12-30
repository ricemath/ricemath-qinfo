<?php

declare(strict_types=1);

namespace RiceMath\Qinfo;

/** The part of a two-part system that a call keeps or transposes. */
enum Subsystem: int
{
    case A = 0;
    case B = 1;
}
