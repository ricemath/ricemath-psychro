package com.ricemath.psychro;

/**
 * A value with a standard deviation in the same unit (a difference for temperatures).
 *
 * @param value nominal value, checked by the called function
 * @param stdDev finite, nonnegative standard deviation
 */
public record Measured(double value, double stdDev) {
    /**
     * Checks the standard deviation.
     *
     * @throws PsychroException if stdDev is negative or not finite
     */
    public Measured {
        if (!Double.isFinite(stdDev) || stdDev < 0.0) {
            throw new PsychroException(ErrorKind.BAD_STD_DEV, "Measured", -1, "std_dev");
        }
    }

    /**
     * Makes an exact input.
     *
     * @param value nominal value
     * @return input with zero standard deviation
     */
    public static Measured exact(double value) {
        return new Measured(value, 0.0);
    }
}
