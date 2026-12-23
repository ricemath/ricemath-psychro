import com.ricemath.psychro.ErrorKind;
import com.ricemath.psychro.Measured;
import com.ricemath.psychro.MeasuredResult;
import com.ricemath.psychro.Psychro;
import com.ricemath.psychro.PsychroException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashSet;
import java.util.Set;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.logging.Handler;
import java.util.logging.LogRecord;
import java.util.logging.Logger;

/** Given/When/Then checks of Java measured overloads against the independent reference. */
public final class UncertainTest {
    private UncertainTest() {
    }

    private static void check(boolean ok, String message) {
        if (!ok) {
            throw new AssertionError(message);
        }
    }

    private static void bits(double got, double want) {
        check(Double.doubleToRawLongBits(got) == Double.doubleToRawLongBits(want), "nominal bits");
    }

    private static void error(ErrorKind kind, String name, Runnable action) {
        try {
            action.run();
            throw new AssertionError("expected " + kind);
        } catch (PsychroException e) {
            check(e.kind() == kind, "error kind: " + e);
            check(e.getMessage().contains(name), "error names " + name + ": " + e);
        }
    }

    // Given primitive arguments, when compiled without casts, then overloads retain types and bits.
    private static void plainCalls() {
        double d = Psychro.tKelvinFromTCelsiusSi(25.0);
        float f = Psychro.tKelvinFromTCelsiusSi(25.0f);
        bits(d, 25.0 + 273.15);
        bits(f, (float) (25.0 + 273.15));
        Psychro.CalcFromRelHum a = Psychro.calcFromRelHumSi(25.0, 0.5, 101325.0);
        Psychro.CalcFromRelHum32 b = Psychro.calcFromRelHumSi(25.0f, 0.5f, 101325.0f);
        bits(b.humRatio(), (float) a.humRatio());
        bits(Psychro.tKelvinFromTCelsiusSi(Measured.exact(25.0)).value(), d);
    }

    private static double[] numbers(String text) {
        return Arrays.stream(text.split(",")).mapToDouble(Double::parseDouble).toArray();
    }

    private static MeasuredResult field(Object result, String output) throws Exception {
        return result instanceof MeasuredResult r ? r
                : (MeasuredResult) result.getClass().getMethod(ReplayTest.camel(output)).invoke(result);
    }

    private static double plainField(Object result, String output) throws Exception {
        return result instanceof Number n ? n.doubleValue()
                : (double) result.getClass().getMethod(ReplayTest.camel(output)).invoke(result);
    }

    // Given reference gradients, when every overload runs, then nominal bits, stdDev and slopes agree.
    private static void reference(Path table) throws Exception {
        int rows = 0;
        Set<String> covered = new HashSet<>();
        for (String line : Files.readAllLines(table)) {
            if (line.isBlank() || line.startsWith("#")) {
                continue;
            }
            String[] c = line.split("\t");
            String name = ReplayTest.camel(c[1] + "_" + c[0]);
            double[] v = numbers(c[3]);
            double[] g = numbers(c[4]);
            double[] sd = Arrays.stream(v).map(x -> x == 0 ? 1e-4 : Math.abs(x) * 1e-4).toArray();
            Class<?>[] measuredTypes = new Class<?>[v.length];
            Class<?>[] plainTypes = new Class<?>[v.length];
            Arrays.fill(measuredTypes, Measured.class);
            Arrays.fill(plainTypes, double.class);
            Object[] measured = new Object[v.length];
            Object[] plain = new Object[v.length];
            double variance = 0;
            for (int i = 0; i < v.length; i++) {
                measured[i] = new Measured(v[i], sd[i]);
                plain[i] = v[i];
                variance += g[i] * sd[i] * g[i] * sd[i];
            }
            Method overload = Psychro.class.getMethod(name, measuredTypes);
            MeasuredResult r = field(overload.invoke(null, measured), c[2]);
            Object p = Psychro.class.getMethod(name, plainTypes).invoke(null, plain);
            bits(r.value(), plainField(p, c[2]));
            double want = Math.sqrt(variance);
            check(Math.abs(r.stdDev() - want) / Math.max(want, 1e-300) <= 1e-9, name + " stdDev");
            double[] got = r.gradient();
            for (int i = 0; i < v.length; i++) {
                double share = Math.abs(g[i] * sd[i]) / Math.max(want, 1e-300);
                double err = share >= 1e-6 ? Math.abs((got[i] - g[i]) / g[i])
                        : Math.abs(got[i] - g[i]) * sd[i] / Math.max(want, 1e-300);
                check(err <= 1e-9, name + " gradient " + i + ": " + err);
            }
            MeasuredResult lower = field(Psychro.class.getMethod(name + "Propagate",
                    double[].class, double[].class, double[][].class).invoke(null, v, sd, null), c[2]);
            bits(lower.stdDev(), r.stdDev());
            bits(lower.value(), r.value());
            covered.add(name);
            rows++;
        }
        check(rows > 300 && covered.size() == 82, "reference covers all 82 methods present in the table");
        System.out.println("uncertain reference: " + rows + " rows, " + covered.size() + " methods");
    }

