// Written by hand over capi/generated/ricemath_psychro_comfort_uncertain.h.
package com.ricemath.psychro;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.StructLayout;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;

/** Comfort indices and air processes for numbers with a standard deviation, called through the C library. */
public final class ComfortUncertain {
    private static final ValueLayout.OfDouble D = ValueLayout.JAVA_DOUBLE;
    private static final ValueLayout.OfFloat F = ValueLayout.JAVA_FLOAT;
    private static final ValueLayout.OfInt I = ValueLayout.JAVA_INT;
    private static final ValueLayout A = ValueLayout.ADDRESS;
    private static final StructLayout IN = MemoryLayout.structLayout(D, D);
    private static final StructLayout IN32 = MemoryLayout.structLayout(F, F);
    private static final long OUT = 24;
    private static final long OUT32 = 12;

    private ComfortUncertain() {
    }

    /**
     * An output with its standard deviation.
     *
     * @param value nominal value
     * @param stdDev standard deviation, in the unit of the output
     * @param note note code of the library
     */
    public record Out(double value, double stdDev, int note) {
    }

    /**
     * Result of {@link #mixStreamsU}.
     *
     * @param dryAirFlow dry air flow
     * @param tDryBulb dry-bulb temperature
     * @param humRatio humidity ratio
     * @param enthalpy enthalpy
     * @param relHum relative humidity
     * @param fog true when the mixture is in the fog region
     */
    public record MixResultU(Out dryAirFlow, Out tDryBulb, Out humRatio, Out enthalpy, Out relHum, boolean fog) {
    }

    /**
     * Result of {@link #coilLoadsU}.
     *
     * @param condensateFlow condensate flow
     * @param total total load
     * @param sensible sensible load
     * @param latent latent load
     * @param sensibleHeatRatio sensible heat ratio
     */
    public record CoilLoadsU(Out condensateFlow, Out total, Out sensible, Out latent, Out sensibleHeatRatio) {
    }

    @SuppressWarnings("restricted")
    private static MethodHandle handle(String symbol, FunctionDescriptor fd) {
        return Library.linker().downcallHandle(Library.find(symbol), fd);
    }

    private static RuntimeException fail(Throwable t) {
        if (t instanceof RuntimeException r) {
            return r;
        }
        if (t instanceof Error e) {
            throw e;
        }
        return new IllegalStateException("native call failed", t);
    }

    private static Out out(MemorySegment s, long at) {
        return new Out(s.get(D, at), s.get(D, at + 8), s.get(I, at + 16));
    }

    private static MemorySegment in(Arena arena, Measured m) {
        MemorySegment s = arena.allocate(IN);
        s.set(D, 0, m.value());
        s.set(D, 8, m.stdDev());
        return s;
    }

    private static MemorySegment in32(Arena arena, float v, float sd) {
        MemorySegment s = arena.allocate(IN32);
        s.set(F, 0, v);
        s.set(F, 4, sd);
        return s;
    }

    private static final MethodHandle H_HEAT_INDEX_F = handle("rm_psychro_heat_index_f_u",
            FunctionDescriptor.of(I, IN, IN, D, A));

