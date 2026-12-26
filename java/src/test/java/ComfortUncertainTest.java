import com.ricemath.psychro.ComfortUncertain;
import com.ricemath.psychro.Measured;
import com.ricemath.psychro.PsychroException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.function.Supplier;

/** Replays the uncertain comfort reference rows at 1e-8 relative, the process forms, and invalid inputs. */
public final class ComfortUncertainTest {
    private static final List<String> FAILURES = new ArrayList<>();

    private ComfortUncertainTest() {
    }

    private static Measured m(double v, double s) {
        return new Measured(v, s);
    }

    private static void rejects(String name, Supplier<Object> call) {
        try {
            call.get();
            FAILURES.add(name + ": a bad input was accepted");
        } catch (PsychroException expected) {
            // the usual error of the language
        }
    }

    /**
     * Runs the checks.
     *
     * @param args the repository root
     * @throws Exception when the reference file cannot be read
     */
    public static void main(String[] args) throws Exception {
        Map<String, Integer> seen = new HashMap<>();
        for (String line : Files.readAllLines(Path.of(args[0], "tests/fixtures/comfort/comfort.tsv"))) {
            String[] t = line.split("\t");
            if (line.startsWith("#") || !t[0].endsWith("_u") || t[0].equals("mix_streams_u")
                    || t[0].equals("coil_loads_u")) {
                continue;
            }
            double[] x = new double[6];
            for (int i = 0; i < 6; i++) {
                x[i] = Double.parseDouble(t[i + 1]);
            }
            Measured a = m(x[0], x[2]);
            Measured b = m(x[1], x[3]);
            ComfortUncertain.Out r;
            switch (t[0]) {
                case "heat_index_f_u" -> r = ComfortUncertain.heatIndexFU(a, b, x[4]);
                case "wind_chill_f_u" -> r = ComfortUncertain.windChillFU(a, b, x[4]);
                case "wind_chill_c_u" -> r = ComfortUncertain.windChillCU(a, b, x[4]);
                case "humidex_u" -> r = ComfortUncertain.humidexU(a, b, x[4]);
                default -> {
                    continue;
                }
            }
            seen.merge(t[0], 1, Integer::sum);
            if (Math.abs(r.stdDev() - x[5]) > 1e-8 * Math.max(Math.abs(x[5]), 1e-3)) {
                FAILURES.add(t[0] + " " + line + ": got " + r.stdDev());
            }
        }
        for (String n : new String[] {"heat_index_f_u", "wind_chill_f_u", "wind_chill_c_u", "humidex_u"}) {
            if (seen.getOrDefault(n, 0) != 50) {
                FAILURES.add(n + ": " + seen.getOrDefault(n, 0) + " rows replayed");
            }
        }
        ComfortUncertain.Out hc = ComfortUncertain.heatIndexCU(m(35.0, 0.5), m(0.6, 0.03), 0.7);
        if (hc.value() != com.ricemath.psychro.Comfort.heatIndexC(35.0, 0.6) || hc.stdDev() < 0.7) {
            FAILURES.add("heat_index_c_u: value differs from the plain function");
        }
        ComfortUncertain.Out hr = ComfortUncertain.humidexFromRhU(m(30.0, 0.5), m(0.6, 0.03), 0.0);
        if (hr.value() != com.ricemath.psychro.Comfort.humidexFromRh(30.0, 0.6) || hr.stdDev() <= 0.0) {
            FAILURES.add("humidex_from_rh_u: value differs from the plain function");
        }
        ComfortUncertain.Out f = ComfortUncertain.humidexUF32(new float[] {30f, 0.5f}, new float[] {15f, 1f}, 0.0);
        if (Math.abs(f.value() - com.ricemath.psychro.Comfort.humidex(30.0, 15.0)) > 1e-3) {
            FAILURES.add("humidex_u_f32: value differs from the plain function");
        }
        ComfortUncertain.MixResultU mix = ComfortUncertain.mixStreamsU(m(1.0, 0.01), m(5.0, 0.2), m(0.004, 0.0002),
                m(2.0, 0.01), m(25.0, 0.2), m(0.010, 0.0002), 101325.0);
        if (mix.tDryBulb().stdDev() <= 0.0 || Math.abs(mix.dryAirFlow().stdDev() - Math.sqrt(2.0) * 0.01) > 1e-6) {
            FAILURES.add("mix_streams_u: bad deviation");
        }
        ComfortUncertain.CoilLoadsU coil = ComfortUncertain.coilLoadsU(m(1.0, 0.01), m(30.0, 0.2), m(0.014, 0.0002),
                m(12.0, 0.2), m(0.0085, 0.0002), m(12.0, 0.5));
        if (coil.total().stdDev() <= 0.0) {
            FAILURES.add("coil_loads_u: bad deviation");
        }
        // A negative standard deviation cannot be built in Measured, so the invalid input is a value
        // that the C function rejects.
        Measured nan = m(Double.NaN, 0.0);
        Measured ok = m(10.0, 0.0);
        rejects("heat_index_f_u", () -> ComfortUncertain.heatIndexFU(nan, m(0.5, 0.0), 0.0));
        rejects("heat_index_c_u", () -> ComfortUncertain.heatIndexCU(nan, m(0.5, 0.0), 0.0));
        rejects("wind_chill_f_u", () -> ComfortUncertain.windChillFU(nan, ok, 0.0));
        rejects("wind_chill_c_u", () -> ComfortUncertain.windChillCU(nan, ok, 0.0));
        rejects("humidex_u", () -> ComfortUncertain.humidexU(nan, ok, 0.0));
        rejects("humidex_from_rh_u", () -> ComfortUncertain.humidexFromRhU(nan, m(0.5, 0.0), 0.0));
        rejects("mix_streams_u", () -> ComfortUncertain.mixStreamsU(nan, m(5, 0), m(0.004, 0), m(2, 0), m(25, 0),
                m(0.01, 0), 101325.0));
        rejects("coil_loads_u", () -> ComfortUncertain.coilLoadsU(nan, m(30, 0), m(0.014, 0), m(12, 0),
                m(0.0085, 0), m(12, 0)));
        for (String s : FAILURES) {
            System.err.println("FAIL: " + s);
        }
        if (!FAILURES.isEmpty()) {
            System.exit(1);
        }
        System.out.println("comfort uncertain tests: ok");
    }
}