    // These four methods have no rows in the committed reference table.
    private static void additionalMethods() throws Exception {
        String[] names = {"tDewPointFromVapPresSi", "tDewPointFromVapPresIp",
                "tWetBulbFromHumRatioSi", "tWetBulbFromHumRatioIp"};
        double[][] values = {{25, 1000}, {77, 0.145}, {25, 0.008, 101325}, {77, 0.008, 14.7}};
        for (int k = 0; k < names.length; k++) {
            double[] v = values[k];
            Object[] plain = Arrays.stream(v).boxed().toArray();
            Class<?>[] types = new Class<?>[v.length];
            Arrays.fill(types, double.class);
            Method method = Psychro.class.getMethod(names[k], types);
            double[] sd = Arrays.stream(v).map(x -> Math.abs(x) * 1e-4).toArray();
            MeasuredResult r = (MeasuredResult) Psychro.class.getMethod(names[k] + "Propagate",
                    double[].class, double[].class, double[][].class).invoke(null, v, sd, null);
            bits(r.value(), (double) method.invoke(null, plain));
            for (int i = 0; i < v.length; i++) {
                double step = Math.abs(v[i]) * 1e-4;
                plain[i] = v[i] + step;
                double hi = (double) method.invoke(null, plain);
                plain[i] = v[i] - step;
                double lo = (double) method.invoke(null, plain);
                plain[i] = v[i];
                double numerical = (hi - lo) / (2 * step);
                check(Math.abs(r.gradient()[i] - numerical) <= Math.abs(numerical) * 1e-4 + 1e-10,
                        names[k] + " finite difference " + i);
            }
            Object[] measured = Arrays.stream(v).mapToObj(Measured::exact).toArray();
            Arrays.fill(types, Measured.class);
            MeasuredResult exact = (MeasuredResult) Psychro.class.getMethod(names[k], types).invoke(null, measured);
            bits(exact.value(), r.value());
            bits(exact.stdDev(), 0);
        }
    }

    // Given linked or exact inputs, when propagated, then covariance and defensive storage agree.
    private static void correlation() {
        double[] v = {25.0, 0.5};
        double[] sd = {0.1, 0.01};
        for (double rho : new double[] {-1, 0, 0.8, 1}) {
            var r = Psychro.vapPresFromRelHumSiPropagate(v, sd, new double[][] {{1, rho}, {rho, 1}});
            double[] g = r.gradient();
            double a = g[0] * sd[0];
            double b = g[1] * sd[1];
            double want = Math.sqrt(a * a + b * b + 2 * rho * a * b);
            check(Math.abs(r.stdDev() - want) <= want * 1e-14, "correlated variance");
        }
        var exact = Psychro.vapPresFromRelHumSi(Measured.exact(25), Measured.exact(0.5));
        bits(exact.stdDev(), 0);
        check(Arrays.equals(exact.gradient(), new double[2]), "exact gradients zero");
        var mixed = Psychro.vapPresFromRelHumSi(Measured.exact(25), new Measured(0.5, 0.01));
        bits(mixed.gradient()[0], 0);
        double[] copy = mixed.gradient();
        copy[1] = -1;
        check(mixed.gradient()[1] > 0, "gradient copy");
    }