    /**
     * heat_index_f with a standard deviation for each input.
     *
     * @param tF input t_f
     * @param relHum input rel_hum
     * @param fitUncertainty fit uncertainty, in the unit of the result
     * @return the value, the standard deviation and the note
     * @throws PsychroException when the C library rejects an input or a standard deviation
     */
    public static Out heatIndexFU(Measured tF, Measured relHum, double fitUncertainty) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment o = arena.allocate(OUT);
            int code = (int) H_HEAT_INDEX_F.invokeExact(in(arena, tF), in(arena, relHum), fitUncertainty, o);
            if (code != 0) {
                throw PsychroException.of("heat_index_f_u", code, new String[] {"t_f", "rel_hum"});
            }
            return out(o, 0);
        } catch (Throwable ex) {
            throw fail(ex);
        }
    }

    private static final MethodHandle H_HEAT_INDEX_F_F32 = handle("rm_psychro_heat_index_f_u_f32",
            FunctionDescriptor.of(I, IN32, IN32, D, A));

    /**
     * Single precision form of heat_index_f_u; the result has float precision.
     *
     * @param tF input t_f, value and standard deviation
     * @param relHum input rel_hum, value and standard deviation
     * @param fitUncertainty fit uncertainty, in the unit of the result
     * @return the value, the standard deviation and the note
     * @throws PsychroException when the C library rejects an input or a standard deviation
     */
    public static Out heatIndexFUF32(float[] tF, float[] relHum, double fitUncertainty) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment o = arena.allocate(OUT32);
            int code = (int) H_HEAT_INDEX_F_F32.invokeExact(in32(arena, tF[0], tF[1]), in32(arena, relHum[0], relHum[1]), fitUncertainty, o);
            if (code != 0) {
                throw PsychroException.of("heat_index_f_u_f32", code, new String[] {"t_f", "rel_hum"});
            }
            return new Out(o.get(F, 0), o.get(F, 4), o.get(I, 8));
        } catch (Throwable ex) {
            throw fail(ex);
        }
    }

    private static final MethodHandle H_HEAT_INDEX_C = handle("rm_psychro_heat_index_c_u",
            FunctionDescriptor.of(I, IN, IN, D, A));

    /**
     * heat_index_c with a standard deviation for each input.
     *
     * @param tC input t_c
     * @param relHum input rel_hum
     * @param fitUncertainty fit uncertainty, in the unit of the result
     * @return the value, the standard deviation and the note
     * @throws PsychroException when the C library rejects an input or a standard deviation
     */
    public static Out heatIndexCU(Measured tC, Measured relHum, double fitUncertainty) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment o = arena.allocate(OUT);
            int code = (int) H_HEAT_INDEX_C.invokeExact(in(arena, tC), in(arena, relHum), fitUncertainty, o);
            if (code != 0) {
                throw PsychroException.of("heat_index_c_u", code, new String[] {"t_c", "rel_hum"});
            }
            return out(o, 0);
        } catch (Throwable ex) {
            throw fail(ex);
        }
    }

    private static final MethodHandle H_HEAT_INDEX_C_F32 = handle("rm_psychro_heat_index_c_u_f32",
            FunctionDescriptor.of(I, IN32, IN32, D, A));

    /**
     * Single precision form of heat_index_c_u; the result has float precision.
     *
     * @param tC input t_c, value and standard deviation
     * @param relHum input rel_hum, value and standard deviation
     * @param fitUncertainty fit uncertainty, in the unit of the result
     * @return the value, the standard deviation and the note
     * @throws PsychroException when the C library rejects an input or a standard deviation
     */
    public static Out heatIndexCUF32(float[] tC, float[] relHum, double fitUncertainty) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment o = arena.allocate(OUT32);
            int code = (int) H_HEAT_INDEX_C_F32.invokeExact(in32(arena, tC[0], tC[1]), in32(arena, relHum[0], relHum[1]), fitUncertainty, o);
            if (code != 0) {
                throw PsychroException.of("heat_index_c_u_f32", code, new String[] {"t_c", "rel_hum"});
            }
            return new Out(o.get(F, 0), o.get(F, 4), o.get(I, 8));
        } catch (Throwable ex) {
            throw fail(ex);
        }
    }

    private static final MethodHandle H_WIND_CHILL_F = handle("rm_psychro_wind_chill_f_u",
            FunctionDescriptor.of(I, IN, IN, D, A));

    /**
     * wind_chill_f with a standard deviation for each input.
     *
     * @param tF input t_f
     * @param vMph input v_mph
     * @param fitUncertainty fit uncertainty, in the unit of the result
     * @return the value, the standard deviation and the note
     * @throws PsychroException when the C library rejects an input or a standard deviation
     */
    public static Out windChillFU(Measured tF, Measured vMph, double fitUncertainty) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment o = arena.allocate(OUT);
            int code = (int) H_WIND_CHILL_F.invokeExact(in(arena, tF), in(arena, vMph), fitUncertainty, o);
            if (code != 0) {
                throw PsychroException.of("wind_chill_f_u", code, new String[] {"t_f", "v_mph"});
            }
            return out(o, 0);
        } catch (Throwable ex) {
            throw fail(ex);
        }
    }

    private static final MethodHandle H_WIND_CHILL_F_F32 = handle("rm_psychro_wind_chill_f_u_f32",
            FunctionDescriptor.of(I, IN32, IN32, D, A));

    /**
     * Single precision form of wind_chill_f_u; the result has float precision.
     *
     * @param tF input t_f, value and standard deviation
     * @param vMph input v_mph, value and standard deviation
     * @param fitUncertainty fit uncertainty, in the unit of the result
     * @return the value, the standard deviation and the note
     * @throws PsychroException when the C library rejects an input or a standard deviation
     */
    public static Out windChillFUF32(float[] tF, float[] vMph, double fitUncertainty) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment o = arena.allocate(OUT32);
            int code = (int) H_WIND_CHILL_F_F32.invokeExact(in32(arena, tF[0], tF[1]), in32(arena, vMph[0], vMph[1]), fitUncertainty, o);
            if (code != 0) {
                throw PsychroException.of("wind_chill_f_u_f32", code, new String[] {"t_f", "v_mph"});
            }
            return new Out(o.get(F, 0), o.get(F, 4), o.get(I, 8));
        } catch (Throwable ex) {
            throw fail(ex);
        }
    }

    private static final MethodHandle H_WIND_CHILL_C = handle("rm_psychro_wind_chill_c_u",
            FunctionDescriptor.of(I, IN, IN, D, A));

    /**
     * wind_chill_c with a standard deviation for each input.
     *
     * @param tC input t_c
     * @param vKmh input v_kmh
     * @param fitUncertainty fit uncertainty, in the unit of the result
     * @return the value, the standard deviation and the note
     * @throws PsychroException when the C library rejects an input or a standard deviation
     */
    public static Out windChillCU(Measured tC, Measured vKmh, double fitUncertainty) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment o = arena.allocate(OUT);
            int code = (int) H_WIND_CHILL_C.invokeExact(in(arena, tC), in(arena, vKmh), fitUncertainty, o);
            if (code != 0) {
                throw PsychroException.of("wind_chill_c_u", code, new String[] {"t_c", "v_kmh"});
            }
            return out(o, 0);
        } catch (Throwable ex) {
            throw fail(ex);
        }
    }

    private static final MethodHandle H_WIND_CHILL_C_F32 = handle("rm_psychro_wind_chill_c_u_f32",
            FunctionDescriptor.of(I, IN32, IN32, D, A));

    /**
     * Single precision form of wind_chill_c_u; the result has float precision.
     *
     * @param tC input t_c, value and standard deviation
     * @param vKmh input v_kmh, value and standard deviation
     * @param fitUncertainty fit uncertainty, in the unit of the result
     * @return the value, the standard deviation and the note
     * @throws PsychroException when the C library rejects an input or a standard deviation
     */
    public static Out windChillCUF32(float[] tC, float[] vKmh, double fitUncertainty) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment o = arena.allocate(OUT32);
            int code = (int) H_WIND_CHILL_C_F32.invokeExact(in32(arena, tC[0], tC[1]), in32(arena, vKmh[0], vKmh[1]), fitUncertainty, o);
            if (code != 0) {
                throw PsychroException.of("wind_chill_c_u_f32", code, new String[] {"t_c", "v_kmh"});
            }
            return new Out(o.get(F, 0), o.get(F, 4), o.get(I, 8));
        } catch (Throwable ex) {
            throw fail(ex);
        }
    }

    private static final MethodHandle H_HUMIDEX = handle("rm_psychro_humidex_u",
            FunctionDescriptor.of(I, IN, IN, D, A));

    /**
     * humidex with a standard deviation for each input.
     *
     * @param tC input t_c
     * @param dewPointC input dew_point_c
     * @param fitUncertainty fit uncertainty, in the unit of the result
     * @return the value, the standard deviation and the note
     * @throws PsychroException when the C library rejects an input or a standard deviation
     */
    public static Out humidexU(Measured tC, Measured dewPointC, double fitUncertainty) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment o = arena.allocate(OUT);
            int code = (int) H_HUMIDEX.invokeExact(in(arena, tC), in(arena, dewPointC), fitUncertainty, o);
            if (code != 0) {
                throw PsychroException.of("humidex_u", code, new String[] {"t_c", "dew_point_c"});
            }
            return out(o, 0);
        } catch (Throwable ex) {
            throw fail(ex);
        }
    }

    private static final MethodHandle H_HUMIDEX_F32 = handle("rm_psychro_humidex_u_f32",
            FunctionDescriptor.of(I, IN32, IN32, D, A));

    /**
     * Single precision form of humidex_u; the result has float precision.
     *
     * @param tC input t_c, value and standard deviation
     * @param dewPointC input dew_point_c, value and standard deviation
     * @param fitUncertainty fit uncertainty, in the unit of the result
     * @return the value, the standard deviation and the note
     * @throws PsychroException when the C library rejects an input or a standard deviation
     */
    public static Out humidexUF32(float[] tC, float[] dewPointC, double fitUncertainty) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment o = arena.allocate(OUT32);
            int code = (int) H_HUMIDEX_F32.invokeExact(in32(arena, tC[0], tC[1]), in32(arena, dewPointC[0], dewPointC[1]), fitUncertainty, o);
            if (code != 0) {
                throw PsychroException.of("humidex_u_f32", code, new String[] {"t_c", "dew_point_c"});
            }
            return new Out(o.get(F, 0), o.get(F, 4), o.get(I, 8));
        } catch (Throwable ex) {
            throw fail(ex);
        }
    }

    private static final MethodHandle H_HUMIDEX_FROM_RH = handle("rm_psychro_humidex_from_rh_u",
            FunctionDescriptor.of(I, IN, IN, D, A));

    /**
     * humidex_from_rh with a standard deviation for each input.
     *
     * @param tC input t_c
     * @param relHum input rel_hum
     * @param fitUncertainty fit uncertainty, in the unit of the result
     * @return the value, the standard deviation and the note
     * @throws PsychroException when the C library rejects an input or a standard deviation
     */
    public static Out humidexFromRhU(Measured tC, Measured relHum, double fitUncertainty) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment o = arena.allocate(OUT);
            int code = (int) H_HUMIDEX_FROM_RH.invokeExact(in(arena, tC), in(arena, relHum), fitUncertainty, o);
            if (code != 0) {
                throw PsychroException.of("humidex_from_rh_u", code, new String[] {"t_c", "rel_hum"});
            }
            return out(o, 0);
        } catch (Throwable ex) {
            throw fail(ex);
        }
    }

    private static final MethodHandle H_HUMIDEX_FROM_RH_F32 = handle("rm_psychro_humidex_from_rh_u_f32",
            FunctionDescriptor.of(I, IN32, IN32, D, A));

    /**
     * Single precision form of humidex_from_rh_u; the result has float precision.
     *
     * @param tC input t_c, value and standard deviation
     * @param relHum input rel_hum, value and standard deviation
     * @param fitUncertainty fit uncertainty, in the unit of the result
     * @return the value, the standard deviation and the note
     * @throws PsychroException when the C library rejects an input or a standard deviation
     */
    public static Out humidexFromRhUF32(float[] tC, float[] relHum, double fitUncertainty) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment o = arena.allocate(OUT32);
            int code = (int) H_HUMIDEX_FROM_RH_F32.invokeExact(in32(arena, tC[0], tC[1]), in32(arena, relHum[0], relHum[1]), fitUncertainty, o);
            if (code != 0) {
                throw PsychroException.of("humidex_from_rh_u_f32", code, new String[] {"t_c", "rel_hum"});
            }
            return new Out(o.get(F, 0), o.get(F, 4), o.get(I, 8));
        } catch (Throwable ex) {
            throw fail(ex);
        }
    }

    private static final MethodHandle H_MIX = handle("rm_psychro_mix_streams_si_u",
            FunctionDescriptor.of(I, IN, IN, IN, IN, IN, IN, D, A));

    /**
     * Mixes two streams (SI) with a standard deviation for each output.
     *
     * @param m1 mass flow of stream 1
     * @param t1 temperature of stream 1
     * @param w1 humidity ratio of stream 1
     * @param m2 mass flow of stream 2
     * @param t2 temperature of stream 2
     * @param w2 humidity ratio of stream 2
     * @param pressure pressure in Pa
     * @return the mixed state
     * @throws PsychroException when the C library rejects an input or a standard deviation
     */
    public static MixResultU mixStreamsU(Measured m1, Measured t1, Measured w1, Measured m2, Measured t2, Measured w2,
            double pressure) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment o = arena.allocate(OUT * 5 + 8);
            int code = (int) H_MIX.invokeExact(in(arena, m1), in(arena, t1), in(arena, w1), in(arena, m2),
                    in(arena, t2), in(arena, w2), pressure, o);
            if (code != 0) {
                throw PsychroException.of("mix_streams_si_u", code,
                        new String[] {"m1", "t1", "w1", "m2", "t2", "w2"});
            }
            return new MixResultU(out(o, 0), out(o, OUT), out(o, 2 * OUT), out(o, 3 * OUT), out(o, 4 * OUT),
                    o.get(I, 5 * OUT) != 0);
        } catch (Throwable ex) {
            throw fail(ex);
        }
    }

    private static final MethodHandle H_COIL = handle("rm_psychro_coil_loads_si_u",
            FunctionDescriptor.of(I, IN, IN, IN, IN, IN, IN, A));

    /**
     * Loads of a cooling and dehumidifying coil (SI) with a standard deviation for each output.
     *
     * @param m dry air mass flow
     * @param tIn inlet temperature
     * @param wIn inlet humidity ratio
     * @param tOut outlet temperature
     * @param wOut outlet humidity ratio
     * @param tCondensate condensate temperature
     * @return the loads
     * @throws PsychroException when the C library rejects an input or a standard deviation
     */
    public static CoilLoadsU coilLoadsU(Measured m, Measured tIn, Measured wIn, Measured tOut, Measured wOut,
            Measured tCondensate) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment o = arena.allocate(OUT * 5);
            int code = (int) H_COIL.invokeExact(in(arena, m), in(arena, tIn), in(arena, wIn), in(arena, tOut),
                    in(arena, wOut), in(arena, tCondensate), o);
            if (code != 0) {
                throw PsychroException.of("coil_loads_si_u", code,
                        new String[] {"m", "t_in", "w_in", "t_out", "w_out", "t_condensate"});
            }
            return new CoilLoadsU(out(o, 0), out(o, OUT), out(o, 2 * OUT), out(o, 3 * OUT), out(o, 4 * OUT));
        } catch (Throwable ex) {
            throw fail(ex);
        }
    }
}
