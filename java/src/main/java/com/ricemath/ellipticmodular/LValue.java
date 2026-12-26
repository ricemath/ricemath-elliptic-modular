package com.ricemath.ellipticmodular;

/**
 * An L-series value with a bound of the rest of the series.
 *
 * @param value the value
 * @param tailBound the bound of the error that the cut of the series causes
 */
public record LValue(double value, double tailBound) {
}
