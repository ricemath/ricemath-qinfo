<?php

declare(strict_types=1);

namespace RiceMath\Qinfo;

/** The kind of an error: the kinds of the C library and one kind of the package. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;
    case LibraryNotFound = 100;

    /** Return the kind of a status code of the C library. */
    public static function ofStatus(int $status): self
    {
        return self::tryFrom($status & 255) ?? self::UnknownError;
    }
}
