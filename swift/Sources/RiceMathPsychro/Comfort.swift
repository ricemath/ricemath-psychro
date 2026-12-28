// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
import CRiceMathPsychro

/// t_f in degF, rel_hum a fraction; result degF
/// C function: `rm_psychro_heat_index_f`.
public func heatIndexF(tF: Double, relHum: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_heat_index_f(tF, relHum, &o0), "heat_index_f")
    return o0
}

/// t_c in degC, rel_hum a fraction; result degC
/// C function: `rm_psychro_heat_index_c`.
public func heatIndexC(tC: Double, relHum: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_heat_index_c(tC, relHum, &o0), "heat_index_c")
    return o0
}

/// as heat_index_f; the air temperature outside the fit
/// C function: `rm_psychro_heat_index_f_or_air`.
public func heatIndexFOrAir(tF: Double, relHum: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_heat_index_f_or_air(tF, relHum, &o0), "heat_index_f_or_air")
    return o0
}

/// as heat_index_c; the air temperature outside the fit
/// C function: `rm_psychro_heat_index_c_or_air`.
public func heatIndexCOrAir(tC: Double, relHum: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_heat_index_c_or_air(tC, relHum, &o0), "heat_index_c_or_air")
    return o0
}

/// t_f in degF, v_mph in mph; result degF
/// C function: `rm_psychro_wind_chill_f`.
public func windChillF(tF: Double, vMph: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_wind_chill_f(tF, vMph, &o0), "wind_chill_f")
    return o0
}

/// t_c in degC, v_kmh in km/h; result degC
/// C function: `rm_psychro_wind_chill_c`.
public func windChillC(tC: Double, vKmh: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_wind_chill_c(tC, vKmh, &o0), "wind_chill_c")
    return o0
}

/// as wind_chill_f; the air temperature outside the range
/// C function: `rm_psychro_wind_chill_f_or_air`.
public func windChillFOrAir(tF: Double, vMph: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_wind_chill_f_or_air(tF, vMph, &o0), "wind_chill_f_or_air")
    return o0
}

/// as wind_chill_c; the air temperature outside the range
/// C function: `rm_psychro_wind_chill_c_or_air`.
public func windChillCOrAir(tC: Double, vKmh: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_wind_chill_c_or_air(tC, vKmh, &o0), "wind_chill_c_or_air")
    return o0
}

/// t_c and dew_point_c in degC; result humidex number
/// C function: `rm_psychro_humidex`.
public func humidex(tC: Double, dewPointC: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_humidex(tC, dewPointC, &o0), "humidex")
    return o0
}

/// t_c in degC, rel_hum a fraction; result humidex number
/// C function: `rm_psychro_humidex_from_rh`.
public func humidexFromRh(tC: Double, relHum: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_humidex_from_rh(tC, relHum, &o0), "humidex_from_rh")
    return o0
}

/// 1 inside the fitted range (t_f degF), else 0; NaN gives 0.
/// C function: `rm_psychro_heat_index_in_fitted_range`.
public func heatIndexInFittedRange(tF: Double, relHum: Double) throws -> Int32 {
    var o0 = Int32()
    try check(rm_psychro_heat_index_in_fitted_range(tF, relHum, &o0), "heat_index_in_fitted_range")
    return o0
}

/// Humidex band code 0 to 4.
/// C function: `rm_psychro_humidex_band`.
public func humidexBand(h: Double) throws -> Int32 {
    var o0 = Int32()
    try check(rm_psychro_humidex_band(h, &o0), "humidex_band")
    return o0
}

/// t_f in degF, rel_hum a fraction; result degF
/// C function: `rm_psychro_heat_index_f_f32`.
public func heatIndexF(tF: Float, relHum: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_heat_index_f_f32(tF, relHum, &o0), "heat_index_f_f32")
    return o0
}

