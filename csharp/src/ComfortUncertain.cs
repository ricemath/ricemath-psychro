// Comfort indices and air processes for numbers with a standard deviation.
// Written by hand over capi/generated/ricemath_psychro_comfort_uncertain.h.
using System.Runtime.InteropServices;

namespace RiceMath.Psychro;

/// <summary>An output with its standard deviation and the note code of the library.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation, in the unit of the output.</param>
/// <param name="Note">The note code of the library.</param>
public readonly record struct MeasuredOut(double Value, double StdDev, int Note);

/// <summary>An output of the single precision form.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation, in the unit of the output.</param>
/// <param name="Note">The note code of the library.</param>
public readonly record struct MeasuredOutF32(float Value, float StdDev, int Note);

/// <summary>Result of MixStreamsU.</summary>
public readonly record struct MixResultU(MeasuredOut DryAirFlow, MeasuredOut TDryBulb, MeasuredOut HumRatio, MeasuredOut Enthalpy, MeasuredOut RelHum, bool Fog);

/// <summary>Result of CoilLoadsU.</summary>
public readonly record struct CoilLoadsU(MeasuredOut CondensateFlow, MeasuredOut Total, MeasuredOut Sensible, MeasuredOut Latent, MeasuredOut SensibleHeatRatio);

[StructLayout(LayoutKind.Sequential)] internal struct NativeIn { public double Value; public double StdDev; }
[StructLayout(LayoutKind.Sequential)] internal struct NativeIn32 { public float Value; public float StdDev; }
[StructLayout(LayoutKind.Sequential)] internal struct NativeOut { public double Value; public double StdDev; public int Note; }
[StructLayout(LayoutKind.Sequential)] internal struct NativeOut32 { public float Value; public float StdDev; public int Note; }
[StructLayout(LayoutKind.Sequential)] internal struct NativeMixResultU { public NativeOut DryAirFlow; public NativeOut TDryBulb; public NativeOut HumRatio; public NativeOut Enthalpy; public NativeOut RelHum; public int Fog; }
[StructLayout(LayoutKind.Sequential)] internal struct NativeCoilLoadsU { public NativeOut CondensateFlow; public NativeOut Total; public NativeOut Sensible; public NativeOut Latent; public NativeOut SensibleHeatRatio; }

internal static partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_psychro_heat_index_f_u")] internal static partial int HeatIndexFU(NativeIn tF, NativeIn relHum, double fitUncertainty, out NativeOut o);
    [LibraryImport(Library, EntryPoint = "rm_psychro_heat_index_f_u_f32")] internal static partial int HeatIndexFUF32(NativeIn32 tF, NativeIn32 relHum, double fitUncertainty, out NativeOut32 o);
    [LibraryImport(Library, EntryPoint = "rm_psychro_heat_index_c_u")] internal static partial int HeatIndexCU(NativeIn tC, NativeIn relHum, double fitUncertainty, out NativeOut o);
    [LibraryImport(Library, EntryPoint = "rm_psychro_heat_index_c_u_f32")] internal static partial int HeatIndexCUF32(NativeIn32 tC, NativeIn32 relHum, double fitUncertainty, out NativeOut32 o);
    [LibraryImport(Library, EntryPoint = "rm_psychro_wind_chill_f_u")] internal static partial int WindChillFU(NativeIn tF, NativeIn vMph, double fitUncertainty, out NativeOut o);
    [LibraryImport(Library, EntryPoint = "rm_psychro_wind_chill_f_u_f32")] internal static partial int WindChillFUF32(NativeIn32 tF, NativeIn32 vMph, double fitUncertainty, out NativeOut32 o);
    [LibraryImport(Library, EntryPoint = "rm_psychro_wind_chill_c_u")] internal static partial int WindChillCU(NativeIn tC, NativeIn vKmh, double fitUncertainty, out NativeOut o);
    [LibraryImport(Library, EntryPoint = "rm_psychro_wind_chill_c_u_f32")] internal static partial int WindChillCUF32(NativeIn32 tC, NativeIn32 vKmh, double fitUncertainty, out NativeOut32 o);
    [LibraryImport(Library, EntryPoint = "rm_psychro_humidex_u")] internal static partial int HumidexU(NativeIn tC, NativeIn dewPointC, double fitUncertainty, out NativeOut o);
    [LibraryImport(Library, EntryPoint = "rm_psychro_humidex_u_f32")] internal static partial int HumidexUF32(NativeIn32 tC, NativeIn32 dewPointC, double fitUncertainty, out NativeOut32 o);
    [LibraryImport(Library, EntryPoint = "rm_psychro_humidex_from_rh_u")] internal static partial int HumidexFromRhU(NativeIn tC, NativeIn relHum, double fitUncertainty, out NativeOut o);
    [LibraryImport(Library, EntryPoint = "rm_psychro_humidex_from_rh_u_f32")] internal static partial int HumidexFromRhUF32(NativeIn32 tC, NativeIn32 relHum, double fitUncertainty, out NativeOut32 o);
    [LibraryImport(Library, EntryPoint = "rm_psychro_mix_streams_si_u")] internal static partial int MixStreamsSiU(NativeIn m1, NativeIn t1, NativeIn w1, NativeIn m2, NativeIn t2, NativeIn w2, double pressure, out NativeMixResultU o);
    [LibraryImport(Library, EntryPoint = "rm_psychro_coil_loads_si_u")] internal static partial int CoilLoadsSiU(NativeIn m, NativeIn tIn, NativeIn wIn, NativeIn tOut, NativeIn wOut, NativeIn tCondensate, out NativeCoilLoadsU o);
}

