using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using RiceMath.Psychro;

// Tests of the measured overloads: reference replay, plain calls, errors and the README example.
internal static class Uncertain
{
    private static readonly double[] Spread = [0.05, 0.002, 20.0];

    // Given the reference table, when the overloads run, then Value, StdDev and gradient agree with it.
    internal static void Replay(string table, List<string> failures)
    {
        int rows = 0;
        foreach (string line in File.ReadLines(table))
        {
            if (line.StartsWith('#') || line.Trim().Length == 0)
            {
                continue;
            }

            string[] t = line.Split('\t');
            string method = Pascal(t[1] + "_" + t[0]);
            double[] x = t[3].Split(',').Select(s => double.Parse(s, CultureInfo.InvariantCulture)).ToArray();
            double[] g = t[4].Split(',').Select(s => double.Parse(s, CultureInfo.InvariantCulture)).ToArray();
            double[] u = x.Select((v, i) => Spread[i % 3]).ToArray();
            MethodInfo? plain = typeof(Psychro).GetMethods().FirstOrDefault(m => m.Name == method && m.GetParameters().All(p => p.ParameterType == typeof(double)));
            MethodInfo? meas = typeof(Psychro).GetMethods().FirstOrDefault(m => m.Name == method && m.GetParameters().All(p => p.ParameterType == typeof(Measured)));
            if (plain is null || meas is null)
            {
                failures.Add($"uncertain replay: no overloads {method}");
                continue;
            }

            object?[] pa = x.Select(v => (object)v).ToArray();
            object?[] ma = x.Select((v, i) => (object)new Measured(v, u[i])).ToArray();
            object? rm;
            object? rp;
            try
            {
                rm = meas.Invoke(null, ma);
                rp = plain.Invoke(null, pa);
            }
            catch (TargetInvocationException e)
            {
                failures.Add($"uncertain replay {method}({t[3]}): {e.InnerException?.Message}");
                continue;
            }

            string output = t[2];
            MeasuredResult r = rm is MeasuredResult single ? single : (MeasuredResult)rm!.GetType().GetProperty(Pascal(output))!.GetValue(rm)!;
            double plainValue = rp is double d ? d : (double)rp!.GetType().GetProperty(Pascal(output))!.GetValue(rp)!;
            if (!r.IsAvailable)
            {
                continue;
            }

            rows++;
            if (BitConverter.DoubleToInt64Bits(r.Value) != BitConverter.DoubleToInt64Bits(plainValue))
            {
                failures.Add($"uncertain replay {method}.{output}: value differs from the plain call");
            }

            double[] got = r.Gradient;
            double variance = 0;
            for (int i = 0; i < g.Length; i++)
            {
                if (Math.Abs(got[i] - g[i]) > (1e-6 * Math.Abs(g[i])) + 1e-12)
                {
                    failures.Add($"uncertain replay {method}.{output}: gradient {i} is {got[i]}, table {g[i]}");
                }

                variance += got[i] * got[i] * u[i] * u[i];
            }

            if (r.Warnings.Count == 0 && Math.Abs(r.StdDev - Math.Sqrt(variance)) > 1e-9 * Math.Sqrt(variance) + 1e-300)
            {
                failures.Add($"uncertain replay {method}.{output}: std dev {r.StdDev} differs from the gradient");
            }
        }

        if (rows < 100)
        {
            failures.Add($"uncertain replay: only {rows} rows were checked");
        }
    }

    // Given plain calls with double and float arguments, when they are compiled and run, then they compile without a cast.
    internal static void PlainCalls(List<string> failures)
    {
        double d = Psychro.SatVapPresSi(25.0);
        float f = Psychro.SatVapPresSi(25.0f);
        if (Math.Abs(d - f) > 0.1 || BitConverter.DoubleToInt64Bits(d) != BitConverter.DoubleToInt64Bits(Psychro.SatVapPresSi(25.0)))
        {
            failures.Add("plain calls: double and float results disagree");
        }

        MeasuredResult m = Psychro.SatVapPresSi(Measured.Exact(25.0));
        if (BitConverter.DoubleToInt64Bits(m.Value) != BitConverter.DoubleToInt64Bits(d) || m.StdDev != 0.0)
        {
            failures.Add("exact input: value or std dev wrong");
        }
    }

