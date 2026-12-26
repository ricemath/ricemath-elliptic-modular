package com.ricemath.ellipticmodular;

/**
 * A measured number: a value and its standard deviation. A standard deviation of 0 is an exact input.
 * The standard deviation has the unit of the value; for a temperature it is a difference.
 *
 * @param value the nominal value
 * @param stdDev the standard deviation, finite and not negative
 */
public record Measured(double value, double stdDev) {
    /**
     * Checks the standard deviation.
     *
     * @throws EllipticException of kind {@link ErrorKind#BAD_STD_DEV} when stdDev is negative, infinite or NaN
     */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new EllipticException(ErrorKind.BAD_STD_DEV, -1, "std_dev",
                    "std_dev must be finite and not negative, got " + stdDev, 0, new long[3], new double[2]);
        }
    }

    /**
     * Makes an exact input (standard deviation 0).
     *
     * @param x the value
     * @return the measured number with standard deviation 0
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
