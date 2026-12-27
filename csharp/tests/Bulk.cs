using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using RiceMath.Psychro;

// Given Rust reference rows, verify statistics, unchanged calls, merged parts and numeric C status codes.
internal static class BulkTests
{
    private static void Check(bool ok) { if (!ok) { throw new InvalidOperationException("bulk statistics"); } }
    private static IEnumerable<double> Fields(BulkStatistics.SummaryResult s) => [s.Count, s.Failed, s.Mean, s.StdDev, s.Min, s.MinRow, s.Max, s.MaxRow];
    private static BulkStatistics Stats(uint[] ids) => new(summary: true, limits: [50000], low: 0, high: 100000, bins: 10, groupIds: ids, groupCount: 3);
    private static void Compare(BulkStatistics s, string[] f)
    {
        double[] got = Fields(s.Summary).Concat(s.Below.Select(x => (double)x)).Concat(s.AtOrAbove.Select(x => (double)x))
            .Concat(s.Counts.Select(x => (double)x)).Concat([(double)s.HistBelow, (double)s.HistAbove]).Concat(s.Groups.SelectMany(Fields)).ToArray();
        Check(got.Length == f.Length - 4);
        for (int i = 0; i < got.Length; i++)
        {
            double a = got[i], b = double.Parse(f[i + 4], CultureInfo.InvariantCulture);
            Check((double.IsNaN(a) && double.IsNaN(b)) || Math.Abs(a - b) <= 1e-9 * Math.Max(1, Math.Abs(b)));
        }
    }
    internal static void Run()
    {
        foreach (string line in File.ReadLines("target/gate/bulk-reference.tsv"))
        {
            string[] f = line.Split('\t'); int n = int.Parse(f[2], CultureInfo.InvariantCulture);
            bool three = f[0] == "moist_air_volume" || f[0] == "moist_air_density";
            double[][] input = Enumerable.Range(0, three ? 3 : 2).Select(_ => new double[n]).ToArray(); uint[] ids = new uint[n];
            for (int i = 0; i < n; i++)
            {
                input[0][i] = f[3] == "true" || i % 7 == 3 ? double.NaN : i % 45;
                input[1][i] = 0.002 + 0.00001 * (i % 100);
                if (f[0] == "dry_air_density" || f[0] == "hum_ratio_from_vap_pres") { input[1][i] = 101325; }
                if (three) { input[2][i] = 101325; }
                ids[i] = (uint)(i % 3);
            }
            using var all = Stats(ids);
            var got = BulkStatistics.Bulk(f[0], f[1], input, stats: all); var plain = BulkStatistics.Bulk(f[0], f[1], input);
            Check(got.Code == 0 && plain.Code == 0 && got.Status.SequenceEqual(plain.Status));
            Check(got.Values.Select(BitConverter.DoubleToInt64Bits).SequenceEqual(plain.Values.Select(BitConverter.DoubleToInt64Bits)));
            Compare(all, f);
            foreach (int cut in new[] { 0, n / 2, n })
            {
                using var left = Stats(ids); using var right = Stats(ids);
                var a = BulkStatistics.Bulk(f[0], f[1], input.Select(c => c[..cut]).ToArray(), left, values: false);
                var b = BulkStatistics.Bulk(f[0], f[1], input.Select(c => c[cut..]).ToArray(), right, (ulong)cut, false);
                Check(a.Code == 0 && b.Code == 0 && a.Values.Length == 0 && left.Merge(right) == 0); Compare(left, f);
            }
        }
        double[][] one = [[20], [0.01]];
        using var bad = new BulkStatistics(summary: true, low: 1, high: 0, bins: 2);
        using var good = new BulkStatistics(summary: true);
        using var group = new BulkStatistics(groupIds: [3], groupCount: 3);
        Check(BulkStatistics.Bulk("moist_air_enthalpy", "si", one, bad).Code == 11);
        Check(BulkStatistics.Bulk("moist_air_enthalpy", "si", one, good, ulong.MaxValue).Code == 11);
        Check(BulkStatistics.Bulk("moist_air_enthalpy", "si", one, group).Code == 11);
        Check(good.Merge(bad) == 11 && good.Merge(good) == 11);
        Console.WriteLine("C# bulk statistics: Rust agreement, plain calls, merge, status: ok");
    }
}
