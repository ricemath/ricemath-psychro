package com.ricemath.psychro;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.util.ArrayList;
import java.util.List;

/** Statistics calculated and merged in the C library. Use one object per thread, then merge. */
public final class BulkStatistics implements AutoCloseable {
    private static final ValueLayout.OfLong L = ValueLayout.JAVA_LONG;
    private static final ValueLayout.OfInt I = ValueLayout.JAVA_INT;
    private static final ValueLayout.OfDouble D = ValueLayout.JAVA_DOUBLE;
    private static final int SIZE = 432, SUMMARY_SIZE = 144;
    private final Arena arena = Arena.ofShared();
    private final MemorySegment raw;
    private final MemorySegment counts;
    private final MemorySegment groups;
    private final int nLimits, nBins, nGroups;

    /** A summary with absolute row numbers; NaN means no good result (or fewer than two for stdDev).
     * @param count good rows
     * @param failed failed rows
     * @param mean mean
     * @param stdDev sample standard deviation
     * @param min minimum
     * @param minRow row of minimum
     * @param max maximum
     * @param maxRow row of maximum
     */
    public record Summary(long count, long failed, double mean, double stdDev,
            double min, long minRow, double max, long maxRow) { }

    /** Named statistics fields.
     * @param summary whole-column summary
     * @param limits limits in input order
     * @param low histogram low edge
     * @param high histogram high edge
     * @param below counts below each limit
     * @param atOrAbove counts at or above each limit
     * @param counts histogram counts
     * @param histBelow below histogram low edge
     * @param histAbove at or above histogram high edge
     * @param groups summaries by group
     */
    public record Snapshot(Summary summary, double[] limits, double low, double high, long[] below, long[] atOrAbove, long[] counts,
            long histBelow, long histAbove, Summary[] groups) { }

    /** Make empty statistics with the selected options. Group IDs index the whole file.
     * @param summary request summary
     * @param limits up to eight limits
     * @param low histogram low edge
     * @param high histogram high edge
     * @param bins zero disables histogram, otherwise at most 256
     * @param groupIds whole-file group IDs, or null
     * @param groupCount number of groups, at most 64
     */
    public BulkStatistics(boolean summary, double[] limits, double low, double high, int bins,
            int[] groupIds, int groupCount) {
        if (ValueLayout.ADDRESS.byteSize() != 8) { arena.close(); throw new UnsupportedOperationException("64-bit process required"); }
        if (limits.length > 8 || bins < 0 || bins > 256 || groupCount < 0 || groupCount > 64) {
            arena.close(); throw new IllegalArgumentException("C statistics status 11: invalid capacity");
        }
        nLimits = limits.length; nBins = bins; nGroups = groupCount;
        raw = arena.allocate(SIZE, 8); counts = arena.allocate(256 * 8, 8);
        groups = arena.allocate(64 * SUMMARY_SIZE, 8);
        int code = invoke("rm_psychro_stats_init", FunctionDescriptor.of(I, ValueLayout.ADDRESS, L), raw, (long) SIZE);
        if (code != 0) { arena.close(); throw new IllegalStateException("C statistics status " + code); }
        raw.set(I, 8, (summary ? 1 : 0) | (nLimits > 0 ? 2 : 0) | (bins > 0 ? 4 : 0) | (groupIds != null ? 8 : 0));
        raw.set(I, 12, nLimits);
        for (int i = 0; i < nLimits; i++) { raw.set(D, 160 + i * 8, limits[i]); }
        raw.set(L, 352, bins); raw.set(D, 360, low); raw.set(D, 368, high);
        raw.set(ValueLayout.ADDRESS, 376, counts); raw.set(L, 400, nGroups);
        raw.set(ValueLayout.ADDRESS, 424, groups);
        for (int i = 0; i < nGroups; i++) { MemorySegment.copy(raw, 16, groups, i * SUMMARY_SIZE, SUMMARY_SIZE); }
        int[] ids = groupIds == null ? new int[0] : groupIds;
        MemorySegment idMemory = arena.allocate(Math.max(4, ids.length * 4L), 4);
        for (int i = 0; i < ids.length; i++) { idMemory.setAtIndex(I, i, ids[i]); }
        raw.set(ValueLayout.ADDRESS, 408, idMemory); raw.set(L, 416, ids.length);
    }

