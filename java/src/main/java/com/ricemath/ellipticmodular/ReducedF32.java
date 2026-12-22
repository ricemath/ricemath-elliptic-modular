package com.ricemath.ellipticmodular;

/**
 * A period ratio reduced to the fundamental domain, with the matrix that did it.
 *
 * @param tau the reduced point
 * @param a matrix entry a
 * @param b matrix entry b
 * @param c matrix entry c
 * @param d matrix entry d
 * @param etaRoot the index of the 24th root of unity of eta
 */
public record ReducedF32(ComplexF32 tau, long a, long b, long c, long d, int etaRoot) {
}
