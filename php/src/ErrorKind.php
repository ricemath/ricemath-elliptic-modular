<?php

declare(strict_types=1);

namespace RiceMath\EllipticModular;

/** The kind of an error. The numbers are the kinds of the C library. */
enum ErrorKind: int
{
    case LibraryNotFound = 0;
    case InvalidInput = 1;
    case Unsupported = 2;
    case NoValue = 3;
    case NoConvergence = 4;
    case NullPointer = 5;
    case Panic = 6;
    case UnknownError = 7;
    case BadStdDev = 8;
    case BadCorrelation = 9;
    case Unavailable = 10;

    /** Give the kind of a status code of the C library (the low byte). */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code & 0xFF) ?? self::UnknownError;
    }
}
