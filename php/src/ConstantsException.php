<?php

declare(strict_types=1);

namespace RiceMath\Constants;

/** The error of this package: an input that the library rejects, or a library that cannot load. */
final class ConstantsException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $argument,
        public readonly string $reason,
    ) {
        parent::__construct($kind->name . ' ' . $argument . ': ' . $reason);
    }
}