public static partial class Psychro
{
    private static NativeIn In(Measured x) => new() { Value = x.Value, StdDev = x.StdDev };
    private static NativeIn32 In32(float v, float s) => new() { Value = v, StdDev = s };
    private static MeasuredOut Out(NativeOut o) => new(o.Value, o.StdDev, o.Note);

    /// <summary>heat_index_f with a standard deviation for each input. fitUncertainty is in the unit of the result.</summary>
    /// <exception cref="PsychroException">The C library rejects an input or a standard deviation.</exception>
    public static MeasuredOut HeatIndexFU(Measured tF, Measured relHum, double fitUncertainty = 0.0)
    {
        int code = Native.HeatIndexFU(In(tF), In(relHum), fitUncertainty, out var o);
        return code == 0 ? Out(o) : throw PsychroException.FromCode("heat_index_f_u", code, ["t_f", "rel_hum"]);
    }

    /// <summary>Single precision form of heat_index_f_u.</summary>
    /// <exception cref="PsychroException">The C library rejects an input or a standard deviation.</exception>
    public static MeasuredOutF32 HeatIndexFUF32((float Value, float StdDev) tF, (float Value, float StdDev) relHum, double fitUncertainty = 0.0)
    {
        int code = Native.HeatIndexFUF32(In32(tF.Value, tF.StdDev), In32(relHum.Value, relHum.StdDev), fitUncertainty, out var o);
        return code == 0 ? new(o.Value, o.StdDev, o.Note) : throw PsychroException.FromCode("heat_index_f_u_f32", code, ["t_f", "rel_hum"]);
    }

    /// <summary>heat_index_c with a standard deviation for each input. fitUncertainty is in the unit of the result.</summary>
    /// <exception cref="PsychroException">The C library rejects an input or a standard deviation.</exception>
    public static MeasuredOut HeatIndexCU(Measured tC, Measured relHum, double fitUncertainty = 0.0)
    {
        int code = Native.HeatIndexCU(In(tC), In(relHum), fitUncertainty, out var o);
        return code == 0 ? Out(o) : throw PsychroException.FromCode("heat_index_c_u", code, ["t_c", "rel_hum"]);
    }

    /// <summary>Single precision form of heat_index_c_u.</summary>
    /// <exception cref="PsychroException">The C library rejects an input or a standard deviation.</exception>
    public static MeasuredOutF32 HeatIndexCUF32((float Value, float StdDev) tC, (float Value, float StdDev) relHum, double fitUncertainty = 0.0)
    {
        int code = Native.HeatIndexCUF32(In32(tC.Value, tC.StdDev), In32(relHum.Value, relHum.StdDev), fitUncertainty, out var o);
        return code == 0 ? new(o.Value, o.StdDev, o.Note) : throw PsychroException.FromCode("heat_index_c_u_f32", code, ["t_c", "rel_hum"]);
    }

    /// <summary>wind_chill_f with a standard deviation for each input. fitUncertainty is in the unit of the result.</summary>
    /// <exception cref="PsychroException">The C library rejects an input or a standard deviation.</exception>
    public static MeasuredOut WindChillFU(Measured tF, Measured vMph, double fitUncertainty = 0.0)
    {
        int code = Native.WindChillFU(In(tF), In(vMph), fitUncertainty, out var o);
        return code == 0 ? Out(o) : throw PsychroException.FromCode("wind_chill_f_u", code, ["t_f", "v_mph"]);
    }

    /// <summary>Single precision form of wind_chill_f_u.</summary>
    /// <exception cref="PsychroException">The C library rejects an input or a standard deviation.</exception>
    public static MeasuredOutF32 WindChillFUF32((float Value, float StdDev) tF, (float Value, float StdDev) vMph, double fitUncertainty = 0.0)
    {
        int code = Native.WindChillFUF32(In32(tF.Value, tF.StdDev), In32(vMph.Value, vMph.StdDev), fitUncertainty, out var o);
        return code == 0 ? new(o.Value, o.StdDev, o.Note) : throw PsychroException.FromCode("wind_chill_f_u_f32", code, ["t_f", "v_mph"]);
    }

    /// <summary>wind_chill_c with a standard deviation for each input. fitUncertainty is in the unit of the result.</summary>
    /// <exception cref="PsychroException">The C library rejects an input or a standard deviation.</exception>
    public static MeasuredOut WindChillCU(Measured tC, Measured vKmh, double fitUncertainty = 0.0)
    {
        int code = Native.WindChillCU(In(tC), In(vKmh), fitUncertainty, out var o);
        return code == 0 ? Out(o) : throw PsychroException.FromCode("wind_chill_c_u", code, ["t_c", "v_kmh"]);
    }

