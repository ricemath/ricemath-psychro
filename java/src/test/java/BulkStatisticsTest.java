import com.ricemath.psychro.BulkStatistics;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** Given Rust reference rows, verify statistics, unchanged calls, merged parts and C status codes. */
public final class BulkStatisticsTest {
    private BulkStatisticsTest() { }
    private static void check(boolean ok) { if (!ok) { throw new AssertionError("bulk statistics"); } }
    private static void summary(List<Double> v, BulkStatistics.Summary s) {
        v.addAll(List.of((double) s.count(), (double) s.failed(), s.mean(), s.stdDev(), s.min(),
                (double) s.minRow(), s.max(), (double) s.maxRow()));
    }
    private static void compare(BulkStatistics s, String[] f) {
        BulkStatistics.Snapshot r = s.result(); List<Double> v = new ArrayList<>(); summary(v, r.summary());
        v.add((double) r.below()[0]); v.add((double) r.atOrAbove()[0]);
        for (long c : r.counts()) { v.add((double) c); }
        v.add((double) r.histBelow()); v.add((double) r.histAbove());
        for (BulkStatistics.Summary g : r.groups()) { summary(v, g); }
        check(v.size() == f.length - 4);
        for (int i = 0; i < v.size(); i++) {
            double a = v.get(i), b = Double.parseDouble(f[i + 4]);
            check((Double.isNaN(a) && Double.isNaN(b)) || Math.abs(a - b) <= 1e-9 * Math.max(1, Math.abs(b)));
        }
    }
    private static BulkStatistics stats(int[] ids) { return new BulkStatistics(true, new double[]{50000}, 0, 100000, 10, ids, 3); }
    private static double[][] part(double[][] in, int from, int to) {
        return Arrays.stream(in).map(c -> Arrays.copyOfRange(c, from, to)).toArray(double[][]::new);
    }
    private static void replay(String[] f) {
        int n = Integer.parseInt(f[2]); boolean three = f[0].equals("moist_air_volume") || f[0].equals("moist_air_density");
        double[][] in = new double[three ? 3 : 2][n]; int[] ids = new int[n];
        for (int i = 0; i < n; i++) {
            in[0][i] = f[3].equals("true") || i % 7 == 3 ? Double.NaN : i % 45;
            in[1][i] = 0.002 + 0.00001 * (i % 100);
            if (f[0].equals("dry_air_density") || f[0].equals("hum_ratio_from_vap_pres")) { in[1][i] = 101325; }
            if (three) { in[2][i] = 101325; } ids[i] = i % 3;
        }
        try (BulkStatistics all = stats(ids)) {
            BulkStatistics.Result got = BulkStatistics.bulkWithStatistics(f[0], f[1], in, all, 0, true);
            BulkStatistics.Result plain = BulkStatistics.bulk(f[0], f[1], in);
            check(got.code() == 0 && plain.code() == 0);
            for (int i = 0; i < n; i++) { check(Double.doubleToRawLongBits(got.values()[i]) == Double.doubleToRawLongBits(plain.values()[i])); }
            check(Arrays.equals(got.status(), plain.status())); compare(all, f);
        }
        for (int cut : new int[]{0, n / 2, n}) {
            try (BulkStatistics left = stats(ids); BulkStatistics right = stats(ids)) {
                BulkStatistics.Result a = BulkStatistics.bulkWithStatistics(f[0], f[1], part(in, 0, cut), left, 0, false);
                BulkStatistics.Result b = BulkStatistics.bulkWithStatistics(f[0], f[1], part(in, cut, n), right, cut, false);
                check(a.code() == 0 && b.code() == 0 && a.values().length == 0 && left.merge(right) == 0);
                compare(left, f);
            }
        }
    }
    /** Run reference replay and rejected-input cases.
     * @param args Rust-generated reference table
     * @throws Exception on unreadable input
     */
    public static void main(String[] args) throws Exception {
        for (String line : Files.readAllLines(Path.of(args[0]))) { replay(line.split("\t")); }
        double[][] in = {{20}, {0.01}};
        try (BulkStatistics bad = new BulkStatistics(true, new double[0], 1, 0, 2, null, 0);
                BulkStatistics good = new BulkStatistics(true, new double[0], 0, 0, 0, null, 0);
                BulkStatistics group = new BulkStatistics(false, new double[0], 0, 0, 0, new int[]{3}, 3)) {
            check(BulkStatistics.bulkWithStatistics("moist_air_enthalpy", "si", in, bad, 0, true).code() == 11);
            check(BulkStatistics.bulkWithStatistics("moist_air_enthalpy", "si", in, good, -1L, true).code() == 11);
            check(BulkStatistics.bulkWithStatistics("moist_air_enthalpy", "si", in, group, 0, true).code() == 11);
            check(good.merge(bad) == 11 && good.merge(good) == 11);
        }
        System.out.println("Java bulk statistics: Rust agreement, plain calls, merge, status: ok");
    }
}
