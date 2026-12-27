<?php

declare(strict_types=1);

namespace RiceMath\Constants;

/** The kind of an error of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case Length = 2;
    case Overflow = 3;
    case NullPointer = 4;
    case Internal = 5;

    /** Give the kind of a status code; an unknown code gives Internal. */
    public static function fromStatus(int $status): self
    {
        return self::tryFrom($status) ?? self::Internal;
    }
}