    /// <summary>Single precision form of wind_chill_c_u.</summary>
    /// <exception cref="PsychroException">The C library rejects an input or a standard deviation.</exception>
    public static MeasuredOutF32 WindChillCUF32((float Value, float StdDev) tC, (float Value, float StdDev) vKmh, double fitUncertainty = 0.0)
    {
        int code = Native.WindChillCUF32(In32(tC.Value, tC.StdDev), In32(vKmh.Value, vKmh.StdDev), fitUncertainty, out var o);
        return code == 0 ? new(o.Value, o.StdDev, o.Note) : throw PsychroException.FromCode("wind_chill_c_u_f32", code, ["t_c", "v_kmh"]);
    }

    /// <summary>humidex with a standard deviation for each input. fitUncertainty is in the unit of the result.</summary>
    /// <exception cref="PsychroException">The C library rejects an input or a standard deviation.</exception>
    public static MeasuredOut HumidexU(Measured tC, Measured dewPointC, double fitUncertainty = 0.0)
    {
        int code = Native.HumidexU(In(tC), In(dewPointC), fitUncertainty, out var o);
        return code == 0 ? Out(o) : throw PsychroException.FromCode("humidex_u", code, ["t_c", "dew_point_c"]);
    }

    /// <summary>Single precision form of humidex_u.</summary>
    /// <exception cref="PsychroException">The C library rejects an input or a standard deviation.</exception>
    public static MeasuredOutF32 HumidexUF32((float Value, float StdDev) tC, (float Value, float StdDev) dewPointC, double fitUncertainty = 0.0)
    {
        int code = Native.HumidexUF32(In32(tC.Value, tC.StdDev), In32(dewPointC.Value, dewPointC.StdDev), fitUncertainty, out var o);
        return code == 0 ? new(o.Value, o.StdDev, o.Note) : throw PsychroException.FromCode("humidex_u_f32", code, ["t_c", "dew_point_c"]);
    }

    /// <summary>humidex_from_rh with a standard deviation for each input. fitUncertainty is in the unit of the result.</summary>
    /// <exception cref="PsychroException">The C library rejects an input or a standard deviation.</exception>
    public static MeasuredOut HumidexFromRhU(Measured tC, Measured relHum, double fitUncertainty = 0.0)
    {
        int code = Native.HumidexFromRhU(In(tC), In(relHum), fitUncertainty, out var o);
        return code == 0 ? Out(o) : throw PsychroException.FromCode("humidex_from_rh_u", code, ["t_c", "rel_hum"]);
    }

    /// <summary>Single precision form of humidex_from_rh_u.</summary>
    /// <exception cref="PsychroException">The C library rejects an input or a standard deviation.</exception>
    public static MeasuredOutF32 HumidexFromRhUF32((float Value, float StdDev) tC, (float Value, float StdDev) relHum, double fitUncertainty = 0.0)
    {
        int code = Native.HumidexFromRhUF32(In32(tC.Value, tC.StdDev), In32(relHum.Value, relHum.StdDev), fitUncertainty, out var o);
        return code == 0 ? new(o.Value, o.StdDev, o.Note) : throw PsychroException.FromCode("humidex_from_rh_u_f32", code, ["t_c", "rel_hum"]);
    }

    /// <summary>Mixes two streams (SI) with a standard deviation for each output.</summary>
    /// <exception cref="PsychroException">The C library rejects an input or a standard deviation.</exception>
    public static MixResultU MixStreamsU(Measured m1, Measured t1, Measured w1, Measured m2, Measured t2, Measured w2, double pressure)
    {
        int code = Native.MixStreamsSiU(In(m1), In(t1), In(w1), In(m2), In(t2), In(w2), pressure, out var o);
        return code == 0
            ? new MixResultU(Out(o.DryAirFlow), Out(o.TDryBulb), Out(o.HumRatio), Out(o.Enthalpy), Out(o.RelHum), o.Fog != 0)
            : throw PsychroException.FromCode("mix_streams_si_u", code, ["m1", "t1", "w1", "m2", "t2", "w2"]);
    }

    /// <summary>Loads of a cooling and dehumidifying coil (SI) with a standard deviation for each output.</summary>
    /// <exception cref="PsychroException">The C library rejects an input or a standard deviation.</exception>
    public static CoilLoadsU CoilLoadsU(Measured m, Measured tIn, Measured wIn, Measured tOut, Measured wOut, Measured tCondensate)
    {
        int code = Native.CoilLoadsSiU(In(m), In(tIn), In(wIn), In(tOut), In(wOut), In(tCondensate), out var o);
        return code == 0
            ? new CoilLoadsU(Out(o.CondensateFlow), Out(o.Total), Out(o.Sensible), Out(o.Latent), Out(o.SensibleHeatRatio))
            : throw PsychroException.FromCode("coil_loads_si_u", code, ["m", "t_in", "w_in", "t_out", "w_out", "t_condensate"]);
    }
}