/// t_c in degC, rel_hum a fraction; result degC
/// C function: `rm_psychro_heat_index_c_f32`.
public func heatIndexC(tC: Float, relHum: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_heat_index_c_f32(tC, relHum, &o0), "heat_index_c_f32")
    return o0
}

/// as heat_index_f; the air temperature outside the fit
/// C function: `rm_psychro_heat_index_f_or_air_f32`.
public func heatIndexFOrAir(tF: Float, relHum: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_heat_index_f_or_air_f32(tF, relHum, &o0), "heat_index_f_or_air_f32")
    return o0
}

/// as heat_index_c; the air temperature outside the fit
/// C function: `rm_psychro_heat_index_c_or_air_f32`.
public func heatIndexCOrAir(tC: Float, relHum: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_heat_index_c_or_air_f32(tC, relHum, &o0), "heat_index_c_or_air_f32")
    return o0
}

/// t_f in degF, v_mph in mph; result degF
/// C function: `rm_psychro_wind_chill_f_f32`.
public func windChillF(tF: Float, vMph: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_wind_chill_f_f32(tF, vMph, &o0), "wind_chill_f_f32")
    return o0
}

/// t_c in degC, v_kmh in km/h; result degC
/// C function: `rm_psychro_wind_chill_c_f32`.
public func windChillC(tC: Float, vKmh: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_wind_chill_c_f32(tC, vKmh, &o0), "wind_chill_c_f32")
    return o0
}

/// as wind_chill_f; the air temperature outside the range
/// C function: `rm_psychro_wind_chill_f_or_air_f32`.
public func windChillFOrAir(tF: Float, vMph: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_wind_chill_f_or_air_f32(tF, vMph, &o0), "wind_chill_f_or_air_f32")
    return o0
}

/// as wind_chill_c; the air temperature outside the range
/// C function: `rm_psychro_wind_chill_c_or_air_f32`.
public func windChillCOrAir(tC: Float, vKmh: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_wind_chill_c_or_air_f32(tC, vKmh, &o0), "wind_chill_c_or_air_f32")
    return o0
}

/// t_c and dew_point_c in degC; result humidex number
/// C function: `rm_psychro_humidex_f32`.
public func humidex(tC: Float, dewPointC: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_humidex_f32(tC, dewPointC, &o0), "humidex_f32")
    return o0
}

/// t_c in degC, rel_hum a fraction; result humidex number
/// C function: `rm_psychro_humidex_from_rh_f32`.
public func humidexFromRh(tC: Float, relHum: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_humidex_from_rh_f32(tC, relHum, &o0), "humidex_from_rh_f32")
    return o0
}

/// 1 inside the fitted range (t_f degF), else 0; NaN gives 0.
/// C function: `rm_psychro_heat_index_in_fitted_range_f32`.
public func heatIndexInFittedRange(tF: Float, relHum: Float) throws -> Int32 {
    var o0 = Int32()
    try check(rm_psychro_heat_index_in_fitted_range_f32(tF, relHum, &o0), "heat_index_in_fitted_range_f32")
    return o0
}

/// Humidex band code 0 to 4.
/// C function: `rm_psychro_humidex_band_f32`.
public func humidexBand(h: Float) throws -> Int32 {
    var o0 = Int32()
    try check(rm_psychro_humidex_band_f32(h, &o0), "humidex_band_f32")
    return o0
}

/// Mix two streams; flows per dry air.
/// C function: `rm_psychro_mix_streams_si`.
public func mixStreamsSi(m1: Double, t1: Double, w1: Double, m2: Double, t2: Double, w2: Double, pressure: Double) throws -> MixResult {
    var o0 = rm_psychro_mix_result()
    try check(rm_psychro_mix_streams_si(m1, t1, w1, m2, t2, w2, pressure, &o0), "mix_streams_si")
    return MixResult(o0)
}

