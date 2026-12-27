<?php

declare(strict_types=1);

namespace RiceMath\Constants;

/** A value with its standard uncertainty, both in the unit of the constant. */
final readonly class Measurement
{
    public function __construct(
        public float $value,
        public float $stdDev,
    ) {
    }
}
