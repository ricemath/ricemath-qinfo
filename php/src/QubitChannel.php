<?php

declare(strict_types=1);

namespace RiceMath\Qinfo;

/** The one-qubit noise channels. */
enum QubitChannel: int
{
    case BitFlip = 0;
    case PhaseFlip = 1;
    case BitPhaseFlip = 2;
    case Depolarizing = 3;
    case AmplitudeDamping = 4;
    case PhaseDamping = 5;
}