/// Fraction of stream 1 for a target temperature.
/// C function: `rm_psychro_mix_fraction_for_temperature_si`.
public func mixFractionForTemperatureSi(t1: Double, w1: Double, t2: Double, w2: Double, tTarget: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_mix_fraction_for_temperature_si(t1, w1, t2, w2, tTarget, pressure, &o0), "mix_fraction_for_temperature_si")
    return o0
}

/// Fraction of stream 1 for a target humidity ratio.
/// C function: `rm_psychro_mix_fraction_for_humidity_si`.
public func mixFractionForHumiditySi(w1: Double, w2: Double, wTarget: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_mix_fraction_for_humidity_si(w1, w2, wTarget, &o0), "mix_fraction_for_humidity_si")
    return o0
}

/// Sensible heat of a stream with no condensate.
/// C function: `rm_psychro_sensible_heat_si`.
public func sensibleHeatSi(m: Double, tIn: Double, tOut: Double, w: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_sensible_heat_si(m, tIn, tOut, w, pressure, &o0), "sensible_heat_si")
    return o0
}

/// Loads of a cooling and dehumidifying coil.
/// C function: `rm_psychro_coil_loads_si`.
public func coilLoadsSi(m: Double, tIn: Double, wIn: Double, tOut: Double, wOut: Double, tCondensate: Double) throws -> CoilLoads {
    var o0 = rm_psychro_coil_loads()
    try check(rm_psychro_coil_loads_si(m, tIn, wIn, tOut, wOut, tCondensate, &o0), "coil_loads_si")
    return CoilLoads(o0)
}

/// Add steam to a stream.
/// C function: `rm_psychro_humidify_steam_si`.
public func humidifySteamSi(m: Double, tIn: Double, wIn: Double, steamFlow: Double, steamEnthalpy: Double, pressure: Double) throws -> ProcessState {
    var o0 = rm_psychro_process_state()
    try check(rm_psychro_humidify_steam_si(m, tIn, wIn, steamFlow, steamEnthalpy, pressure, &o0), "humidify_steam_si")
    return ProcessState(o0)
}

/// Spray or pad humidifier.
/// C function: `rm_psychro_humidify_adiabatic_si`.
public func humidifyAdiabaticSi(tIn: Double, wIn: Double, effectiveness: Double, pressure: Double) throws -> ProcessState {
    var o0 = rm_psychro_process_state()
    try check(rm_psychro_humidify_adiabatic_si(tIn, wIn, effectiveness, pressure, &o0), "humidify_adiabatic_si")
    return ProcessState(o0)
}

/// Coil with a bypass factor.
/// C function: `rm_psychro_coil_bypass_si`.
public func coilBypassSi(tIn: Double, wIn: Double, tApparatusDewPoint: Double, bypassFactor: Double, pressure: Double) throws -> ProcessState {
    var o0 = rm_psychro_process_state()
    try check(rm_psychro_coil_bypass_si(tIn, wIn, tApparatusDewPoint, bypassFactor, pressure, &o0), "coil_bypass_si")
    return ProcessState(o0)
}

/// Bypass factor from enthalpies.
/// C function: `rm_psychro_bypass_factor_of_si`.
public func bypassFactorOfSi(hIn: Double, hOut: Double, hAdp: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_bypass_factor_of_si(hIn, hOut, hAdp, &o0), "bypass_factor_of_si")
    return o0
}

/// Dry-air mass flow from a volume flow.
/// C function: `rm_psychro_dry_air_mass_flow_si`.
public func dryAirMassFlowSi(volumeFlow: Double, t: Double, w: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_dry_air_mass_flow_si(volumeFlow, t, w, pressure, &o0), "dry_air_mass_flow_si")
    return o0
}

/// Mix two streams; flows per dry air.
/// C function: `rm_psychro_mix_streams_ip`.
public func mixStreamsIp(m1: Double, t1: Double, w1: Double, m2: Double, t2: Double, w2: Double, pressure: Double) throws -> MixResult {
    var o0 = rm_psychro_mix_result()
    try check(rm_psychro_mix_streams_ip(m1, t1, w1, m2, t2, w2, pressure, &o0), "mix_streams_ip")
    return MixResult(o0)
}

