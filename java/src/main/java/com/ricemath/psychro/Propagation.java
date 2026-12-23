package com.ricemath.psychro;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.ConcurrentHashMap;

/** Memory and status conversion for the C propagation entry points. */
final class Propagation {
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static final System.Logger LOGGER = System.getLogger("com.ricemath.psychro");
    private static final String JUMP = "jump at a formula seam within 2 standard deviations";

    private Propagation() {
    }

    @SuppressWarnings("restricted")
    private static MethodHandle handle(String function) {
        var a = ValueLayout.ADDRESS;
        return Library.linker().downcallHandle(Library.find("rm_psychro_" + function + "_propagate"),
                FunctionDescriptor.of(ValueLayout.JAVA_INT, a, a, a, a, a, a, a));
    }

    static double[] values(Measured... inputs) {
        double[] result = new double[inputs.length];
        for (int i = 0; i < inputs.length; i++) {
            result[i] = inputs[i].value();
        }
        return result;
    }

    static double[] deviations(Measured... inputs) {
        double[] result = new double[inputs.length];
        for (int i = 0; i < inputs.length; i++) {
            result[i] = inputs[i].stdDev();
        }
        return result;
    }

    private static PsychroException bad(String function, ErrorKind kind, String input) {
        return new PsychroException(kind, function, -1, input);
    }

    static MeasuredResult[] call(String function, double[] value, double[] stdDev,
            double[][] correlation, String[] inputs, String[] outputs) {
        int n = inputs.length;
        int m = outputs.length;
        if (value == null || value.length != n) {
            throw bad(function, ErrorKind.INCONSISTENT_INPUTS, "value (expected " + n + " inputs)");
        }
        if (stdDev == null || stdDev.length != n) {
            throw bad(function, ErrorKind.BAD_STD_DEV, "std_dev (expected " + n + " inputs)");
        }
        if (correlation != null) {
            if (correlation.length != n) {
                throw bad(function, ErrorKind.BAD_CORRELATION, "correlation (expected " + n + " rows)");
            }
            for (double[] row : correlation) {
                if (row == null || row.length != n) {
                    throw bad(function, ErrorKind.BAD_CORRELATION, "correlation (expected " + n + " columns)");
                }
            }
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment v = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, value);
            MemorySegment s = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, stdDev);
            MemorySegment c = MemorySegment.NULL;
            if (correlation != null) {
                c = arena.allocate(ValueLayout.JAVA_DOUBLE, (long) n * n);
                for (int i = 0; i < n; i++) {
                    for (int j = 0; j < n; j++) {
                        c.setAtIndex(ValueLayout.JAVA_DOUBLE, i * n + j, correlation[i][j]);
                    }
                }
            }
            MemorySegment ov = arena.allocate(ValueLayout.JAVA_DOUBLE, m);
            MemorySegment os = arena.allocate(ValueLayout.JAVA_DOUBLE, m);
            MemorySegment note = arena.allocate(ValueLayout.JAVA_INT, m);
            MemorySegment grad = arena.allocate(ValueLayout.JAVA_DOUBLE, (long) m * n);
            int status = (int) HANDLES.computeIfAbsent(function, Propagation::handle)
                    .invokeExact(v, s, c, ov, os, note, grad);
            if (status != 0) {
                if ((status & 255) == 8) {
                    throw new PsychroException(ErrorKind.UNAVAILABLE,
                            function + ", output " + String.join(", ", outputs) + ": " + JUMP, -1, null);
                }
                throw PsychroException.of(function, status, inputs);
            }
            MeasuredResult[] result = new MeasuredResult[m];
            List<String> allWarnings = new ArrayList<>();
            for (int i = 0; i < m; i++) {
                int code = note.getAtIndex(ValueLayout.JAVA_INT, i);
                String warning = null;
                String reason = null;
                if ((code & 255) == 1) {
                    int index = (code >>> 8) - 1;
                    warning = "near_limit in " + function + ": "
                            + (index >= 0 && index < n ? "input " + inputs[index] : "formula seam")
                            + ", output " + outputs[i];
                    allWarnings.add(warning);
                } else if ((code & 255) == 2) {
                    reason = function + ", output " + outputs[i] + ": " + JUMP;
                }
                double[] g = new double[n];
                for (int j = 0; j < n; j++) {
                    g[j] = grad.getAtIndex(ValueLayout.JAVA_DOUBLE, i * n + j);
                }
                result[i] = new MeasuredResult(ov.getAtIndex(ValueLayout.JAVA_DOUBLE, i),
                        os.getAtIndex(ValueLayout.JAVA_DOUBLE, i), g,
                        warning == null ? List.of() : List.of(warning), reason);
            }
            if (!allWarnings.isEmpty()) {
                LOGGER.log(System.Logger.Level.WARNING, String.join("; ", allWarnings));
            }
            return result;
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException("native propagation call failed", t);
        }
    }
}
