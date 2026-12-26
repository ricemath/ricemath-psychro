using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using RiceMath.Psychro;

// Replay of the uncertain comfort reference rows (1e-8 relative, as the Rust test), the process
// forms, and one invalid input for each function.
internal static class ComfortUncertainTests
{
    private static Measured M(double v, double s) => new(v, s);

    private static bool Close(double got, double want) => Math.Abs(got - want) <= 1e-8 * Math.Max(Math.Abs(want), 1e-3);

    private static void Rejects(string name, Func<object> call, List<string> failures)
    {
        try
        {
            call();
            failures.Add($"{name}: bad standard deviation was accepted");
        }
        catch (PsychroException)
        {
        }
    }

    public static void Run(string header, List<string> failures)
    {
        string root = Path.GetFullPath(Path.Combine(Path.GetDirectoryName(header)!, "../.."));
        Dictionary<string, int> seen = [];
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests/fixtures/comfort/comfort.tsv")))
        {
            string[] t = line.Split('\t');
            if (line.StartsWith('#') || !t[0].EndsWith("_u", StringComparison.Ordinal) || t[0] == "mix_streams_u" || t[0] == "coil_loads_u")
            {
                continue;
            }

            double[] x = new double[6];
            for (int i = 0; i < 6; i++)
            {
                x[i] = double.Parse(t[i + 1], CultureInfo.InvariantCulture);
            }

            Measured a = M(x[0], x[2]);
            Measured b = M(x[1], x[3]);
            MeasuredOut r;
            switch (t[0])
            {
                case "heat_index_f_u": r = Psychro.HeatIndexFU(a, b, x[4]); break;
                case "wind_chill_f_u": r = Psychro.WindChillFU(a, b, x[4]); break;
                case "wind_chill_c_u": r = Psychro.WindChillCU(a, b, x[4]); break;
                case "humidex_u": r = Psychro.HumidexU(a, b, x[4]); break;
                default: continue;
            }

            seen[t[0]] = seen.GetValueOrDefault(t[0]) + 1;
            if (!Close(r.StdDev, x[5]))
            {
                failures.Add($"{t[0]} {line}: got {r.StdDev}");
            }
        }

        foreach (string n in new[] { "heat_index_f_u", "wind_chill_f_u", "wind_chill_c_u", "humidex_u" })
        {
            if (seen.GetValueOrDefault(n) != 50)
            {
                failures.Add($"{n}: {seen.GetValueOrDefault(n)} rows replayed");
            }
        }

        MeasuredOut hc = Psychro.HeatIndexCU(M(35.0, 0.5), M(0.6, 0.03), 0.7);
        if (hc.Value != Psychro.HeatIndexC(35.0, 0.6) || hc.StdDev < 0.7)
        {
            failures.Add("heat_index_c_u: value differs from the plain function");
        }

        MeasuredOut hr = Psychro.HumidexFromRhU(M(30.0, 0.5), M(0.6, 0.03));
        if (hr.Value != Psychro.HumidexFromRh(30.0, 0.6) || hr.StdDev <= 0.0)
        {
            failures.Add("humidex_from_rh_u: value differs from the plain function");
        }

        MeasuredOutF32 f = Psychro.HumidexUF32((30f, 0.5f), (15f, 1f));
        if (Math.Abs(f.Value - Psychro.Humidex(30.0, 15.0)) > 1e-3)
        {
            failures.Add("humidex_u_f32: value differs from the plain function");
        }

        MixResultU mix = Psychro.MixStreamsU(M(1.0, 0.01), M(5.0, 0.2), M(0.004, 0.0002), M(2.0, 0.01), M(25.0, 0.2), M(0.010, 0.0002), 101325.0);
        if (mix.TDryBulb.StdDev <= 0.0 || Math.Abs(mix.DryAirFlow.StdDev - Math.Sqrt(2.0) * 0.01) > 1e-6)
        {
            failures.Add("mix_streams_u: bad deviation");
        }

        CoilLoadsU coil = Psychro.CoilLoadsU(M(1.0, 0.01), M(30.0, 0.2), M(0.014, 0.0002), M(12.0, 0.2), M(0.0085, 0.0002), M(12.0, 0.5));
        if (coil.Total.StdDev <= 0.0)
        {
            failures.Add("coil_loads_u: bad deviation");
        }

        Measured bad = M(1.0, -1.0);
        Rejects("heat_index_f_u", () => Psychro.HeatIndexFU(M(90, 0.5), M(0.5, 0.02) with { StdDev = -1 }, 0), failures);
        Rejects("heat_index_c_u", () => Psychro.HeatIndexCU(bad, M(0.5, 0), 0), failures);
        Rejects("wind_chill_f_u", () => Psychro.WindChillFU(bad, M(10, 0), 0), failures);
        Rejects("wind_chill_c_u", () => Psychro.WindChillCU(bad, M(10, 0), 0), failures);
        Rejects("humidex_u", () => Psychro.HumidexU(bad, M(10, 0), 0), failures);
        Rejects("humidex_from_rh_u", () => Psychro.HumidexFromRhU(bad, M(0.5, 0), 0), failures);
        Rejects("mix_streams_u", () => Psychro.MixStreamsU(bad, M(5, 0), M(0.004, 0), M(2, 0), M(25, 0), M(0.01, 0), 101325.0), failures);
        Rejects("coil_loads_u", () => Psychro.CoilLoadsU(bad, M(30, 0), M(0.014, 0), M(12, 0), M(0.0085, 0), M(12, 0)), failures);
    }
}
