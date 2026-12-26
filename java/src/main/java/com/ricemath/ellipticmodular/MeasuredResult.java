package com.ricemath.ellipticmodular;

import java.util.List;

/**
 * One output with a standard deviation. An output can be unavailable: then {@link #isAvailable()} is false
 * and {@link #value()}, {@link #stdDev()} and {@link #gradient()} throw {@link EllipticException}
 * with the reason.
 *
 * @param value the value, with the bits of the plain call
 * @param stdDev the standard deviation of the value
 * @param gradient the partial derivatives with respect to the inputs, in the order of the arguments
 * @param warnings the near_limit warnings; each names an input
 * @param reason the reason that the output is unavailable, or null
 */
public record MeasuredResult(double value, double stdDev, double[] gradient, List<String> warnings, String reason) {
    /** Copies the arrays so that the record keeps its value. */
    public MeasuredResult {
        gradient = gradient.clone();
        warnings = List.copyOf(warnings);
    }

    /**
     * Tests that the output has a value.
     *
     * @return false when the output is unavailable
     */
    public boolean isAvailable() {
        return reason == null;
    }

    private void need() {
        if (reason != null) {
            throw new EllipticException(ErrorKind.UNAVAILABLE, -1, "", reason, 0, new long[3], new double[2]);
        }
    }

    /**
     * Gives the value.
     *
     * @return the value
     * @throws EllipticException of kind {@link ErrorKind#UNAVAILABLE} when the output is unavailable
     */
    @Override
    public double value() {
        need();
        return value;
    }

    /**
     * Gives the standard deviation.
     *
     * @return the standard deviation
     * @throws EllipticException of kind {@link ErrorKind#UNAVAILABLE} when the output is unavailable
     */
    @Override
    public double stdDev() {
        need();
        return stdDev;
    }

    /**
     * Gives a copy of the gradient.
     *
     * @return the partial derivatives
     * @throws EllipticException of kind {@link ErrorKind#UNAVAILABLE} when the output is unavailable
     */
    @Override
    public double[] gradient() {
        need();
        return gradient.clone();
    }

    @Override
    public String toString() {
        String head = reason != null ? "unavailable (" + reason + ")" : value + " +/- " + stdDev;
        return warnings.isEmpty() ? head : head + " " + warnings;
    }
}
