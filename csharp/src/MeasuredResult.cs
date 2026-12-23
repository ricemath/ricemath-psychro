using System;
using System.Collections.Generic;
using System.Globalization;

namespace RiceMath.Psychro;

/// <summary>One propagated output: the value, its standard deviation, the gradient and the warnings.</summary>
public sealed class MeasuredResult
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;
    private readonly string function;
    private readonly string output;
    private readonly string? reason;

    internal MeasuredResult(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string function, string output, string? reason)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        Warnings = warnings;
        this.function = function;
        this.output = output;
        this.reason = reason;
    }

    /// <summary>Gets the near_limit warnings of this output. The list is empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets a value that tells whether this output can be read.</summary>
    public bool IsAvailable => reason is null;

    /// <summary>Gets the nominal output, with the same bits as the plain call.</summary>
    /// <exception cref="PsychroException">The output is unavailable.</exception>
    public double Value => Available(value);

    /// <summary>Gets the standard deviation of the output, in the unit of the output.</summary>
    /// <exception cref="PsychroException">The output is unavailable.</exception>
    public double StdDev => Available(stdDev);

    /// <summary>Gets a copy of the gradient, one partial derivative for each input in the plain order. Exact inputs give 0.</summary>
    /// <exception cref="PsychroException">The output is unavailable.</exception>
    public double[] Gradient => IsAvailable ? (double[])gradient.Clone() : throw Unavailable();

    /// <summary>Shows the value, the standard deviation and the warnings.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        if (!IsAvailable)
        {
            return $"{output}: unavailable ({reason})";
        }

        string text = string.Create(CultureInfo.InvariantCulture, $"{value:R} +/- {stdDev:R}");
        return Warnings.Count == 0 ? text : text + " [" + string.Join("; ", Warnings) + "]";
    }

    private double Available(double x) => IsAvailable ? x : throw Unavailable();

    private PsychroException Unavailable() => PsychroException.Unavailable(function, output, reason ?? string.Empty);
}
