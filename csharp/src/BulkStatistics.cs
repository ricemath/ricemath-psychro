using System;
using System.Linq;
using System.Runtime.InteropServices;

namespace RiceMath.Psychro;

/// <summary>Statistics calculated and merged by the C library. Dispose after use. Use one object per thread.</summary>
public sealed class BulkStatistics : IDisposable
{
    // Layout of RmBatchStats on the supported 64-bit .NET platforms; init checks the size.
    private IntPtr memory;
    private const int Size = 432, SummarySize = 144, CountsOffset = Size, GroupsOffset = Size + 256 * 8;
    private readonly uint[] ids;
    private readonly int bins, groups, limits;
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate int InitCall(IntPtr stats, nuint size);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate int MergeCall(IntPtr dest, IntPtr source);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate int Batch2(nuint n, double[] a, double[] b, IntPtr output, IntPtr status, ulong first, IntPtr stats);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate int Batch3(nuint n, double[] a, double[] b, double[] c, IntPtr output, IntPtr status, ulong first, IntPtr stats);
    private static readonly IntPtr Library = Native.Resolve(Native.Library, typeof(Native).Assembly, null);
    private static T Function<T>(string name) where T : Delegate => Marshal.GetDelegateForFunctionPointer<T>(NativeLibrary.GetExport(Library, name));

    /// <summary>Summary fields; NaN means no good result (or fewer than two for StdDev).</summary>
    public readonly record struct SummaryResult(ulong Count, ulong Failed, double Mean, double StdDev, double Min, ulong MinRow, double Max, ulong MaxRow);
    /// <summary>The whole-column summary.</summary>
    public SummaryResult Summary => ReadSummary(16);
    /// <summary>The limits in input order.</summary>
    public double[] Limits => Enumerable.Range(0, limits).Select(i => ReadDouble(160 + i * 8)).ToArray();
    /// <summary>Histogram low edge.</summary>
    public double Low => ReadDouble(360);
    /// <summary>Histogram high edge.</summary>
    public double High => ReadDouble(368);
    /// <summary>Good results below each limit.</summary>
    public ulong[] Below => Enumerable.Range(0, limits).Select(i => ReadCount(224 + i * 8)).ToArray();
    /// <summary>Good results at or above each limit.</summary>
    public ulong[] AtOrAbove => Enumerable.Range(0, limits).Select(i => ReadCount(288 + i * 8)).ToArray();
    /// <summary>Histogram bin counts.</summary>
    public ulong[] Counts => Enumerable.Range(0, bins).Select(i => ReadCount(CountsOffset + i * 8)).ToArray();
    /// <summary>Good results below the histogram.</summary>
    public ulong HistBelow => ReadCount(384);
    /// <summary>Good results at or above the histogram high edge.</summary>
    public ulong HistAbove => ReadCount(392);
    /// <summary>Summary of each group.</summary>
    public SummaryResult[] Groups => Enumerable.Range(0, groups).Select(i => ReadSummary(GroupsOffset + i * SummarySize)).ToArray();
    private ulong ReadCount(int offset) { Check(); return unchecked((ulong)Marshal.ReadInt64(memory, offset)); }
    private double ReadDouble(int offset) => BitConverter.Int64BitsToDouble(unchecked((long)ReadCount(offset)));
    private SummaryResult ReadSummary(int o) => new(ReadCount(o), ReadCount(o + 8), ReadDouble(o + 16), ReadDouble(o + 24), ReadDouble(o + 32), ReadCount(o + 40), ReadDouble(o + 48), ReadCount(o + 56));
    private void Check() => ObjectDisposedException.ThrowIf(memory == IntPtr.Zero, this);
    private void Number(int o, double v) => Marshal.WriteInt64(memory, o, BitConverter.DoubleToInt64Bits(v));

