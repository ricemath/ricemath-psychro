using System;

namespace RiceMath.Psychro;

/// <summary>A measured number: a nominal value and its standard deviation, in the unit of the input.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation. Zero means exact. For a temperature it is a difference.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Makes an exact input, with a standard deviation of zero.</summary>
    /// <param name="value">The exact value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double value) => new(value, 0.0);

    /// <summary>Checks the standard deviation.</summary>
    /// <returns>This number.</returns>
    /// <exception cref="PsychroException">The standard deviation is negative, infinite or NaN (kind <see cref="PsychroErrorKind.BadStdDev"/>).</exception>
    public Measured Check() =>
        double.IsFinite(StdDev) && StdDev >= 0.0
            ? this
            : throw PsychroException.BadArgument("measured", PsychroErrorKind.BadStdDev, $"std_dev {StdDev} is not finite and nonnegative");
}
