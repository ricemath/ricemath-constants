package com.ricemath.constants;

/**
 * A value and its standard uncertainty, both in the unit of the constant.
 *
 * @param value the value
 * @param stdDev the standard uncertainty
 */
public record Measurement(double value, double stdDev) { }
