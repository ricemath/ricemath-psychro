import com.ricemath.psychro.ErrorKind;
import com.ricemath.psychro.Psychro;
import com.ricemath.psychro.PsychroException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Set;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Coverage of the header, error, thread and README checks.
 * Usage: BehaviourTest header.h README.md
 */
public final class BehaviourTest {
    private static final Set<String> EXCEPTIONS = Set.of("rm_psychro_error_kind", "rm_psychro_error_kind_name");

    private BehaviourTest() {
    }

    static void check(boolean ok, String what) {
        if (!ok) {
            System.err.println("FAILED: " + what);
            System.exit(1);
        }
    }

    static void coverage(String header, String readme) throws Exception {
        Matcher m = Pattern.compile("(?m)^(?:int32_t|const char \\*)\\s*(rm_psychro_\\w+)\\(").matcher(header);
        int n = 0;
        while (m.find()) {
            String c = m.group(1);
            n++;
            if (c.contains("_batch") || c.startsWith("rm_psychro_stats_")) {
                // The batch form and its statistics structure are for Rust, the C library and Python only; Java has no wrapper.
                continue;
            }
            if (EXCEPTIONS.contains(c)) {
                check(readme.contains(c), "README names the reason for " + c);
                continue;
            }
            String j = ReplayTest.camel(c.substring("rm_psychro_".length()));
            if (j.endsWith("F32")) {
                j = j.substring(0, j.length() - 3);
            }
            boolean found = false;
            for (Method me : Psychro.class.getMethods()) {
                found |= me.getName().equals(j);
            }
            check(found, c + " has a Java method or an exception entry");
            check(readme.contains("`" + j + "`"), "README describes " + j);
        }
        check(n > 80, "the header has functions");
        System.out.println("coverage: " + n + " functions");
    }

    static void errors() {
        PsychroException e = null;
        try {
            Psychro.humRatioFromRelHumSi(20.0, 2.0, 101325.0);
        } catch (PsychroException x) {
            e = x;
        }
        check(e != null, "rel_hum 2 is rejected");
        check(e.kind() == ErrorKind.OUT_OF_RANGE, "kind out_of_range");
        check(e.inputIndex() == 1 && "rel_hum".equals(e.inputName()), "the bad input is rel_hum");
        check(e.function().equals("hum_ratio_from_rel_hum_si"), "the function name");
        try {
            Psychro.satVapPresSi(Double.NaN);
            check(false, "NaN is rejected");
        } catch (PsychroException x) {
            check(x.kind() == ErrorKind.NON_FINITE, "kind non_finite");
        }
        System.out.println("errors: ok");
    }

    static void threads() throws Exception {
        double want = Psychro.satVapPresSi(25.0);
        float want32 = Psychro.satVapPresSi(25.0f);
        AtomicInteger bad = new AtomicInteger();
        List<Thread> ts = new ArrayList<>();
        for (int i = 0; i < 4; i++) {
            Thread t = new Thread(() -> {
                for (int k = 0; k < 2000; k++) {
                    if (Psychro.satVapPresSi(25.0) != want || Psychro.satVapPresSi(25.0f) != want32) {
                        bad.incrementAndGet();
                    }
                }
            });
            ts.add(t);
            t.start();
        }
        for (Thread t : ts) {
            t.join();
        }
        check(bad.get() == 0, "4 threads agree");
        System.out.println("threads: ok");
    }

    static void example(String readme) {
        double k = Psychro.tKelvinFromTCelsiusSi(25.0);
        check(readme.contains("Psychro.tKelvinFromTCelsiusSi(25.0)"), "README has the example code");
        check(readme.contains(String.format("%.2f K", k).replace(',', '.')), "README has the example output");
        check(readme.contains("out_of_range in hum_ratio_from_rel_hum_si: input rel_hum (number 1)"), "README has the error output");
        System.out.println("readme example: ok");
    }

    public static void main(String[] args) throws Exception {
        String readme = Files.readString(Path.of(args[1]));
        coverage(Files.readString(Path.of(args[0])), readme);
        errors();
        threads();
        example(readme);
    }
}
