import com.ricemath.psychro.Comfort;
import com.ricemath.psychro.PsychroException;
import java.lang.reflect.Method;
import java.lang.reflect.RecordComponent;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Replays the comfort and air process reference rows, and checks the header coverage. */
public final class ComfortTest {
    private static final List<String> FAILURES = new ArrayList<>();
    private static final Map<String, List<String>> ARGS = new HashMap<>();

    private ComfortTest() {
    }

    private static String key(String s) {
        return s.replace("_", "").toLowerCase(java.util.Locale.ROOT);
    }

    private static Method find(String name, int count) {
        for (Method m : Comfort.class.getMethods()) {
            if (key(m.getName()).equals(key(name)) && m.getParameterCount() == count
                    && m.getParameterTypes()[0] == double.class) {
                return m;
            }
        }
        throw new IllegalStateException("no method " + name);
    }

    private static Map<String, String> flat(String line, String field) {
        Matcher m = Pattern.compile("\"" + field + "\": \\{([^{}]*)\\}").matcher(line);
        Map<String, String> out = new HashMap<>();
        if (m.find()) {
            for (String part : m.group(1).split(",")) {
                String[] kv = part.split(":", 2);
                out.put(key(kv[0].trim().replace("\"", "")), kv[1].trim());
            }
        }
        return out;
    }

    private static void close(String what, double got, double want) {
        if (Math.abs(got - want) > 1e-9 * Math.max(Math.max(Math.abs(got), Math.abs(want)), 1.0)) {
            FAILURES.add(what + ": got " + got + " want " + want);
        }
    }

    public static void main(String[] args) throws Exception {
        long start = System.nanoTime();
        Path root = Path.of(args.length > 0 ? args[0] : ".");
        String header = Files.readString(root.resolve("capi/generated/ricemath_psychro_comfort.h"));
        Matcher fm = Pattern.compile("int32_t rm_psychro_(\\w+)\\(").matcher(header);
        int names = 0;
        Matcher sig = Pattern.compile("int32_t rm_psychro_(\\w+)\\(([^)]*)\\)").matcher(header);
        while (sig.find()) {
            List<String> ps = new ArrayList<>();
            for (String p : sig.group(2).split(",")) {
                if (!p.contains("*")) {
                    String[] w = p.trim().split(" ");
                    ps.add(key(w[w.length - 1]));
                }
            }
            ARGS.put(key(sig.group(1)), ps);
        }
        while (fm.find()) {
            names++;
            String n = fm.group(1);
            boolean found = false;
            for (Method m : Comfort.class.getMethods()) {
                found |= key(m.getName()).equals(key(n));
            }
            if (!found) {
                FAILURES.add("coverage: no method for " + n);
            }
        }
        if (names < 40) {
            FAILURES.add("coverage: only " + names + " functions");
        }

        Map<String, Integer> seen = new HashMap<>();
        for (String line : Files.readAllLines(root.resolve("tests/fixtures/comfort/comfort.tsv"))) {
            String[] t = line.split("\t");
            if (line.startsWith("#") || t.length < 4 || !List.of("heat_index_f", "heat_index_c",
                    "wind_chill_f", "wind_chill_c", "humidex").contains(t[0])) {
                continue;
            }
            double want = Double.parseDouble(t[3]);
            double got = (double) find(t[0], 2).invoke(null, Double.parseDouble(t[1]), Double.parseDouble(t[2]));
            if (Math.abs(got - want) > 1e-9 * Math.max(Math.abs(want), 1e-3)) {
                FAILURES.add("comfort " + line + ": got " + got);
            }
            seen.merge(t[0], 1, Integer::sum);
        }
        if (seen.size() != 5 || seen.values().stream().anyMatch(c -> c < 200)) {
            FAILURES.add("comfort replay: too few rows " + seen);
        }

        int rows = 0;
        List<String> lines = Files.readAllLines(root.resolve("tests/fixtures/process/si_process.jsonl"));
        for (String line : lines.subList(1, lines.size())) {
            String function = Pattern.compile("\"function\": \"(\\w+)\"").matcher(line).results()
                    .findFirst().orElseThrow().group(1) + "_si";
            Map<String, String> in = flat(line, "inputs");
            Map<String, String> want = flat(line, "expected");
            Method m = find(function, in.size());
            List<Object> call = new ArrayList<>();
            for (String p : ARGS.get(key(function))) {
                call.add(Double.parseDouble(in.get(p)));
            }
            Object got = m.invoke(null, call.toArray());
            for (Map.Entry<String, String> e : want.entrySet()) {
                if (got instanceof Double d) {
                    close(function + " " + e.getKey(), d, Double.parseDouble(e.getValue()));
                    continue;
                }
                for (RecordComponent rc : got.getClass().getRecordComponents()) {
                    if (!key(rc.getName()).equals(e.getKey())) {
                        continue;
                    }
                    Object v = rc.getAccessor().invoke(got);
                    if (v instanceof Boolean b) {
                        if (b != Boolean.parseBoolean(e.getValue())) {
                            FAILURES.add(function + " " + e.getKey());
                        }
                    } else {
                        close(function + " " + e.getKey(), ((Number) v).doubleValue(),
                                Double.parseDouble(e.getValue()));
                    }
                }
            }
            rows++;
        }
        if (rows < 50) {
            FAILURES.add("process replay: too few rows " + rows);
        }

        try {
            Comfort.heatIndexF(Double.NaN, 0.5);
            FAILURES.add("NaN did not throw");
        } catch (PsychroException e) {
            // expected
        }
        if (Comfort.humidexBand(33.0) != 2) {
            FAILURES.add("humidex band of 33 is not 2");
        }
        if ((System.nanoTime() - start) / 1e9 > 60) {
            FAILURES.add("took over 1 minute");
        }
        FAILURES.forEach(f -> System.err.println("FAIL: " + f));
        System.out.println(FAILURES.isEmpty() ? "ComfortTest: ok" : "ComfortTest: " + FAILURES.size() + " failure(s)");
        System.exit(FAILURES.isEmpty() ? 0 : 1);
    }
}