    internal static void Errors(List<string> failures)
    {
        foreach (double bad in new[] { -1.0, double.PositiveInfinity, double.NaN })
        {
            try
            {
                Psychro.SatVapPresSi(new Measured(25.0, bad));
                failures.Add($"bad std dev {bad}: no error");
            }
            catch (PsychroException e) when (e.Kind == PsychroErrorKind.BadStdDev && e.Message.Contains("std_dev", StringComparison.Ordinal))
            {
            }
        }

        try
        {
            Psychro.SatVapPresSi(new Measured(1e9, 0.1));
            failures.Add("nominal out of range: no error");
        }
        catch (PsychroException e) when (e.Kind != PsychroErrorKind.BadStdDev)
        {
        }

        try
        {
            Psychro.SatVapPresSiPropagate([25.0], [0.1], [1.0, 0.0, 0.0]);
            failures.Add("bad correlation size: no error");
        }
        catch (PsychroException e) when (e.Kind == PsychroErrorKind.BadCorrelation)
        {
        }

        MeasuredResult r = Psychro.HumRatioFromRelHumSi(new Measured(25.0, 0.1), new Measured(0.995, 0.01), Measured.Exact(101325.0));
        if (r.Warnings.Count != 1 || !r.Warnings[0].Contains("rel_hum", StringComparison.Ordinal) || !r.ToString().Contains("near_limit", StringComparison.Ordinal))
        {
            failures.Add("near_limit warning missing or does not name the input: " + r);
        }
    }

    // Given csharp/README.md, when its examples run, then the output is equal to the page.
    internal static void Readme(string readme, List<string> failures)
    {
        string page = File.ReadAllText(readme);
        foreach ((string code, string expected) in Examples())
        {
            string block = "```csharp\n" + code + "```\n\nOutput:\n\n```text\n" + expected + "```";
            if (!page.Contains(block, StringComparison.Ordinal))
            {
                failures.Add("README uncertainty example differs from the page:\n" + expected);
            }
        }
    }

    internal static IEnumerable<(string Code, string Output)> Examples()
    {
        var t = new Measured(25.0, 0.1);
        MeasuredResult p = Psychro.SatVapPresSi(t);
        string first = string.Create(CultureInfo.InvariantCulture, $"{p.Value:F3} +/- {p.StdDev:F3} Pa\n");
        yield return (
            "var t = new Measured(25.0, 0.1);\nMeasuredResult p = Psychro.SatVapPresSi(t);\n"
            + "Console.WriteLine($\"{p.Value:F3} +/- {p.StdDev:F3} Pa\");\n",
            first);
        MeasuredResult w = Psychro.HumRatioFromRelHumSi(t, new Measured(0.995, 0.01), Measured.Exact(101325.0));
        string second = string.Create(CultureInfo.InvariantCulture, $"{w.Value:F6} +/- {w.StdDev:F6} kg/kg\n") + w.Warnings[0] + "\n";
        yield return (
            "MeasuredResult w = Psychro.HumRatioFromRelHumSi(t, new Measured(0.995, 0.01), Measured.Exact(101325.0));\n"
            + "Console.WriteLine($\"{w.Value:F6} +/- {w.StdDev:F6} kg/kg\");\nConsole.WriteLine(w.Warnings[0]);\n",
            second);
    }

    private static string Pascal(string s) =>
        string.Concat(s.Split('_').Select(x => x.Length == 0 ? x : char.ToUpperInvariant(x[0]) + x[1..]));
}
