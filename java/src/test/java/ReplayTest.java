import com.ricemath.psychro.ErrorKind;
import com.ricemath.psychro.Psychro;
import com.ricemath.psychro.PsychroException;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.RecordComponent;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/**
 * Replays the rows of the C replay table (V rows: values, E rows: errors) through the Java methods.
 * Usage: ReplayTest table.txt
 */
public final class ReplayTest {
    private ReplayTest() {
    }

    static String camel(String s) {
        String[] p = s.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
    }

    /** Reads a number as the C library writes it: also inf, -inf and nan. */
    static double num(String t) {
        switch (t.toLowerCase(java.util.Locale.ROOT)) {
            case "inf", "+inf", "infinity":
                return Double.POSITIVE_INFINITY;
            case "-inf", "-infinity":
                return Double.NEGATIVE_INFINITY;
            case "nan", "+nan", "-nan":
                return Double.NaN;
            default:
                return Double.parseDouble(t);
        }
    }

    static double[] outputs(Object r) throws ReflectiveOperationException {
        if (r instanceof Number n) {
            return new double[] {n.doubleValue()};
        }
        RecordComponent[] cs = r.getClass().getRecordComponents();
        double[] out = new double[cs.length];
        for (int i = 0; i < cs.length; i++) {
            out[i] = ((Number) cs[i].getAccessor().invoke(r)).doubleValue();
        }
        return out;
    }

    public static void main(String[] args) throws Exception {
        List<String> failures = new ArrayList<>();
        int values = 0;
        int errors = 0;
        int skipped = 0;
        for (String line : Files.readAllLines(Path.of(args[0]))) {
            String[] t = line.trim().split("\\s+");
            if (t.length < 5 || !(t[0].equals("V") || t[0].equals("E"))) {
                skipped++;
                continue;
            }
            boolean f32 = t[4].equals("f32");
            Class<?> type = f32 ? float.class : double.class;
            String mname = camel(t[2] + "_" + t[3]);
            Method m = null;
            for (Method c : Psychro.class.getMethods()) {
                if (c.getName().equals(mname) && c.getParameterCount() > 0 && c.getParameterTypes()[0] == type) {
                    m = c;
                }
                if (c.getName().equals(mname) && c.getParameterCount() == 0) {
                    m = c;
                }
            }
            if (m == null) {
                failures.add(t[1] + ": no method " + mname);
                continue;
            }
            int nin = m.getParameterCount();
            Object[] in = new Object[nin];
            for (int i = 0; i < nin; i++) {
                double v = num(t[5 + i]);
                in[i] = f32 ? (Object) (float) v : (Object) v;
            }
            try {
                Object r = m.invoke(null, in);
                if (t[0].equals("E")) {
                    failures.add(t[1] + ": expected an error, got a value");
                    continue;
                }
                double[] got = outputs(r);
                double tol = num(t[5 + nin]);
                int n = Integer.parseInt(t[6 + nin]);
                for (int j = 0; j < n; j++) {
                    int k = Integer.parseInt(t[7 + nin + 4 * j]);
                    double want = num(t[8 + nin + 4 * j]);
                    double a = num(t[9 + nin + 4 * j]);
                    double s = num(t[10 + nin + 4 * j]);
                    double den = a * Math.abs(want) + s;
                    if (f32) {
                        want = (float) want;
                        got[k] = (float) got[k];
                    }
                    double d = Math.abs(got[k] - want);
                    double e = den > 0 ? d / den : d;
                    if (!(e <= tol)) {
                        failures.add(t[1] + " " + mname + " output " + k + ": got " + got[k] + " want " + want);
                    }
                }
                values++;
            } catch (InvocationTargetException ex) {
                if (!(ex.getCause() instanceof PsychroException pe) || t[0].equals("V")) {
                    failures.add(t[1] + ": unexpected " + ex.getCause());
                    continue;
                }
                int code = Integer.parseInt(t[5 + nin]);
                ErrorKind want = ErrorKind.values()[(code & 0xff) - 1];
                int idx = code >= 256 ? code / 256 - 1 : -1;
                if (pe.kind() != want || pe.inputIndex() != idx) {
                    failures.add(t[1] + ": error " + pe.kind() + "/" + pe.inputIndex() + " want " + want + "/" + idx);
                }
                errors++;
            }
        }
        System.out.println("replay: " + values + " value rows, " + errors + " error rows, " + skipped + " other rows skipped");
        if (!failures.isEmpty() || values == 0) {
            failures.stream().limit(20).forEach(System.err::println);
            System.err.println("replay FAILED: " + failures.size());
            System.exit(1);
        }
    }
}
