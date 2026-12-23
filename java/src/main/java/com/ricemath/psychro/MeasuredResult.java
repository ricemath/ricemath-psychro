package com.ricemath.psychro;

import java.util.Arrays;
import java.util.List;

/**
 * One propagated output, including its gradient in input order.
 *
 * @param value nominal output
 * @param stdDev propagated standard deviation
 * @param gradient partial derivatives; exact input components are zero
 * @param warnings near_limit messages, including an input name when supplied by C
 * @param function C function name without the prefix
 * @param output C output name
 * @param unavailableReason null for an available output, otherwise the reason
 */
public record MeasuredResult(double value, double stdDev, double[] gradient,
        List<String> warnings, String function, String output, String unavailableReason) {
    /** Copies mutable input storage. */
    public MeasuredResult {
        gradient = gradient.clone();
        warnings = List.copyOf(warnings);
    }

    /** Tests availability.
     * @return whether this output can be read */
    public boolean isAvailable() {
        return unavailableReason == null;
    }

    private void requireAvailable() {
        if (!isAvailable()) {
            throw PsychroException.unavailable(function, output, unavailableReason);
        }
    }

    /**
     * Reads the nominal output.
     * @return the nominal output, with the same bits as the plain call
     * @throws PsychroException if a jump makes this output unavailable
     */
    @Override
    public double value() {
        requireAvailable();
        return value;
    }

    /**
     * Reads the uncertainty.
     * @return the propagated standard deviation
     * @throws PsychroException if this output is unavailable
     */
    @Override
    public double stdDev() {
        requireAvailable();
        return stdDev;
    }

    /**
     * Reads the gradient.
     * @return a copy of the gradient
     * @throws PsychroException if this output is unavailable
     */
    @Override
    public double[] gradient() {
        requireAvailable();
        return gradient.clone();
    }

    /** @return output, gradient, warnings and any unavailable reason */
    @Override
    public String toString() {
        return "MeasuredResult[value=" + value + ", stdDev=" + stdDev
                + ", gradient=" + Arrays.toString(gradient) + ", warnings=" + warnings
                + ", function=" + function + ", output=" + output
                + ", unavailableReason=" + unavailableReason + "]";
    }
}
