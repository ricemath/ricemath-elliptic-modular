package com.ricemath.ellipticmodular;

import java.math.BigInteger;

/**
 * A reduced fraction of two integers.
 *
 * @param num the numerator
 * @param den the denominator, positive
 */
public record Fraction(BigInteger num, BigInteger den) {
}
