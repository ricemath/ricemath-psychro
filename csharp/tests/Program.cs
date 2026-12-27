using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;
using RiceMath.Psychro;

// Usage: RiceMath.Psychro.Tests <replay table> <C header> <README> <uncertain table>
// Exit code 0 when every test passes, 1 when one fails.
internal static class Program
{
    private static readonly List<string> Failures = [];

    private static int Main(string[] args)
    {
        if (args.Length != 4)
        {
            Console.Error.WriteLine("usage: RiceMath.Psychro.Tests <replay table> <C header> <README> <uncertain table>");
            return 2;
        }

        Run("coverage of the header", () => Coverage(args[1], args[2]));
        Run("replay of the table", () => Replay(args[0]));
        Run("comfort and process replay", () => ComfortTests.Run(args[1], Failures));
        Run("uncertain comfort and process", () => ComfortUncertainTests.Run(args[1], Failures));
        Run("bulk statistics", BulkTests.Run);
        Run("error contract", ErrorContract);
        Run("loader message", LoaderMessage);
        Run("four threads", Threads);
        Run("README page", () => Page(args[2]));
        Run("uncertain replay", () => Uncertain.Replay(args[3], Failures));
        Run("plain calls", () => Uncertain.PlainCalls(Failures));
        Run("uncertain errors", () => Uncertain.Errors(Failures));
        Run("uncertain README", () => Uncertain.Readme(args[2], Failures));

        foreach (string f in Failures)
        {
            Console.Error.WriteLine("FAIL: " + f);
        }

        Console.WriteLine(Failures.Count == 0 ? "C# tests: ok" : $"C# tests: {Failures.Count} failure(s)");
        return Failures.Count == 0 ? 0 : 1;
    }

    private static void Run(string name, Action test)
    {
        try
        {
            test();
        }
        catch (Exception e)
        {
            Failures.Add($"{name}: {e.GetType().Name}: {e.Message}");
        }
    }

    private static string Pascal(string s) =>
        string.Concat(s.Split('_').Select(x => x.Length == 0 ? x : char.ToUpperInvariant(x[0]) + x[1..]));

    private static double Num(string t) => t.ToLowerInvariant() switch
    {
        "inf" or "+inf" or "infinity" => double.PositiveInfinity,
        "-inf" or "-infinity" => double.NegativeInfinity,
        "nan" or "+nan" or "-nan" => double.NaN,
        _ => double.Parse(t, CultureInfo.InvariantCulture),
    };

    private static MethodInfo? Find(string name, Type? first)
    {
        MethodInfo? found = null;
        foreach (MethodInfo m in typeof(Psychro).GetMethods(BindingFlags.Public | BindingFlags.Static))
        {
            ParameterInfo[] p = m.GetParameters();
            if (m.Name == name && ((p.Length == 0 && first is null) || (p.Length > 0 && p[0].ParameterType == first)))
            {
                found = m;
            }
        }

        return found;
    }

    private static void Coverage(string header, string readme)
    {
        string text = File.ReadAllText(header);
        string page = File.ReadAllText(readme);
        var names = Regex.Matches(text, @"^(?:int32_t|const char \*)\s*(rm_psychro_\w+)\(", RegexOptions.Multiline)
            .Select(m => m.Groups[1].Value).ToList();
        if (names.Count < 100)
        {
            throw new InvalidOperationException($"only {names.Count} functions found in the header");
        }

        foreach (string n in names)
        {
            if (n.Contains("_batch", StringComparison.Ordinal) || n.StartsWith("rm_psychro_stats_", StringComparison.Ordinal))
            {
                // The batch form and its statistics structure are for Rust, the C library and Python only; C# has no wrapper.
                continue;
            }

            bool f32 = n.EndsWith("_f32", StringComparison.Ordinal);
            string bare = f32 ? n[..^4] : n;
            string method = Pascal(bare["rm_psychro_".Length..]);
            Type? first = f32 ? typeof(float) : typeof(double);
            MethodInfo? m = Find(method, first) ?? Find(method, null);
            if (m is null && !page.Contains("`" + n + "`", StringComparison.Ordinal))
            {
                Failures.Add($"coverage: {n} has no method {method} and no entry in the README list");
            }
        }
    }