    // Given invalid inputs or jumps, when called, then the binding reports reasons and names.
    private static void errors() {
        for (double sd : new double[] {-1, Double.NaN, Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY}) {
            error(ErrorKind.BAD_STD_DEV, "std_dev", () -> new Measured(1, sd));
            error(ErrorKind.BAD_STD_DEV, "t_dry_bulb.std_dev", () ->
                    Psychro.satVapPresSiPropagate(new double[] {20}, new double[] {sd}, null));
        }
        error(ErrorKind.OUT_OF_RANGE, "rel_hum", () -> Psychro.humRatioFromRelHumSi(
                Measured.exact(20), Measured.exact(2), Measured.exact(101325)));
        error(ErrorKind.NON_FINITE, "t_dry_bulb", () -> Psychro.satVapPresSi(Measured.exact(Double.NaN)));
        error(ErrorKind.BAD_STD_DEV, "std_dev", () ->
                Psychro.satVapPresSiPropagate(new double[] {20}, new double[0], null));
        error(ErrorKind.INCONSISTENT_INPUTS, "value", () ->
                Psychro.satVapPresSiPropagate(null, new double[] {1}, null));
        for (double[][] matrix : new double[][][] {
                {}, {null}, {{0}}, {{Double.NaN}}, {{1, 0}}}) {
            error(ErrorKind.BAD_CORRELATION, "correlation", () ->
                    Psychro.satVapPresSiPropagate(new double[] {20}, new double[] {1}, matrix));
        }
        error(ErrorKind.BAD_CORRELATION, "correlation", () -> Psychro.vapPresFromRelHumSiPropagate(
                new double[] {25, 0.5}, new double[] {0.1, 0.01}, new double[][] {{1, 0.5}, {0, 1}}));
        error(ErrorKind.UNAVAILABLE, "hum_ratio", () -> Psychro.humRatioFromTWetBulbSi(
                new Measured(2, 0.1), new Measured(0.05, 0.1), Measured.exact(101325)));
        var bundle = Psychro.calcFromRelHumSi(new Measured(2, 0.05), new Measured(0.69, 0.01),
                Measured.exact(101325));
        check(!bundle.tWetBulb().isAvailable() && bundle.humRatio().isAvailable(), "partial availability");
        bits(bundle.humRatio().value(), Psychro.calcFromRelHumSi(2.0, 0.69, 101325.0).humRatio());
        error(ErrorKind.UNAVAILABLE, "t_wet_bulb", () -> bundle.tWetBulb().value());
        error(ErrorKind.UNAVAILABLE, "jump", () -> bundle.tWetBulb().stdDev());
        error(ErrorKind.UNAVAILABLE, "jump", () -> bundle.tWetBulb().gradient());
        check(bundle.toString().contains("jump"), "unavailable toString");
        try {
            bundle.tWetBulb().value();
            throw new AssertionError("unavailable");
        } catch (PsychroException e) {
            check(e.function().equals("calc_from_rel_hum_si"), "unavailable function metadata");
            check(e.inputName() == null && e.inputIndex() == -1, "output error does not name an input");
        }
    }

    // Given a corner or input limit, when propagated, then results carry and log near_limit once.
    private static void warnings() {
        Logger logger = Logger.getLogger("com.ricemath.psychro");
        AtomicInteger count = new AtomicInteger();
        Handler handler = new Handler() {
            @Override public void publish(LogRecord record) {
                check(record.getLevel() == java.util.logging.Level.WARNING, "WARNING level");
                check(record.getMessage().contains("near_limit"), "log names near_limit");
                count.incrementAndGet();
            }
            @Override public void flush() { }
            @Override public void close() { }
        };
        logger.setUseParentHandlers(false);
        logger.addHandler(handler);
        try {
            var corner = Psychro.satVapPresSi(new Measured(0.01, 0.05));
            check(corner.isAvailable() && corner.stdDev() > 0 && !corner.warnings().isEmpty(), "corner");
            check(corner.toString().contains("near_limit"), "visible warning");
            check(count.get() == 1, "one corner log");
            var limit = Psychro.humRatioFromRelHumSi(new Measured(20, 0.1), new Measured(0.999, 0.01),
                    Measured.exact(101325));
            check(limit.warnings().getFirst().contains("rel_hum"), "warning names input");
            check(count.get() == 2, "one limit log");
            var bundle = Psychro.calcFromRelHumSi(new Measured(20, 0.1), new Measured(0.999, 0.01),
                    Measured.exact(101325));
            check(!bundle.warnings().isEmpty(), "bundle warnings");
            check(count.get() == 3, "one log for all bundle warnings");
            Psychro.satVapPresSi(new Measured(20, 0.05));
            check(count.get() == 3, "no warning far from seam");
            try {
                corner.warnings().add("bad");
                throw new AssertionError("mutable warnings");
            } catch (UnsupportedOperationException expected) {
                // Result warning lists must remain immutable.
            }
        } finally {
            logger.removeHandler(handler);
            logger.setUseParentHandlers(true);
        }
    }

    public static void main(String[] args) throws Exception {
        plainCalls();
        reference(Path.of(args[0]));
        additionalMethods();
        correlation();
        errors();
        warnings();
        System.out.println("uncertainty: plain calls, replay, covariance, errors, jumps and warnings OK");
    }
}