    /// <summary>Make empty statistics. Limits: at most 8; bins: 0 to 256; groups: at most 64. Group IDs index the whole file.</summary>
    public BulkStatistics(bool summary = false, double[]? limits = null, double low = 0, double high = 0, int bins = 0, uint[]? groupIds = null, int groupCount = 0)
    {
        if (IntPtr.Size != 8) { throw new PlatformNotSupportedException("Bulk statistics require a 64-bit process."); }
        this.limits = limits?.Length ?? 0;
        if (this.limits > 8 || bins < 0 || bins > 256 || groupCount < 0 || groupCount > 64) { throw new ArgumentException("C statistics status 11: invalid capacity"); }
        this.bins = bins; groups = groupCount; ids = groupIds is null ? [] : (uint[])groupIds.Clone();
        memory = Marshal.AllocHGlobal(GroupsOffset + 64 * SummarySize + ids.Length * 4 + 4);
        int code = Function<InitCall>("rm_psychro_stats_init")(memory, Size);
        if (code != 0) { Dispose(); throw new InvalidOperationException($"C statistics status {code}"); }
        Marshal.WriteInt32(memory, 8, (summary ? 1 : 0) | (this.limits > 0 ? 2 : 0) | (bins > 0 ? 4 : 0) | (groupIds is not null ? 8 : 0));
        Marshal.WriteInt32(memory, 12, this.limits);
        for (int i = 0; i < this.limits; i++) { Number(160 + i * 8, limits![i]); }
        Marshal.WriteInt64(memory, 352, bins); Number(360, low); Number(368, high);
        Marshal.WriteIntPtr(memory, 376, memory + CountsOffset);
        for (int i = 0; i < 256; i++) { Marshal.WriteInt64(memory, CountsOffset + i * 8, 0); }
        Marshal.WriteInt64(memory, 400, groups); Marshal.WriteInt64(memory, 416, ids.Length);
        Marshal.WriteIntPtr(memory, 424, memory + GroupsOffset);
        byte[] blank = new byte[SummarySize]; Marshal.Copy(memory + 16, blank, 0, blank.Length);
        for (int i = 0; i < groups; i++) { Marshal.Copy(blank, 0, memory + GroupsOffset + i * SummarySize, blank.Length); }
        IntPtr idMemory = memory + GroupsOffset + 64 * SummarySize;
        for (int i = 0; i < ids.Length; i++) { Marshal.WriteInt32(idMemory, i * 4, unchecked((int)ids[i])); }
        Marshal.WriteIntPtr(memory, 408, idMemory);
    }

    /// <summary>Add another part with the same options; return the C status code. An error leaves this object unchanged.</summary>
    public int Merge(BulkStatistics other) { Check(); other.Check(); if (ReferenceEquals(this, other)) { return 11; } return Function<MergeCall>("rm_psychro_stats_merge")(memory, other.memory); }

    /// <summary>Call result: C call code, optional column, row status codes, and the supplied statistics.</summary>
    public readonly record struct Result(int Code, double[] Values, int[] Status, BulkStatistics? Stats);

    /// <summary>Calculate one of the six bulk functions, in si or ip units. Optional stats accumulate across chunks.</summary>
    public static Result Bulk(string name, string unit, double[][] inputs, BulkStatistics? stats = null, ulong firstRow = 0, bool values = true)
    {
        string[] names = ["moist_air_enthalpy", "t_dry_bulb_from_enthalpy_and_hum_ratio", "moist_air_volume", "moist_air_density", "dry_air_density", "hum_ratio_from_vap_pres"];
        int k = Array.IndexOf(names, name), arity = k == 2 || k == 3 ? 3 : 2;
        if (k < 0 || (unit != "si" && unit != "ip") || inputs.Length != arity || inputs.Any(x => x.Length != inputs[0].Length)) { return new(11, [], [], stats); }
        stats?.Check(); int n = inputs[0].Length;
        IntPtr output = values ? Marshal.AllocHGlobal(Math.Max(1, n) * 8) : IntPtr.Zero;
        IntPtr status = values ? Marshal.AllocHGlobal(Math.Max(1, n) * 4) : IntPtr.Zero;
        try
        {
            string symbol = $"rm_psychro_{name}_{unit}_batch_stats";
            int code = arity == 2 ? Function<Batch2>(symbol)((nuint)n, inputs[0], inputs[1], output, status, firstRow, stats?.memory ?? IntPtr.Zero)
                : Function<Batch3>(symbol)((nuint)n, inputs[0], inputs[1], inputs[2], output, status, firstRow, stats?.memory ?? IntPtr.Zero);
            double[] result = values ? new double[n] : []; int[] codes = values ? new int[n] : [];
            if (values && code == 0) { Marshal.Copy(output, result, 0, n); Marshal.Copy(status, codes, 0, n); }
            return new(code, result, codes, stats);
        }
        finally { Marshal.FreeHGlobal(output); Marshal.FreeHGlobal(status); }
    }

    /// <summary>Release the C statistics buffers.</summary>
    public void Dispose() { if (memory != IntPtr.Zero) { Marshal.FreeHGlobal(memory); memory = IntPtr.Zero; } }
}
