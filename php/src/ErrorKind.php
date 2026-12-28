<?php

declare(strict_types=1);

namespace RiceMath\Psychro;

/** The kind of an error. The numbers are the kinds of the C library; 0 is not an error. */
enum ErrorKind: int
{
    case OutOfRange = 1;
    case InconsistentInputs = 2;
    case NoConvergence = 3;
    case NonFinite = 4;
    case NullPointer = 5;
    case BadStdDev = 6;
    case BadCorrelation = 7;
    case Unavailable = 8;
    case ExcessiveCount = 9;
    case BadStructSize = 10;
    case StatsMismatch = 11;
    /** The C library gave a kind that this package does not know. */
    case Unknown = 99;
    /** The C library file was not found or did not load. */
    case LibraryNotFound = 100;
    /** The PHP caller gave an argument that cannot be passed to the C library. */
    case BadArgument = 101;

    /** Return the kind of a status code of the C library. */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code & 0xff) ?? self::Unknown;
    }
}
