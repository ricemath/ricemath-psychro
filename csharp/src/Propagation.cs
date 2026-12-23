using System;
using System.Collections.Generic;

namespace RiceMath.Psychro;

/// <summary>Conversion between the C propagation entry points and the result types.</summary>
internal static class Propagation
{
    private const string Jump = "jump at a formula seam within 2 standard deviations";

    internal delegate int Entry(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, Span<double> outValue, Span<double> outStdDev, Span<int> outNote, Span<double> outGrad);

    internal static MeasuredResult[] Call(Entry entry, string function, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, string[] inputs, string[] outputs)
    {
        int n = inputs.Length;
        int m = outputs.Length;
        if (value.Length != n)
        {
            throw PsychroException.BadArgument(function, PsychroErrorKind.InconsistentInputs, $"value has {value.Length} numbers, expected {n}");
        }

        if (stdDev.Length != n)
        {
            throw PsychroException.BadArgument(function, PsychroErrorKind.BadStdDev, $"std_dev has {stdDev.Length} numbers, expected {n}");
        }

        if (!corr.IsEmpty && corr.Length != n * n)
        {
            throw PsychroException.BadArgument(function, PsychroErrorKind.BadCorrelation, $"correlation has {corr.Length} numbers, expected {n * n} (row-major {n} by {n})");
        }

        double[] ov = new double[m];
        double[] os = new double[m];
        int[] note = new int[m];
        double[] grad = new double[m * n];
        int status = entry(value, stdDev, corr, ov, os, note, grad);
        if (status != 0)
        {
            if ((status & 0xff) == 8)
            {
                throw PsychroException.Unavailable(function, string.Join(", ", outputs), Jump);
            }

            throw PsychroException.FromCode(function, status, inputs);
        }

        var result = new MeasuredResult[m];
        for (int i = 0; i < m; i++)
        {
            int code = note[i];
            var warnings = new List<string>();
            string? reason = null;
            if ((code & 0xff) == 1)
            {
                int index = (code >> 8) - 1;
                warnings.Add($"near_limit in {function}: " + (index >= 0 && index < n ? "input " + inputs[index] : "formula seam") + ", output " + outputs[i]);
            }
            else if ((code & 0xff) == 2)
            {
                reason = Jump;
            }

            result[i] = new MeasuredResult(ov[i], os[i], grad.AsSpan(i * n, n).ToArray(), warnings.AsReadOnly(), function, outputs[i], reason);
        }

        return result;
    }
}
