package com.ricemath.ellipticmodular;

/**
 * A point of a curve over a prime field.
 *
 * @param infinity true for the point at infinity; x and y are then 0
 * @param x the x coordinate, an unsigned 64-bit number
 * @param y the y coordinate, an unsigned 64-bit number
 */
public record CurvePoint(boolean infinity, long x, long y) {
    /** The point at infinity. */
    public static final CurvePoint INFINITY = new CurvePoint(true, 0, 0);

    /**
     * Makes an affine point.
     *
     * @param x the x coordinate
     * @param y the y coordinate
     * @return the point
     */
    public static CurvePoint of(long x, long y) {
        return new CurvePoint(false, x, y);
    }
}
