// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
import CRiceMathPsychro

/// heat_index_f with a standard deviation; fit_uncertainty in the result unit.
/// C function: `rm_psychro_heat_index_f_u`.
public func heatIndexF(tF: Measured, relHum: Measured, fitUncertainty: Double = 0.0) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_heat_index_f_u(tF.c, relHum.c, fitUncertainty, &o0), "heat_index_f_u")
    return MeasuredResult(o0)
}

/// heat_index_c with a standard deviation; fit_uncertainty in the result unit.
/// C function: `rm_psychro_heat_index_c_u`.
public func heatIndexC(tC: Measured, relHum: Measured, fitUncertainty: Double = 0.0) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_heat_index_c_u(tC.c, relHum.c, fitUncertainty, &o0), "heat_index_c_u")
    return MeasuredResult(o0)
}

/// wind_chill_f with a standard deviation; fit_uncertainty in the result unit.
/// C function: `rm_psychro_wind_chill_f_u`.
public func windChillF(tF: Measured, vMph: Measured, fitUncertainty: Double = 0.0) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_wind_chill_f_u(tF.c, vMph.c, fitUncertainty, &o0), "wind_chill_f_u")
    return MeasuredResult(o0)
}

/// wind_chill_c with a standard deviation; fit_uncertainty in the result unit.
/// C function: `rm_psychro_wind_chill_c_u`.
public func windChillC(tC: Measured, vKmh: Measured, fitUncertainty: Double = 0.0) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_wind_chill_c_u(tC.c, vKmh.c, fitUncertainty, &o0), "wind_chill_c_u")
    return MeasuredResult(o0)
}

/// humidex with a standard deviation; fit_uncertainty in the result unit.
/// C function: `rm_psychro_humidex_u`.
public func humidex(tC: Measured, dewPointC: Measured, fitUncertainty: Double = 0.0) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_humidex_u(tC.c, dewPointC.c, fitUncertainty, &o0), "humidex_u")
    return MeasuredResult(o0)
}

/// humidex_from_rh with a standard deviation; fit_uncertainty in the result unit.
/// C function: `rm_psychro_humidex_from_rh_u`.
public func humidexFromRh(tC: Measured, relHum: Measured, fitUncertainty: Double = 0.0) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_humidex_from_rh_u(tC.c, relHum.c, fitUncertainty, &o0), "humidex_from_rh_u")
    return MeasuredResult(o0)
}

/// heat_index_f with a standard deviation; fit_uncertainty in the result unit.
/// C function: `rm_psychro_heat_index_f_u_f32`.
public func heatIndexF(tF: MeasuredFloat, relHum: MeasuredFloat, fitUncertainty: Double = 0.0) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_heat_index_f_u_f32(tF.c, relHum.c, fitUncertainty, &o0), "heat_index_f_u_f32")
    return MeasuredResultFloat(o0)
}

/// heat_index_c with a standard deviation; fit_uncertainty in the result unit.
/// C function: `rm_psychro_heat_index_c_u_f32`.
public func heatIndexC(tC: MeasuredFloat, relHum: MeasuredFloat, fitUncertainty: Double = 0.0) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_heat_index_c_u_f32(tC.c, relHum.c, fitUncertainty, &o0), "heat_index_c_u_f32")
    return MeasuredResultFloat(o0)
}

/// wind_chill_f with a standard deviation; fit_uncertainty in the result unit.
/// C function: `rm_psychro_wind_chill_f_u_f32`.
public func windChillF(tF: MeasuredFloat, vMph: MeasuredFloat, fitUncertainty: Double = 0.0) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_wind_chill_f_u_f32(tF.c, vMph.c, fitUncertainty, &o0), "wind_chill_f_u_f32")
    return MeasuredResultFloat(o0)
}

/// wind_chill_c with a standard deviation; fit_uncertainty in the result unit.
/// C function: `rm_psychro_wind_chill_c_u_f32`.
public func windChillC(tC: MeasuredFloat, vKmh: MeasuredFloat, fitUncertainty: Double = 0.0) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_wind_chill_c_u_f32(tC.c, vKmh.c, fitUncertainty, &o0), "wind_chill_c_u_f32")
    return MeasuredResultFloat(o0)
}

/// humidex with a standard deviation; fit_uncertainty in the result unit.
/// C function: `rm_psychro_humidex_u_f32`.
public func humidex(tC: MeasuredFloat, dewPointC: MeasuredFloat, fitUncertainty: Double = 0.0) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_humidex_u_f32(tC.c, dewPointC.c, fitUncertainty, &o0), "humidex_u_f32")
    return MeasuredResultFloat(o0)
}

/// humidex_from_rh with a standard deviation; fit_uncertainty in the result unit.
/// C function: `rm_psychro_humidex_from_rh_u_f32`.
public func humidexFromRh(tC: MeasuredFloat, relHum: MeasuredFloat, fitUncertainty: Double = 0.0) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_humidex_from_rh_u_f32(tC.c, relHum.c, fitUncertainty, &o0), "humidex_from_rh_u_f32")
    return MeasuredResultFloat(o0)
}

/// mix_streams with a standard deviation for each output (SI units).
/// C function: `rm_psychro_mix_streams_si_u`.
public func mixStreamsSi(m1: Measured, t1: Measured, w1: Measured, m2: Measured, t2: Measured, w2: Measured, pressure: Double) throws -> MixResultU {
    var o0 = rm_psychro_mix_result_u()
    try check(rm_psychro_mix_streams_si_u(m1.c, t1.c, w1.c, m2.c, t2.c, w2.c, pressure, &o0), "mix_streams_si_u")
    return MixResultU(o0)
}

/// coil_loads with a standard deviation for each output (SI units).
/// C function: `rm_psychro_coil_loads_si_u`.
public func coilLoadsSi(m: Measured, tIn: Measured, wIn: Measured, tOut: Measured, wOut: Measured, tCondensate: Measured) throws -> CoilLoadsU {
    var o0 = rm_psychro_coil_loads_u()
    try check(rm_psychro_coil_loads_si_u(m.c, tIn.c, wIn.c, tOut.c, wOut.c, tCondensate.c, &o0), "coil_loads_si_u")
    return CoilLoadsU(o0)
}