    private static void Replay(string table)
    {
        int values = 0;
        int errors = 0;
        foreach (string line in File.ReadLines(table))
        {
            string[] t = line.Trim().Split((char[]?)null, StringSplitOptions.RemoveEmptyEntries);
            if (t.Length < 5 || (t[0] != "V" && t[0] != "E"))
            {
                continue;
            }

            bool f32 = t[4] == "f32";
            string method = Pascal(t[2] + "_" + t[3]);
            MethodInfo? m = Find(method, f32 ? typeof(float) : typeof(double));
            if (m is null)
            {
                Failures.Add($"replay {t[1]}: no method {method}");
                continue;
            }

            int nin = m.GetParameters().Length;
            object[] input = new object[nin];
            for (int i = 0; i < nin; i++)
            {
                double v = Num(t[5 + i]);
                input[i] = f32 ? (object)(float)v : v;
            }

            object? r;
            try
            {
                r = m.Invoke(null, input);
            }
            catch (TargetInvocationException e) when (e.InnerException is PsychroException)
            {
                if (t[0] == "V")
                {
                    Failures.Add($"replay {t[1]}: unexpected error {e.InnerException.Message}");
                }

                errors++;
                continue;
            }

            if (t[0] == "E")
            {
                Failures.Add($"replay {t[1]}: expected an error, got a value");
                continue;
            }

            double[] got = Outputs(r!);
            double tol = Num(t[5 + nin]);
            int n = int.Parse(t[6 + nin], CultureInfo.InvariantCulture);
            for (int j = 0; j < n; j++)
            {
                int k = int.Parse(t[7 + nin + (4 * j)], CultureInfo.InvariantCulture);
                double want = Num(t[8 + nin + (4 * j)]);
                double a = Num(t[9 + nin + (4 * j)]);
                double s = Num(t[10 + nin + (4 * j)]);
                double den = (a * Math.Abs(want)) + s;
                if (f32)
                {
                    want = (float)want;
                }

                double d = Math.Abs(got[k] - want);
                double e = den > 0 ? d / den : d;
                if (!(e <= tol) && !(double.IsNaN(want) && double.IsNaN(got[k])) && got[k] != want)
                {
                    Failures.Add($"replay {t[1]} {method} output {k}: got {got[k]} want {want}");
                }
            }

            values++;
        }

        if (values < 100 || errors < 1)
        {
            Failures.Add($"replay: too few rows ({values} values, {errors} errors)");
        }

        Console.WriteLine($"replay: {values} value rows, {errors} error rows");
    }

    private static double[] Outputs(object r)
    {
        if (r is double d)
        {
            return [d];
        }

        if (r is float f)
        {
            return [f];
        }

        return r.GetType().GetProperties(BindingFlags.Public | BindingFlags.Instance)
            .Where(p => p.PropertyType == typeof(double) || p.PropertyType == typeof(float))
            .OrderBy(p => p.MetadataToken)
            .Select(p => Convert.ToDouble(p.GetValue(r), CultureInfo.InvariantCulture)).ToArray();
    }

    private static void ErrorContract()
    {
        PsychroException e = Expect(() => Psychro.HumRatioFromRelHumSi(20.0, 2.0, 101325.0));
        Check(e.Kind == PsychroErrorKind.OutOfRange, "kind of out-of-range input");
        Check(e.InputName == "rel_hum" && e.InputIndex == 1, "input name and index");
        Check(e.Function == "hum_ratio_from_rel_hum_si", "function name");
        Check(e.Message == "out_of_range in hum_ratio_from_rel_hum_si: input rel_hum (number 1)", "message: " + e.Message);
        PsychroException nan = Expect(() => Psychro.HumRatioFromRelHumSi(double.NaN, 0.5, 101325.0));
        Check(nan.Kind == PsychroErrorKind.NonFinite, "kind of NaN input");
        PsychroException single = Expect(() => Psychro.HumRatioFromRelHumSi(20.0f, 2.0f, 101325.0f));
        Check(single.Kind == PsychroErrorKind.OutOfRange, "kind of the float form");
        Check(Psychro.Version().Length > 0, "version text");
        Check(Math.Abs(Psychro.TKelvinFromTCelsiusSi(25.0) - 298.15) < 1e-9, "kelvin of 25 degC");
    }

    private static PsychroException Expect(Action call)
    {
        try
        {
            call();
        }
        catch (PsychroException e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception was thrown");
    }

    private static void Check(bool ok, string what)
    {
        if (!ok)
        {
            Failures.Add("check: " + what);
        }
    }

    private static void LoaderMessage()
    {
        // The loader text names the variable and the file; read it from a failing load in a child path.
        Type native = typeof(Psychro).Assembly.GetType("RiceMath.Psychro.Native")!;
        MethodInfo missing = native.GetMethod("Missing", BindingFlags.NonPublic | BindingFlags.Static)!;
        var e = (Exception)missing.Invoke(null, ["test"])!;
        Check(e.Message.Contains("RICEMATH_PSYCHRO_LIB", StringComparison.Ordinal), "message names the variable");
        Check(e.Message.Contains("ricemath_psychro_capi", StringComparison.Ordinal), "message names the file");
    }

    private static void Threads()
    {
        double expect = Psychro.HumRatioFromRelHumSi(20.0, 0.5, 101325.0);
        int bad = 0;
        var threads = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
        {
            for (int i = 0; i < 20000; i++)
            {
                if (Psychro.HumRatioFromRelHumSi(20.0, 0.5, 101325.0) != expect)
                {
                    Interlocked.Increment(ref bad);
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Check(bad == 0, $"{bad} thread results differ from the single-thread result");
    }

    private static void Page(string readme)
    {
        string page = File.ReadAllText(readme);
        Check(page.Contains("```csharp", StringComparison.Ordinal) && page.Contains("Output:", StringComparison.Ordinal), "complete example with output");
        Check(page.Contains("## How to read an error", StringComparison.Ordinal) && page.Contains("PsychroException", StringComparison.Ordinal), "error example");
        Check(page.Contains("```fsharp", StringComparison.Ordinal) && page.Contains("```vb", StringComparison.Ordinal), "F# and Visual Basic examples");
        foreach (string name in new[] { "CalcFromRelHum", "HumRatioFromRelHum", "DryAirDensity", "TKelvinFromTCelsius" })
        {
            Check(page.Contains($"### `{name}`", StringComparison.Ordinal), "function section " + name);
        }
    }
}