    private static int invoke(String name, FunctionDescriptor descriptor, Object... args) {
        MethodHandle handle = Psychro.handle(name, descriptor);
        try { return (int) handle.invokeWithArguments(args); }
        catch (RuntimeException | Error e) { throw e; }
        catch (Throwable e) { throw new IllegalStateException("native bulk call failed", e); }
    }
    private static Summary summary(MemorySegment s, long o) {
        return new Summary(s.get(L, o), s.get(L, o + 8), s.get(D, o + 16), s.get(D, o + 24),
                s.get(D, o + 32), s.get(L, o + 40), s.get(D, o + 48), s.get(L, o + 56));
    }
    /** Copy named fields of the current result.
     * @return statistics snapshot
     */
    public Snapshot result() {
        long[] below = new long[nLimits], above = new long[nLimits], bins = new long[nBins];
        for (int i = 0; i < nLimits; i++) { below[i] = raw.get(L, 224 + i * 8); above[i] = raw.get(L, 288 + i * 8); }
        for (int i = 0; i < nBins; i++) { bins[i] = counts.getAtIndex(L, i); }
        Summary[] gs = new Summary[nGroups];
        for (int i = 0; i < nGroups; i++) { gs[i] = summary(groups, i * SUMMARY_SIZE); }
        double[] limits = new double[nLimits];
        for (int i = 0; i < nLimits; i++) { limits[i] = raw.get(D, 160 + i * 8); }
        return new Snapshot(summary(raw, 16), limits, raw.get(D, 360), raw.get(D, 368), below, above, bins, raw.get(L, 384), raw.get(L, 392), gs);
    }
    /** Add another part with the same options; errors leave this result unchanged.
     * @param other another part
     * @return C status code
     */
    public int merge(BulkStatistics other) {
        return invoke("rm_psychro_stats_merge", FunctionDescriptor.of(I, ValueLayout.ADDRESS, ValueLayout.ADDRESS), raw, other.raw);
    }
    /** Bulk call result.
     * @param code C call status
     * @param values optional values
     * @param status per-row C status
     * @param stats supplied statistics
     */
    public record Result(int code, double[] values, int[] status, BulkStatistics stats) { }
    /** Calculate a column without statistics.
     * @param name one of the six bulk function names
     * @param unit si or ip
     * @param inputs input columns in C declaration order
     * @return named result
     */
    public static Result bulk(String name, String unit, double[][] inputs) {
        return bulkWithStatistics(name, unit, inputs, null, 0, true);
    }
    /** Calculate a column and update statistics. Calculations happen in C.
     * @param name one of the six bulk function names
     * @param unit si or ip
     * @param inputs input columns
     * @param stats statistics, or null
     * @param firstRow absolute first row
     * @param values store the result column
     * @return named result with the C status code
     */
    public static Result bulkWithStatistics(String name, String unit, double[][] inputs,
            BulkStatistics stats, long firstRow, boolean values) {
        List<String> names = List.of("moist_air_enthalpy", "t_dry_bulb_from_enthalpy_and_hum_ratio",
                "moist_air_volume", "moist_air_density", "dry_air_density", "hum_ratio_from_vap_pres");
        int k = names.indexOf(name), arity = k == 2 || k == 3 ? 3 : 2;
        if (k < 0 || !(unit.equals("si") || unit.equals("ip")) || inputs.length != arity) { return new Result(11, new double[0], new int[0], stats); }
        int n = inputs[0].length;
        for (double[] col : inputs) { if (col.length != n) { return new Result(11, new double[0], new int[0], stats); } }
        try (Arena call = Arena.ofConfined()) {
            List<ValueLayout> layouts = new ArrayList<>(); List<Object> args = new ArrayList<>();
            layouts.add(L); args.add((long) n);
            for (double[] col : inputs) {
                MemorySegment mem = call.allocate(Math.max(8, n * 8L), 8);
                for (int i = 0; i < n; i++) { mem.setAtIndex(D, i, col[i]); }
                layouts.add(ValueLayout.ADDRESS); args.add(mem);
            }
            MemorySegment out = values ? call.allocate(Math.max(8, n * 8L), 8) : MemorySegment.NULL;
            MemorySegment status = values ? call.allocate(Math.max(4, n * 4L), 4) : MemorySegment.NULL;
            layouts.add(ValueLayout.ADDRESS); args.add(out); layouts.add(ValueLayout.ADDRESS); args.add(status);
            layouts.add(L); args.add(firstRow); layouts.add(ValueLayout.ADDRESS); args.add(stats == null ? MemorySegment.NULL : stats.raw);
            int code = invoke("rm_psychro_" + name + "_" + unit + "_batch_stats",
                    FunctionDescriptor.of(I, layouts.toArray(ValueLayout[]::new)), args.toArray());
            double[] v = values ? new double[n] : new double[0]; int[] codes = values ? new int[n] : new int[0];
            if (values && code == 0) { for (int i = 0; i < n; i++) { v[i] = out.getAtIndex(D, i); codes[i] = status.getAtIndex(I, i); } }
            return new Result(code, v, codes, stats);
        }
    }
    /** Release native buffers. */
    @Override public void close() { arena.close(); }
}
