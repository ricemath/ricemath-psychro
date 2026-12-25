using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.Json;
using System.Text.RegularExpressions;
using RiceMath.Psychro;

// Replay of the comfort and air process reference rows, and the header coverage of the
// comfort header. Paths come from the C header path that Program receives.
internal static class ComfortTests
{
    private static string Key(string s) => s.Replace("_", "", StringComparison.Ordinal).ToLowerInvariant();

    private static MethodInfo Find(string cName, Type[] types)
    {
        string want = Key(cName);
        return typeof(Psychro).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .First(m => Key(m.Name) == want && m.GetParameters().Select(p => p.ParameterType).SequenceEqual(types));
    }

    public static void Run(string header, List<string> failures)
    {
        string root = Path.GetFullPath(Path.Combine(Path.GetDirectoryName(header)!, "../.."));
        string comfortHeader = Path.Combine(Path.GetDirectoryName(header)!, "ricemath_psychro_comfort.h");
        Stopwatch clock = Stopwatch.StartNew();

        // Coverage: each function of the comfort header has a public method.
        string[] names = Regex.Matches(File.ReadAllText(comfortHeader), @"int32_t rm_psychro_(\w+)\(")
            .Select(m => m.Groups[1].Value).ToArray();
        if (names.Length < 40)
        {
            failures.Add($"comfort coverage: only {names.Length} functions in the header");
        }

        foreach (string n in names)
        {
            string bare = n.EndsWith("_f32", StringComparison.Ordinal) ? n[..^4] : n;
            bool single = n.EndsWith("_f32", StringComparison.Ordinal);
            int count = typeof(Psychro).GetMethods(BindingFlags.Public | BindingFlags.Static)
                .Count(m => Key(m.Name) == Key(n) && (!single || m.GetParameters().All(p => p.ParameterType == typeof(float))));
            if (count == 0)
            {
                failures.Add($"comfort coverage: no method for {bare}");
            }
        }

        // Plain comfort rows, 1e-9 relative.
        Dictionary<string, int> seen = [];
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests/fixtures/comfort/comfort.tsv")))
        {
            string[] t = line.Split('\t');
            if (line.StartsWith('#') || t.Length < 4 || !new[] { "heat_index_f", "heat_index_c", "wind_chill_f", "wind_chill_c", "humidex" }.Contains(t[0]))
            {
                continue;
            }

            double a = double.Parse(t[1], CultureInfo.InvariantCulture);
            double b = double.Parse(t[2], CultureInfo.InvariantCulture);
            double want = double.Parse(t[3], CultureInfo.InvariantCulture);
            double got = (double)Find(t[0], [typeof(double), typeof(double)]).Invoke(null, [a, b])!;
            if (Math.Abs(got - want) > 1e-9 * Math.Max(Math.Abs(want), 1e-3))
            {
                failures.Add($"comfort replay {line}: got {got}");
            }

            seen[t[0]] = seen.GetValueOrDefault(t[0]) + 1;
        }

        if (seen.Count != 5 || seen.Values.Min() < 200)
        {
            failures.Add("comfort replay: too few rows");
        }

        // SI process rows, 1e-9 scaled.
        int rows = 0;
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests/fixtures/process/si_process.jsonl")).Skip(1))
        {
            using JsonDocument doc = JsonDocument.Parse(line);
            JsonElement r = doc.RootElement;
            string id = r.GetProperty("id").GetString()!;
            string cName = r.GetProperty("function").GetString() + "_si";
            MethodInfo m = Find(cName, Enumerable.Repeat(typeof(double), r.GetProperty("inputs").EnumerateObject().Count()).ToArray());
            Dictionary<string, double> ins = r.GetProperty("inputs").EnumerateObject()
                .ToDictionary(p => Key(p.Name), p => p.Value.GetDouble());
            object?[] args = m.GetParameters().Select(p => (object?)ins[Key(p.Name!)]).ToArray();
            object got = m.Invoke(null, args)!;
            foreach (JsonProperty e in r.GetProperty("expected").EnumerateObject())
            {
                object? v = got is double ? got : got.GetType().GetProperty(e.Name.Split('_').Select(x => char.ToUpperInvariant(x[0]) + x[1..]).Aggregate((x, y) => x + y))?.GetValue(got);
                if (e.Value.ValueKind is JsonValueKind.True or JsonValueKind.False)
                {
                    if ((bool)v! != e.Value.GetBoolean())
                    {
                        failures.Add($"process replay {id}: {e.Name}");
                    }
                }
                else
                {
                    double g = Convert.ToDouble(v, CultureInfo.InvariantCulture);
                    double w = e.Value.GetDouble();
                    if (Math.Abs(g - w) > 1e-9 * Math.Max(Math.Max(Math.Abs(g), Math.Abs(w)), 1.0))
                    {
                        failures.Add($"process replay {id}: {e.Name} got {g} want {w}");
                    }
                }
            }

            rows++;
        }

        if (rows < 50)
        {
            failures.Add($"process replay: too few rows ({rows})");
        }

        // Invalid input.
        try
        {
            _ = Psychro.HeatIndexF(double.NaN, 0.5);
            failures.Add("comfort error: NaN did not throw");
        }
        catch (PsychroException)
        {
        }

        if (Psychro.HumidexBand(33.0) != 2)
        {
            failures.Add("comfort band: 33 is not band 2");
        }

        if (clock.Elapsed.TotalSeconds > 60)
        {
            failures.Add("comfort tests took over 1 minute");
        }
    }
}