/// Fraction of stream 1 for a target temperature.
/// C function: `rm_psychro_mix_fraction_for_temperature_ip`.
public func mixFractionForTemperatureIp(t1: Double, w1: Double, t2: Double, w2: Double, tTarget: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_mix_fraction_for_temperature_ip(t1, w1, t2, w2, tTarget, pressure, &o0), "mix_fraction_for_temperature_ip")
    return o0
}

/// Fraction of stream 1 for a target humidity ratio.
/// C function: `rm_psychro_mix_fraction_for_humidity_ip`.
public func mixFractionForHumidityIp(w1: Double, w2: Double, wTarget: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_mix_fraction_for_humidity_ip(w1, w2, wTarget, &o0), "mix_fraction_for_humidity_ip")
    return o0
}

/// Sensible heat of a stream with no condensate.
/// C function: `rm_psychro_sensible_heat_ip`.
public func sensibleHeatIp(m: Double, tIn: Double, tOut: Double, w: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_sensible_heat_ip(m, tIn, tOut, w, pressure, &o0), "sensible_heat_ip")
    return o0
}

/// Loads of a cooling and dehumidifying coil.
/// C function: `rm_psychro_coil_loads_ip`.
public func coilLoadsIp(m: Double, tIn: Double, wIn: Double, tOut: Double, wOut: Double, tCondensate: Double) throws -> CoilLoads {
    var o0 = rm_psychro_coil_loads()
    try check(rm_psychro_coil_loads_ip(m, tIn, wIn, tOut, wOut, tCondensate, &o0), "coil_loads_ip")
    return CoilLoads(o0)
}

/// Add steam to a stream.
/// C function: `rm_psychro_humidify_steam_ip`.
public func humidifySteamIp(m: Double, tIn: Double, wIn: Double, steamFlow: Double, steamEnthalpy: Double, pressure: Double) throws -> ProcessState {
    var o0 = rm_psychro_process_state()
    try check(rm_psychro_humidify_steam_ip(m, tIn, wIn, steamFlow, steamEnthalpy, pressure, &o0), "humidify_steam_ip")
    return ProcessState(o0)
}

/// Spray or pad humidifier.
/// C function: `rm_psychro_humidify_adiabatic_ip`.
public func humidifyAdiabaticIp(tIn: Double, wIn: Double, effectiveness: Double, pressure: Double) throws -> ProcessState {
    var o0 = rm_psychro_process_state()
    try check(rm_psychro_humidify_adiabatic_ip(tIn, wIn, effectiveness, pressure, &o0), "humidify_adiabatic_ip")
    return ProcessState(o0)
}

/// Coil with a bypass factor.
/// C function: `rm_psychro_coil_bypass_ip`.
public func coilBypassIp(tIn: Double, wIn: Double, tApparatusDewPoint: Double, bypassFactor: Double, pressure: Double) throws -> ProcessState {
    var o0 = rm_psychro_process_state()
    try check(rm_psychro_coil_bypass_ip(tIn, wIn, tApparatusDewPoint, bypassFactor, pressure, &o0), "coil_bypass_ip")
    return ProcessState(o0)
}

/// Bypass factor from enthalpies.
/// C function: `rm_psychro_bypass_factor_of_ip`.
public func bypassFactorOfIp(hIn: Double, hOut: Double, hAdp: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_bypass_factor_of_ip(hIn, hOut, hAdp, &o0), "bypass_factor_of_ip")
    return o0
}

/// Dry-air mass flow from a volume flow.
/// C function: `rm_psychro_dry_air_mass_flow_ip`.
public func dryAirMassFlowIp(volumeFlow: Double, t: Double, w: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_dry_air_mass_flow_ip(volumeFlow, t, w, pressure, &o0), "dry_air_mass_flow_ip")
    return o0
}
