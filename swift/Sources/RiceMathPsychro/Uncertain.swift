// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
import CRiceMathPsychro

/// The outputs of `calcFromRelHumSi`.
public struct CalcFromRelHumSiMeasuredResults: Sendable, Equatable {
    public let humRatio: MeasuredResult
    public let tWetBulb: MeasuredResult
    public let tDewPoint: MeasuredResult
    public let vapPres: MeasuredResult
    public let moistAirEnthalpy: MeasuredResult
    public let moistAirVolume: MeasuredResult
    public let degreeOfSaturation: MeasuredResult
}

/// calc_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 7 outputs (hum_ratio, t_wet_bulb, t_dew_point, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
/// C function: `rm_psychro_calc_from_rel_hum_si_u`.
public func calcFromRelHumSi(tDryBulb: Measured, relHum: Measured, pressure: Measured) throws -> CalcFromRelHumSiMeasuredResults {
    var o0 = rm_measured_out()
    var o1 = rm_measured_out()
    var o2 = rm_measured_out()
    var o3 = rm_measured_out()
    var o4 = rm_measured_out()
    var o5 = rm_measured_out()
    var o6 = rm_measured_out()
    try check(rm_psychro_calc_from_rel_hum_si_u(tDryBulb.c, relHum.c, pressure.c, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_rel_hum_si_u")
    return CalcFromRelHumSiMeasuredResults(humRatio: MeasuredResult(o0), tWetBulb: MeasuredResult(o1), tDewPoint: MeasuredResult(o2), vapPres: MeasuredResult(o3), moistAirEnthalpy: MeasuredResult(o4), moistAirVolume: MeasuredResult(o5), degreeOfSaturation: MeasuredResult(o6))
}

/// calcFromRelHumSi
/// C function: `rm_psychro_calc_from_rel_hum_si_propagate`.
public func calcFromRelHumSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "calc_from_rel_hum_si_propagate", inputs: 3, outputs: 7,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_calc_from_rel_hum_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// The outputs of `calcFromRelHumSi`.
public struct CalcFromRelHumSiMeasuredResultsFloat: Sendable, Equatable {
    public let humRatio: MeasuredResultFloat
    public let tWetBulb: MeasuredResultFloat
    public let tDewPoint: MeasuredResultFloat
    public let vapPres: MeasuredResultFloat
    public let moistAirEnthalpy: MeasuredResultFloat
    public let moistAirVolume: MeasuredResultFloat
    public let degreeOfSaturation: MeasuredResultFloat
}

/// calc_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 7 outputs (hum_ratio, t_wet_bulb, t_dew_point, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
/// C function: `rm_psychro_calc_from_rel_hum_si_f32_u`.
public func calcFromRelHumSi(tDryBulb: MeasuredFloat, relHum: MeasuredFloat, pressure: MeasuredFloat) throws -> CalcFromRelHumSiMeasuredResultsFloat {
    var o0 = rm_measured_out_f32()
    var o1 = rm_measured_out_f32()
    var o2 = rm_measured_out_f32()
    var o3 = rm_measured_out_f32()
    var o4 = rm_measured_out_f32()
    var o5 = rm_measured_out_f32()
    var o6 = rm_measured_out_f32()
    try check(rm_psychro_calc_from_rel_hum_si_f32_u(tDryBulb.c, relHum.c, pressure.c, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_rel_hum_si_f32_u")
    return CalcFromRelHumSiMeasuredResultsFloat(humRatio: MeasuredResultFloat(o0), tWetBulb: MeasuredResultFloat(o1), tDewPoint: MeasuredResultFloat(o2), vapPres: MeasuredResultFloat(o3), moistAirEnthalpy: MeasuredResultFloat(o4), moistAirVolume: MeasuredResultFloat(o5), degreeOfSaturation: MeasuredResultFloat(o6))
}

/// calcFromRelHumSi
/// C function: `rm_psychro_calc_from_rel_hum_si_f32_propagate`.
public func calcFromRelHumSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "calc_from_rel_hum_si_f32_propagate", inputs: 3, outputs: 7,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_calc_from_rel_hum_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// The outputs of `calcFromRelHumIp`.
public struct CalcFromRelHumIpMeasuredResults: Sendable, Equatable {
    public let humRatio: MeasuredResult
    public let tWetBulb: MeasuredResult
    public let tDewPoint: MeasuredResult
    public let vapPres: MeasuredResult
    public let moistAirEnthalpy: MeasuredResult
    public let moistAirVolume: MeasuredResult
    public let degreeOfSaturation: MeasuredResult
}

/// calc_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 7 outputs (hum_ratio, t_wet_bulb, t_dew_point, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
/// C function: `rm_psychro_calc_from_rel_hum_ip_u`.
public func calcFromRelHumIp(tDryBulb: Measured, relHum: Measured, pressure: Measured) throws -> CalcFromRelHumIpMeasuredResults {
    var o0 = rm_measured_out()
    var o1 = rm_measured_out()
    var o2 = rm_measured_out()
    var o3 = rm_measured_out()
    var o4 = rm_measured_out()
    var o5 = rm_measured_out()
    var o6 = rm_measured_out()
    try check(rm_psychro_calc_from_rel_hum_ip_u(tDryBulb.c, relHum.c, pressure.c, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_rel_hum_ip_u")
    return CalcFromRelHumIpMeasuredResults(humRatio: MeasuredResult(o0), tWetBulb: MeasuredResult(o1), tDewPoint: MeasuredResult(o2), vapPres: MeasuredResult(o3), moistAirEnthalpy: MeasuredResult(o4), moistAirVolume: MeasuredResult(o5), degreeOfSaturation: MeasuredResult(o6))
}

/// calcFromRelHumIp
/// C function: `rm_psychro_calc_from_rel_hum_ip_propagate`.
public func calcFromRelHumIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "calc_from_rel_hum_ip_propagate", inputs: 3, outputs: 7,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_calc_from_rel_hum_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// The outputs of `calcFromRelHumIp`.
public struct CalcFromRelHumIpMeasuredResultsFloat: Sendable, Equatable {
    public let humRatio: MeasuredResultFloat
    public let tWetBulb: MeasuredResultFloat
    public let tDewPoint: MeasuredResultFloat
    public let vapPres: MeasuredResultFloat
    public let moistAirEnthalpy: MeasuredResultFloat
    public let moistAirVolume: MeasuredResultFloat
    public let degreeOfSaturation: MeasuredResultFloat
}

/// calc_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 7 outputs (hum_ratio, t_wet_bulb, t_dew_point, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
/// C function: `rm_psychro_calc_from_rel_hum_ip_f32_u`.
public func calcFromRelHumIp(tDryBulb: MeasuredFloat, relHum: MeasuredFloat, pressure: MeasuredFloat) throws -> CalcFromRelHumIpMeasuredResultsFloat {
    var o0 = rm_measured_out_f32()
    var o1 = rm_measured_out_f32()
    var o2 = rm_measured_out_f32()
    var o3 = rm_measured_out_f32()
    var o4 = rm_measured_out_f32()
    var o5 = rm_measured_out_f32()
    var o6 = rm_measured_out_f32()
    try check(rm_psychro_calc_from_rel_hum_ip_f32_u(tDryBulb.c, relHum.c, pressure.c, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_rel_hum_ip_f32_u")
    return CalcFromRelHumIpMeasuredResultsFloat(humRatio: MeasuredResultFloat(o0), tWetBulb: MeasuredResultFloat(o1), tDewPoint: MeasuredResultFloat(o2), vapPres: MeasuredResultFloat(o3), moistAirEnthalpy: MeasuredResultFloat(o4), moistAirVolume: MeasuredResultFloat(o5), degreeOfSaturation: MeasuredResultFloat(o6))
}

/// calcFromRelHumIp
/// C function: `rm_psychro_calc_from_rel_hum_ip_f32_propagate`.
public func calcFromRelHumIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "calc_from_rel_hum_ip_f32_propagate", inputs: 3, outputs: 7,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_calc_from_rel_hum_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// The outputs of `calcFromTDewPointSi`.
public struct CalcFromTDewPointSiMeasuredResults: Sendable, Equatable {
    public let humRatio: MeasuredResult
    public let tWetBulb: MeasuredResult
    public let relHum: MeasuredResult
    public let vapPres: MeasuredResult
    public let moistAirEnthalpy: MeasuredResult
    public let moistAirVolume: MeasuredResult
    public let degreeOfSaturation: MeasuredResult
}

/// calc_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 7 outputs (hum_ratio, t_wet_bulb, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
/// C function: `rm_psychro_calc_from_t_dew_point_si_u`.
public func calcFromTDewPointSi(tDryBulb: Measured, tDewPoint: Measured, pressure: Measured) throws -> CalcFromTDewPointSiMeasuredResults {
    var o0 = rm_measured_out()
    var o1 = rm_measured_out()
    var o2 = rm_measured_out()
    var o3 = rm_measured_out()
    var o4 = rm_measured_out()
    var o5 = rm_measured_out()
    var o6 = rm_measured_out()
    try check(rm_psychro_calc_from_t_dew_point_si_u(tDryBulb.c, tDewPoint.c, pressure.c, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_t_dew_point_si_u")
    return CalcFromTDewPointSiMeasuredResults(humRatio: MeasuredResult(o0), tWetBulb: MeasuredResult(o1), relHum: MeasuredResult(o2), vapPres: MeasuredResult(o3), moistAirEnthalpy: MeasuredResult(o4), moistAirVolume: MeasuredResult(o5), degreeOfSaturation: MeasuredResult(o6))
}

/// calcFromTDewPointSi
/// C function: `rm_psychro_calc_from_t_dew_point_si_propagate`.
public func calcFromTDewPointSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "calc_from_t_dew_point_si_propagate", inputs: 3, outputs: 7,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_calc_from_t_dew_point_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// The outputs of `calcFromTDewPointSi`.
public struct CalcFromTDewPointSiMeasuredResultsFloat: Sendable, Equatable {
    public let humRatio: MeasuredResultFloat
    public let tWetBulb: MeasuredResultFloat
    public let relHum: MeasuredResultFloat
    public let vapPres: MeasuredResultFloat
    public let moistAirEnthalpy: MeasuredResultFloat
    public let moistAirVolume: MeasuredResultFloat
    public let degreeOfSaturation: MeasuredResultFloat
}

/// calc_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 7 outputs (hum_ratio, t_wet_bulb, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
/// C function: `rm_psychro_calc_from_t_dew_point_si_f32_u`.
public func calcFromTDewPointSi(tDryBulb: MeasuredFloat, tDewPoint: MeasuredFloat, pressure: MeasuredFloat) throws -> CalcFromTDewPointSiMeasuredResultsFloat {
    var o0 = rm_measured_out_f32()
    var o1 = rm_measured_out_f32()
    var o2 = rm_measured_out_f32()
    var o3 = rm_measured_out_f32()
    var o4 = rm_measured_out_f32()
    var o5 = rm_measured_out_f32()
    var o6 = rm_measured_out_f32()
    try check(rm_psychro_calc_from_t_dew_point_si_f32_u(tDryBulb.c, tDewPoint.c, pressure.c, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_t_dew_point_si_f32_u")
    return CalcFromTDewPointSiMeasuredResultsFloat(humRatio: MeasuredResultFloat(o0), tWetBulb: MeasuredResultFloat(o1), relHum: MeasuredResultFloat(o2), vapPres: MeasuredResultFloat(o3), moistAirEnthalpy: MeasuredResultFloat(o4), moistAirVolume: MeasuredResultFloat(o5), degreeOfSaturation: MeasuredResultFloat(o6))
}

/// calcFromTDewPointSi
/// C function: `rm_psychro_calc_from_t_dew_point_si_f32_propagate`.
public func calcFromTDewPointSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "calc_from_t_dew_point_si_f32_propagate", inputs: 3, outputs: 7,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_calc_from_t_dew_point_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// The outputs of `calcFromTDewPointIp`.
public struct CalcFromTDewPointIpMeasuredResults: Sendable, Equatable {
    public let humRatio: MeasuredResult
    public let tWetBulb: MeasuredResult
    public let relHum: MeasuredResult
    public let vapPres: MeasuredResult
    public let moistAirEnthalpy: MeasuredResult
    public let moistAirVolume: MeasuredResult
    public let degreeOfSaturation: MeasuredResult
}

/// calc_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 7 outputs (hum_ratio, t_wet_bulb, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
/// C function: `rm_psychro_calc_from_t_dew_point_ip_u`.
public func calcFromTDewPointIp(tDryBulb: Measured, tDewPoint: Measured, pressure: Measured) throws -> CalcFromTDewPointIpMeasuredResults {
    var o0 = rm_measured_out()
    var o1 = rm_measured_out()
    var o2 = rm_measured_out()
    var o3 = rm_measured_out()
    var o4 = rm_measured_out()
    var o5 = rm_measured_out()
    var o6 = rm_measured_out()
    try check(rm_psychro_calc_from_t_dew_point_ip_u(tDryBulb.c, tDewPoint.c, pressure.c, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_t_dew_point_ip_u")
    return CalcFromTDewPointIpMeasuredResults(humRatio: MeasuredResult(o0), tWetBulb: MeasuredResult(o1), relHum: MeasuredResult(o2), vapPres: MeasuredResult(o3), moistAirEnthalpy: MeasuredResult(o4), moistAirVolume: MeasuredResult(o5), degreeOfSaturation: MeasuredResult(o6))
}

/// calcFromTDewPointIp
/// C function: `rm_psychro_calc_from_t_dew_point_ip_propagate`.
public func calcFromTDewPointIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "calc_from_t_dew_point_ip_propagate", inputs: 3, outputs: 7,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_calc_from_t_dew_point_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// The outputs of `calcFromTDewPointIp`.
public struct CalcFromTDewPointIpMeasuredResultsFloat: Sendable, Equatable {
    public let humRatio: MeasuredResultFloat
    public let tWetBulb: MeasuredResultFloat
    public let relHum: MeasuredResultFloat
    public let vapPres: MeasuredResultFloat
    public let moistAirEnthalpy: MeasuredResultFloat
    public let moistAirVolume: MeasuredResultFloat
    public let degreeOfSaturation: MeasuredResultFloat
}

/// calc_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 7 outputs (hum_ratio, t_wet_bulb, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
/// C function: `rm_psychro_calc_from_t_dew_point_ip_f32_u`.
public func calcFromTDewPointIp(tDryBulb: MeasuredFloat, tDewPoint: MeasuredFloat, pressure: MeasuredFloat) throws -> CalcFromTDewPointIpMeasuredResultsFloat {
    var o0 = rm_measured_out_f32()
    var o1 = rm_measured_out_f32()
    var o2 = rm_measured_out_f32()
    var o3 = rm_measured_out_f32()
    var o4 = rm_measured_out_f32()
    var o5 = rm_measured_out_f32()
    var o6 = rm_measured_out_f32()
    try check(rm_psychro_calc_from_t_dew_point_ip_f32_u(tDryBulb.c, tDewPoint.c, pressure.c, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_t_dew_point_ip_f32_u")
    return CalcFromTDewPointIpMeasuredResultsFloat(humRatio: MeasuredResultFloat(o0), tWetBulb: MeasuredResultFloat(o1), relHum: MeasuredResultFloat(o2), vapPres: MeasuredResultFloat(o3), moistAirEnthalpy: MeasuredResultFloat(o4), moistAirVolume: MeasuredResultFloat(o5), degreeOfSaturation: MeasuredResultFloat(o6))
}

/// calcFromTDewPointIp
/// C function: `rm_psychro_calc_from_t_dew_point_ip_f32_propagate`.
public func calcFromTDewPointIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "calc_from_t_dew_point_ip_f32_propagate", inputs: 3, outputs: 7,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_calc_from_t_dew_point_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// The outputs of `calcFromTWetBulbSi`.
public struct CalcFromTWetBulbSiMeasuredResults: Sendable, Equatable {
    public let humRatio: MeasuredResult
    public let tDewPoint: MeasuredResult
    public let relHum: MeasuredResult
    public let vapPres: MeasuredResult
    public let moistAirEnthalpy: MeasuredResult
    public let moistAirVolume: MeasuredResult
    public let degreeOfSaturation: MeasuredResult
}

/// calc_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 7 outputs (hum_ratio, t_dew_point, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
/// C function: `rm_psychro_calc_from_t_wet_bulb_si_u`.
public func calcFromTWetBulbSi(tDryBulb: Measured, tWetBulb: Measured, pressure: Measured) throws -> CalcFromTWetBulbSiMeasuredResults {
    var o0 = rm_measured_out()
    var o1 = rm_measured_out()
    var o2 = rm_measured_out()
    var o3 = rm_measured_out()
    var o4 = rm_measured_out()
    var o5 = rm_measured_out()
    var o6 = rm_measured_out()
    try check(rm_psychro_calc_from_t_wet_bulb_si_u(tDryBulb.c, tWetBulb.c, pressure.c, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_t_wet_bulb_si_u")
    return CalcFromTWetBulbSiMeasuredResults(humRatio: MeasuredResult(o0), tDewPoint: MeasuredResult(o1), relHum: MeasuredResult(o2), vapPres: MeasuredResult(o3), moistAirEnthalpy: MeasuredResult(o4), moistAirVolume: MeasuredResult(o5), degreeOfSaturation: MeasuredResult(o6))
}

/// calcFromTWetBulbSi
/// C function: `rm_psychro_calc_from_t_wet_bulb_si_propagate`.
public func calcFromTWetBulbSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "calc_from_t_wet_bulb_si_propagate", inputs: 3, outputs: 7,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_calc_from_t_wet_bulb_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// The outputs of `calcFromTWetBulbSi`.
public struct CalcFromTWetBulbSiMeasuredResultsFloat: Sendable, Equatable {
    public let humRatio: MeasuredResultFloat
    public let tDewPoint: MeasuredResultFloat
    public let relHum: MeasuredResultFloat
    public let vapPres: MeasuredResultFloat
    public let moistAirEnthalpy: MeasuredResultFloat
    public let moistAirVolume: MeasuredResultFloat
    public let degreeOfSaturation: MeasuredResultFloat
}

/// calc_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 7 outputs (hum_ratio, t_dew_point, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
/// C function: `rm_psychro_calc_from_t_wet_bulb_si_f32_u`.
public func calcFromTWetBulbSi(tDryBulb: MeasuredFloat, tWetBulb: MeasuredFloat, pressure: MeasuredFloat) throws -> CalcFromTWetBulbSiMeasuredResultsFloat {
    var o0 = rm_measured_out_f32()
    var o1 = rm_measured_out_f32()
    var o2 = rm_measured_out_f32()
    var o3 = rm_measured_out_f32()
    var o4 = rm_measured_out_f32()
    var o5 = rm_measured_out_f32()
    var o6 = rm_measured_out_f32()
    try check(rm_psychro_calc_from_t_wet_bulb_si_f32_u(tDryBulb.c, tWetBulb.c, pressure.c, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_t_wet_bulb_si_f32_u")
    return CalcFromTWetBulbSiMeasuredResultsFloat(humRatio: MeasuredResultFloat(o0), tDewPoint: MeasuredResultFloat(o1), relHum: MeasuredResultFloat(o2), vapPres: MeasuredResultFloat(o3), moistAirEnthalpy: MeasuredResultFloat(o4), moistAirVolume: MeasuredResultFloat(o5), degreeOfSaturation: MeasuredResultFloat(o6))
}

/// calcFromTWetBulbSi
/// C function: `rm_psychro_calc_from_t_wet_bulb_si_f32_propagate`.
public func calcFromTWetBulbSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "calc_from_t_wet_bulb_si_f32_propagate", inputs: 3, outputs: 7,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_calc_from_t_wet_bulb_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// The outputs of `calcFromTWetBulbIp`.
public struct CalcFromTWetBulbIpMeasuredResults: Sendable, Equatable {
    public let humRatio: MeasuredResult
    public let tDewPoint: MeasuredResult
    public let relHum: MeasuredResult
    public let vapPres: MeasuredResult
    public let moistAirEnthalpy: MeasuredResult
    public let moistAirVolume: MeasuredResult
    public let degreeOfSaturation: MeasuredResult
}

/// calc_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 7 outputs (hum_ratio, t_dew_point, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
/// C function: `rm_psychro_calc_from_t_wet_bulb_ip_u`.
public func calcFromTWetBulbIp(tDryBulb: Measured, tWetBulb: Measured, pressure: Measured) throws -> CalcFromTWetBulbIpMeasuredResults {
    var o0 = rm_measured_out()
    var o1 = rm_measured_out()
    var o2 = rm_measured_out()
    var o3 = rm_measured_out()
    var o4 = rm_measured_out()
    var o5 = rm_measured_out()
    var o6 = rm_measured_out()
    try check(rm_psychro_calc_from_t_wet_bulb_ip_u(tDryBulb.c, tWetBulb.c, pressure.c, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_t_wet_bulb_ip_u")
    return CalcFromTWetBulbIpMeasuredResults(humRatio: MeasuredResult(o0), tDewPoint: MeasuredResult(o1), relHum: MeasuredResult(o2), vapPres: MeasuredResult(o3), moistAirEnthalpy: MeasuredResult(o4), moistAirVolume: MeasuredResult(o5), degreeOfSaturation: MeasuredResult(o6))
}

/// calcFromTWetBulbIp
/// C function: `rm_psychro_calc_from_t_wet_bulb_ip_propagate`.
public func calcFromTWetBulbIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "calc_from_t_wet_bulb_ip_propagate", inputs: 3, outputs: 7,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_calc_from_t_wet_bulb_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// The outputs of `calcFromTWetBulbIp`.
public struct CalcFromTWetBulbIpMeasuredResultsFloat: Sendable, Equatable {
    public let humRatio: MeasuredResultFloat
    public let tDewPoint: MeasuredResultFloat
    public let relHum: MeasuredResultFloat
    public let vapPres: MeasuredResultFloat
    public let moistAirEnthalpy: MeasuredResultFloat
    public let moistAirVolume: MeasuredResultFloat
    public let degreeOfSaturation: MeasuredResultFloat
}

/// calc_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 7 outputs (hum_ratio, t_dew_point, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
/// C function: `rm_psychro_calc_from_t_wet_bulb_ip_f32_u`.
public func calcFromTWetBulbIp(tDryBulb: MeasuredFloat, tWetBulb: MeasuredFloat, pressure: MeasuredFloat) throws -> CalcFromTWetBulbIpMeasuredResultsFloat {
    var o0 = rm_measured_out_f32()
    var o1 = rm_measured_out_f32()
    var o2 = rm_measured_out_f32()
    var o3 = rm_measured_out_f32()
    var o4 = rm_measured_out_f32()
    var o5 = rm_measured_out_f32()
    var o6 = rm_measured_out_f32()
    try check(rm_psychro_calc_from_t_wet_bulb_ip_f32_u(tDryBulb.c, tWetBulb.c, pressure.c, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_t_wet_bulb_ip_f32_u")
    return CalcFromTWetBulbIpMeasuredResultsFloat(humRatio: MeasuredResultFloat(o0), tDewPoint: MeasuredResultFloat(o1), relHum: MeasuredResultFloat(o2), vapPres: MeasuredResultFloat(o3), moistAirEnthalpy: MeasuredResultFloat(o4), moistAirVolume: MeasuredResultFloat(o5), degreeOfSaturation: MeasuredResultFloat(o6))
}

/// calcFromTWetBulbIp
/// C function: `rm_psychro_calc_from_t_wet_bulb_ip_f32_propagate`.
public func calcFromTWetBulbIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "calc_from_t_wet_bulb_ip_f32_propagate", inputs: 3, outputs: 7,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_calc_from_t_wet_bulb_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// degree_of_saturation: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (degree_of_saturation).
/// C function: `rm_psychro_degree_of_saturation_si_u`.
public func degreeOfSaturationSi(tDryBulb: Measured, humRatio: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_degree_of_saturation_si_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "degree_of_saturation_si_u")
    return MeasuredResult(o0)
}

/// degreeOfSaturationSi
/// C function: `rm_psychro_degree_of_saturation_si_propagate`.
public func degreeOfSaturationSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "degree_of_saturation_si_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_degree_of_saturation_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// degree_of_saturation: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (degree_of_saturation).
/// C function: `rm_psychro_degree_of_saturation_si_f32_u`.
public func degreeOfSaturationSi(tDryBulb: MeasuredFloat, humRatio: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_degree_of_saturation_si_f32_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "degree_of_saturation_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// degreeOfSaturationSi
/// C function: `rm_psychro_degree_of_saturation_si_f32_propagate`.
public func degreeOfSaturationSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "degree_of_saturation_si_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_degree_of_saturation_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// degree_of_saturation: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (degree_of_saturation).
/// C function: `rm_psychro_degree_of_saturation_ip_u`.
public func degreeOfSaturationIp(tDryBulb: Measured, humRatio: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_degree_of_saturation_ip_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "degree_of_saturation_ip_u")
    return MeasuredResult(o0)
}

/// degreeOfSaturationIp
/// C function: `rm_psychro_degree_of_saturation_ip_propagate`.
public func degreeOfSaturationIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "degree_of_saturation_ip_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_degree_of_saturation_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// degree_of_saturation: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (degree_of_saturation).
/// C function: `rm_psychro_degree_of_saturation_ip_f32_u`.
public func degreeOfSaturationIp(tDryBulb: MeasuredFloat, humRatio: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_degree_of_saturation_ip_f32_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "degree_of_saturation_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// degreeOfSaturationIp
/// C function: `rm_psychro_degree_of_saturation_ip_f32_propagate`.
public func degreeOfSaturationIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "degree_of_saturation_ip_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_degree_of_saturation_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// dry_air_density: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_density).
/// C function: `rm_psychro_dry_air_density_si_u`.
public func dryAirDensitySi(tDryBulb: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_dry_air_density_si_u(tDryBulb.c, pressure.c, &o0), "dry_air_density_si_u")
    return MeasuredResult(o0)
}

/// dryAirDensitySi
/// C function: `rm_psychro_dry_air_density_si_propagate`.
public func dryAirDensitySiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "dry_air_density_si_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_dry_air_density_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// dry_air_density: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_density).
/// C function: `rm_psychro_dry_air_density_si_f32_u`.
public func dryAirDensitySi(tDryBulb: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_dry_air_density_si_f32_u(tDryBulb.c, pressure.c, &o0), "dry_air_density_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// dryAirDensitySi
/// C function: `rm_psychro_dry_air_density_si_f32_propagate`.
public func dryAirDensitySiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "dry_air_density_si_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_dry_air_density_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// dry_air_density: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_density).
/// C function: `rm_psychro_dry_air_density_ip_u`.
public func dryAirDensityIp(tDryBulb: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_dry_air_density_ip_u(tDryBulb.c, pressure.c, &o0), "dry_air_density_ip_u")
    return MeasuredResult(o0)
}

/// dryAirDensityIp
/// C function: `rm_psychro_dry_air_density_ip_propagate`.
public func dryAirDensityIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "dry_air_density_ip_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_dry_air_density_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// dry_air_density: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_density).
/// C function: `rm_psychro_dry_air_density_ip_f32_u`.
public func dryAirDensityIp(tDryBulb: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_dry_air_density_ip_f32_u(tDryBulb.c, pressure.c, &o0), "dry_air_density_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// dryAirDensityIp
/// C function: `rm_psychro_dry_air_density_ip_f32_propagate`.
public func dryAirDensityIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "dry_air_density_ip_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_dry_air_density_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// dry_air_enthalpy: 1 inputs (t_dry_bulb); 1 outputs (dry_air_enthalpy).
/// C function: `rm_psychro_dry_air_enthalpy_si_u`.
public func dryAirEnthalpySi(tDryBulb: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_dry_air_enthalpy_si_u(tDryBulb.c, &o0), "dry_air_enthalpy_si_u")
    return MeasuredResult(o0)
}

/// dryAirEnthalpySi
/// C function: `rm_psychro_dry_air_enthalpy_si_propagate`.
public func dryAirEnthalpySiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "dry_air_enthalpy_si_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_dry_air_enthalpy_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// dry_air_enthalpy: 1 inputs (t_dry_bulb); 1 outputs (dry_air_enthalpy).
/// C function: `rm_psychro_dry_air_enthalpy_si_f32_u`.
public func dryAirEnthalpySi(tDryBulb: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_dry_air_enthalpy_si_f32_u(tDryBulb.c, &o0), "dry_air_enthalpy_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// dryAirEnthalpySi
/// C function: `rm_psychro_dry_air_enthalpy_si_f32_propagate`.
public func dryAirEnthalpySiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "dry_air_enthalpy_si_f32_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_dry_air_enthalpy_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// dry_air_enthalpy: 1 inputs (t_dry_bulb); 1 outputs (dry_air_enthalpy).
/// C function: `rm_psychro_dry_air_enthalpy_ip_u`.
public func dryAirEnthalpyIp(tDryBulb: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_dry_air_enthalpy_ip_u(tDryBulb.c, &o0), "dry_air_enthalpy_ip_u")
    return MeasuredResult(o0)
}

/// dryAirEnthalpyIp
/// C function: `rm_psychro_dry_air_enthalpy_ip_propagate`.
public func dryAirEnthalpyIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "dry_air_enthalpy_ip_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_dry_air_enthalpy_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// dry_air_enthalpy: 1 inputs (t_dry_bulb); 1 outputs (dry_air_enthalpy).
/// C function: `rm_psychro_dry_air_enthalpy_ip_f32_u`.
public func dryAirEnthalpyIp(tDryBulb: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_dry_air_enthalpy_ip_f32_u(tDryBulb.c, &o0), "dry_air_enthalpy_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// dryAirEnthalpyIp
/// C function: `rm_psychro_dry_air_enthalpy_ip_f32_propagate`.
public func dryAirEnthalpyIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "dry_air_enthalpy_ip_f32_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_dry_air_enthalpy_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// dry_air_volume: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_volume).
/// C function: `rm_psychro_dry_air_volume_si_u`.
public func dryAirVolumeSi(tDryBulb: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_dry_air_volume_si_u(tDryBulb.c, pressure.c, &o0), "dry_air_volume_si_u")
    return MeasuredResult(o0)
}

/// dryAirVolumeSi
/// C function: `rm_psychro_dry_air_volume_si_propagate`.
public func dryAirVolumeSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "dry_air_volume_si_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_dry_air_volume_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// dry_air_volume: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_volume).
/// C function: `rm_psychro_dry_air_volume_si_f32_u`.
public func dryAirVolumeSi(tDryBulb: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_dry_air_volume_si_f32_u(tDryBulb.c, pressure.c, &o0), "dry_air_volume_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// dryAirVolumeSi
/// C function: `rm_psychro_dry_air_volume_si_f32_propagate`.
public func dryAirVolumeSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "dry_air_volume_si_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_dry_air_volume_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// dry_air_volume: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_volume).
/// C function: `rm_psychro_dry_air_volume_ip_u`.
public func dryAirVolumeIp(tDryBulb: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_dry_air_volume_ip_u(tDryBulb.c, pressure.c, &o0), "dry_air_volume_ip_u")
    return MeasuredResult(o0)
}

/// dryAirVolumeIp
/// C function: `rm_psychro_dry_air_volume_ip_propagate`.
public func dryAirVolumeIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "dry_air_volume_ip_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_dry_air_volume_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// dry_air_volume: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_volume).
/// C function: `rm_psychro_dry_air_volume_ip_f32_u`.
public func dryAirVolumeIp(tDryBulb: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_dry_air_volume_ip_f32_u(tDryBulb.c, pressure.c, &o0), "dry_air_volume_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// dryAirVolumeIp
/// C function: `rm_psychro_dry_air_volume_ip_f32_propagate`.
public func dryAirVolumeIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "dry_air_volume_ip_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_dry_air_volume_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_enthalpy_and_t_dry_bulb: 2 inputs (enthalpy, t_dry_bulb); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_u`.
public func humRatioFromEnthalpyAndTDryBulbSi(enthalpy: Measured, tDryBulb: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_u(enthalpy.c, tDryBulb.c, &o0), "hum_ratio_from_enthalpy_and_t_dry_bulb_si_u")
    return MeasuredResult(o0)
}

/// humRatioFromEnthalpyAndTDryBulbSi
/// C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_propagate`.
public func humRatioFromEnthalpyAndTDryBulbSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "hum_ratio_from_enthalpy_and_t_dry_bulb_si_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_enthalpy_and_t_dry_bulb: 2 inputs (enthalpy, t_dry_bulb); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32_u`.
public func humRatioFromEnthalpyAndTDryBulbSi(enthalpy: MeasuredFloat, tDryBulb: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32_u(enthalpy.c, tDryBulb.c, &o0), "hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// humRatioFromEnthalpyAndTDryBulbSi
/// C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32_propagate`.
public func humRatioFromEnthalpyAndTDryBulbSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_enthalpy_and_t_dry_bulb: 2 inputs (enthalpy, t_dry_bulb); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_u`.
public func humRatioFromEnthalpyAndTDryBulbIp(enthalpy: Measured, tDryBulb: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_u(enthalpy.c, tDryBulb.c, &o0), "hum_ratio_from_enthalpy_and_t_dry_bulb_ip_u")
    return MeasuredResult(o0)
}

/// humRatioFromEnthalpyAndTDryBulbIp
/// C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_propagate`.
public func humRatioFromEnthalpyAndTDryBulbIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "hum_ratio_from_enthalpy_and_t_dry_bulb_ip_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_enthalpy_and_t_dry_bulb: 2 inputs (enthalpy, t_dry_bulb); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32_u`.
public func humRatioFromEnthalpyAndTDryBulbIp(enthalpy: MeasuredFloat, tDryBulb: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32_u(enthalpy.c, tDryBulb.c, &o0), "hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// humRatioFromEnthalpyAndTDryBulbIp
/// C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32_propagate`.
public func humRatioFromEnthalpyAndTDryBulbIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_rel_hum_si_u`.
public func humRatioFromRelHumSi(tDryBulb: Measured, relHum: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_hum_ratio_from_rel_hum_si_u(tDryBulb.c, relHum.c, pressure.c, &o0), "hum_ratio_from_rel_hum_si_u")
    return MeasuredResult(o0)
}

/// humRatioFromRelHumSi
/// C function: `rm_psychro_hum_ratio_from_rel_hum_si_propagate`.
public func humRatioFromRelHumSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "hum_ratio_from_rel_hum_si_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_rel_hum_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_rel_hum_si_f32_u`.
public func humRatioFromRelHumSi(tDryBulb: MeasuredFloat, relHum: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_hum_ratio_from_rel_hum_si_f32_u(tDryBulb.c, relHum.c, pressure.c, &o0), "hum_ratio_from_rel_hum_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// humRatioFromRelHumSi
/// C function: `rm_psychro_hum_ratio_from_rel_hum_si_f32_propagate`.
public func humRatioFromRelHumSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "hum_ratio_from_rel_hum_si_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_rel_hum_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_rel_hum_ip_u`.
public func humRatioFromRelHumIp(tDryBulb: Measured, relHum: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_hum_ratio_from_rel_hum_ip_u(tDryBulb.c, relHum.c, pressure.c, &o0), "hum_ratio_from_rel_hum_ip_u")
    return MeasuredResult(o0)
}

/// humRatioFromRelHumIp
/// C function: `rm_psychro_hum_ratio_from_rel_hum_ip_propagate`.
public func humRatioFromRelHumIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "hum_ratio_from_rel_hum_ip_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_rel_hum_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_rel_hum_ip_f32_u`.
public func humRatioFromRelHumIp(tDryBulb: MeasuredFloat, relHum: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_hum_ratio_from_rel_hum_ip_f32_u(tDryBulb.c, relHum.c, pressure.c, &o0), "hum_ratio_from_rel_hum_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// humRatioFromRelHumIp
/// C function: `rm_psychro_hum_ratio_from_rel_hum_ip_f32_propagate`.
public func humRatioFromRelHumIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "hum_ratio_from_rel_hum_ip_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_rel_hum_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_specific_hum: 1 inputs (specific_hum); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_specific_hum_si_u`.
public func humRatioFromSpecificHumSi(specificHum: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_hum_ratio_from_specific_hum_si_u(specificHum.c, &o0), "hum_ratio_from_specific_hum_si_u")
    return MeasuredResult(o0)
}

/// humRatioFromSpecificHumSi
/// C function: `rm_psychro_hum_ratio_from_specific_hum_si_propagate`.
public func humRatioFromSpecificHumSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "hum_ratio_from_specific_hum_si_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_specific_hum_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_specific_hum: 1 inputs (specific_hum); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_specific_hum_si_f32_u`.
public func humRatioFromSpecificHumSi(specificHum: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_hum_ratio_from_specific_hum_si_f32_u(specificHum.c, &o0), "hum_ratio_from_specific_hum_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// humRatioFromSpecificHumSi
/// C function: `rm_psychro_hum_ratio_from_specific_hum_si_f32_propagate`.
public func humRatioFromSpecificHumSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "hum_ratio_from_specific_hum_si_f32_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_specific_hum_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_specific_hum: 1 inputs (specific_hum); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_specific_hum_ip_u`.
public func humRatioFromSpecificHumIp(specificHum: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_hum_ratio_from_specific_hum_ip_u(specificHum.c, &o0), "hum_ratio_from_specific_hum_ip_u")
    return MeasuredResult(o0)
}

/// humRatioFromSpecificHumIp
/// C function: `rm_psychro_hum_ratio_from_specific_hum_ip_propagate`.
public func humRatioFromSpecificHumIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "hum_ratio_from_specific_hum_ip_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_specific_hum_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_specific_hum: 1 inputs (specific_hum); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_specific_hum_ip_f32_u`.
public func humRatioFromSpecificHumIp(specificHum: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_hum_ratio_from_specific_hum_ip_f32_u(specificHum.c, &o0), "hum_ratio_from_specific_hum_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// humRatioFromSpecificHumIp
/// C function: `rm_psychro_hum_ratio_from_specific_hum_ip_f32_propagate`.
public func humRatioFromSpecificHumIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "hum_ratio_from_specific_hum_ip_f32_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_specific_hum_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_t_dew_point: 2 inputs (t_dew_point, pressure); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_t_dew_point_si_u`.
public func humRatioFromTDewPointSi(tDewPoint: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_hum_ratio_from_t_dew_point_si_u(tDewPoint.c, pressure.c, &o0), "hum_ratio_from_t_dew_point_si_u")
    return MeasuredResult(o0)
}

/// humRatioFromTDewPointSi
/// C function: `rm_psychro_hum_ratio_from_t_dew_point_si_propagate`.
public func humRatioFromTDewPointSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "hum_ratio_from_t_dew_point_si_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_t_dew_point_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_t_dew_point: 2 inputs (t_dew_point, pressure); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_t_dew_point_si_f32_u`.
public func humRatioFromTDewPointSi(tDewPoint: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_hum_ratio_from_t_dew_point_si_f32_u(tDewPoint.c, pressure.c, &o0), "hum_ratio_from_t_dew_point_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// humRatioFromTDewPointSi
/// C function: `rm_psychro_hum_ratio_from_t_dew_point_si_f32_propagate`.
public func humRatioFromTDewPointSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "hum_ratio_from_t_dew_point_si_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_t_dew_point_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_t_dew_point: 2 inputs (t_dew_point, pressure); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_t_dew_point_ip_u`.
public func humRatioFromTDewPointIp(tDewPoint: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_hum_ratio_from_t_dew_point_ip_u(tDewPoint.c, pressure.c, &o0), "hum_ratio_from_t_dew_point_ip_u")
    return MeasuredResult(o0)
}

/// humRatioFromTDewPointIp
/// C function: `rm_psychro_hum_ratio_from_t_dew_point_ip_propagate`.
public func humRatioFromTDewPointIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "hum_ratio_from_t_dew_point_ip_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_t_dew_point_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_t_dew_point: 2 inputs (t_dew_point, pressure); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_t_dew_point_ip_f32_u`.
public func humRatioFromTDewPointIp(tDewPoint: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_hum_ratio_from_t_dew_point_ip_f32_u(tDewPoint.c, pressure.c, &o0), "hum_ratio_from_t_dew_point_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// humRatioFromTDewPointIp
/// C function: `rm_psychro_hum_ratio_from_t_dew_point_ip_f32_propagate`.
public func humRatioFromTDewPointIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "hum_ratio_from_t_dew_point_ip_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_t_dew_point_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_t_wet_bulb_si_u`.
public func humRatioFromTWetBulbSi(tDryBulb: Measured, tWetBulb: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_hum_ratio_from_t_wet_bulb_si_u(tDryBulb.c, tWetBulb.c, pressure.c, &o0), "hum_ratio_from_t_wet_bulb_si_u")
    return MeasuredResult(o0)
}

/// humRatioFromTWetBulbSi
/// C function: `rm_psychro_hum_ratio_from_t_wet_bulb_si_propagate`.
public func humRatioFromTWetBulbSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "hum_ratio_from_t_wet_bulb_si_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_t_wet_bulb_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_t_wet_bulb_si_f32_u`.
public func humRatioFromTWetBulbSi(tDryBulb: MeasuredFloat, tWetBulb: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_hum_ratio_from_t_wet_bulb_si_f32_u(tDryBulb.c, tWetBulb.c, pressure.c, &o0), "hum_ratio_from_t_wet_bulb_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// humRatioFromTWetBulbSi
/// C function: `rm_psychro_hum_ratio_from_t_wet_bulb_si_f32_propagate`.
public func humRatioFromTWetBulbSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "hum_ratio_from_t_wet_bulb_si_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_t_wet_bulb_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_t_wet_bulb_ip_u`.
public func humRatioFromTWetBulbIp(tDryBulb: Measured, tWetBulb: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_hum_ratio_from_t_wet_bulb_ip_u(tDryBulb.c, tWetBulb.c, pressure.c, &o0), "hum_ratio_from_t_wet_bulb_ip_u")
    return MeasuredResult(o0)
}

/// humRatioFromTWetBulbIp
/// C function: `rm_psychro_hum_ratio_from_t_wet_bulb_ip_propagate`.
public func humRatioFromTWetBulbIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "hum_ratio_from_t_wet_bulb_ip_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_t_wet_bulb_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32_u`.
public func humRatioFromTWetBulbIp(tDryBulb: MeasuredFloat, tWetBulb: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32_u(tDryBulb.c, tWetBulb.c, pressure.c, &o0), "hum_ratio_from_t_wet_bulb_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// humRatioFromTWetBulbIp
/// C function: `rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32_propagate`.
public func humRatioFromTWetBulbIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "hum_ratio_from_t_wet_bulb_ip_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_vap_pres: 2 inputs (vap_pres, pressure); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_vap_pres_si_u`.
public func humRatioFromVapPresSi(vapPres: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_hum_ratio_from_vap_pres_si_u(vapPres.c, pressure.c, &o0), "hum_ratio_from_vap_pres_si_u")
    return MeasuredResult(o0)
}

/// humRatioFromVapPresSi
/// C function: `rm_psychro_hum_ratio_from_vap_pres_si_propagate`.
public func humRatioFromVapPresSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "hum_ratio_from_vap_pres_si_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_vap_pres_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_vap_pres: 2 inputs (vap_pres, pressure); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_vap_pres_si_f32_u`.
public func humRatioFromVapPresSi(vapPres: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_hum_ratio_from_vap_pres_si_f32_u(vapPres.c, pressure.c, &o0), "hum_ratio_from_vap_pres_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// humRatioFromVapPresSi
/// C function: `rm_psychro_hum_ratio_from_vap_pres_si_f32_propagate`.
public func humRatioFromVapPresSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "hum_ratio_from_vap_pres_si_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_vap_pres_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_vap_pres: 2 inputs (vap_pres, pressure); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_vap_pres_ip_u`.
public func humRatioFromVapPresIp(vapPres: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_hum_ratio_from_vap_pres_ip_u(vapPres.c, pressure.c, &o0), "hum_ratio_from_vap_pres_ip_u")
    return MeasuredResult(o0)
}

/// humRatioFromVapPresIp
/// C function: `rm_psychro_hum_ratio_from_vap_pres_ip_propagate`.
public func humRatioFromVapPresIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "hum_ratio_from_vap_pres_ip_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_vap_pres_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// hum_ratio_from_vap_pres: 2 inputs (vap_pres, pressure); 1 outputs (hum_ratio).
/// C function: `rm_psychro_hum_ratio_from_vap_pres_ip_f32_u`.
public func humRatioFromVapPresIp(vapPres: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_hum_ratio_from_vap_pres_ip_f32_u(vapPres.c, pressure.c, &o0), "hum_ratio_from_vap_pres_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// humRatioFromVapPresIp
/// C function: `rm_psychro_hum_ratio_from_vap_pres_ip_f32_propagate`.
public func humRatioFromVapPresIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "hum_ratio_from_vap_pres_ip_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_hum_ratio_from_vap_pres_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// moist_air_density: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_density).
/// C function: `rm_psychro_moist_air_density_si_u`.
public func moistAirDensitySi(tDryBulb: Measured, humRatio: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_moist_air_density_si_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "moist_air_density_si_u")
    return MeasuredResult(o0)
}

/// moistAirDensitySi
/// C function: `rm_psychro_moist_air_density_si_propagate`.
public func moistAirDensitySiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "moist_air_density_si_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_moist_air_density_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// moist_air_density: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_density).
/// C function: `rm_psychro_moist_air_density_si_f32_u`.
public func moistAirDensitySi(tDryBulb: MeasuredFloat, humRatio: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_moist_air_density_si_f32_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "moist_air_density_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// moistAirDensitySi
/// C function: `rm_psychro_moist_air_density_si_f32_propagate`.
public func moistAirDensitySiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "moist_air_density_si_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_moist_air_density_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// moist_air_density: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_density).
/// C function: `rm_psychro_moist_air_density_ip_u`.
public func moistAirDensityIp(tDryBulb: Measured, humRatio: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_moist_air_density_ip_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "moist_air_density_ip_u")
    return MeasuredResult(o0)
}

/// moistAirDensityIp
/// C function: `rm_psychro_moist_air_density_ip_propagate`.
public func moistAirDensityIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "moist_air_density_ip_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_moist_air_density_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// moist_air_density: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_density).
/// C function: `rm_psychro_moist_air_density_ip_f32_u`.
public func moistAirDensityIp(tDryBulb: MeasuredFloat, humRatio: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_moist_air_density_ip_f32_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "moist_air_density_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// moistAirDensityIp
/// C function: `rm_psychro_moist_air_density_ip_f32_propagate`.
public func moistAirDensityIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "moist_air_density_ip_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_moist_air_density_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// moist_air_enthalpy: 2 inputs (t_dry_bulb, hum_ratio); 1 outputs (moist_air_enthalpy).
/// C function: `rm_psychro_moist_air_enthalpy_si_u`.
public func moistAirEnthalpySi(tDryBulb: Measured, humRatio: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_moist_air_enthalpy_si_u(tDryBulb.c, humRatio.c, &o0), "moist_air_enthalpy_si_u")
    return MeasuredResult(o0)
}

/// moistAirEnthalpySi
/// C function: `rm_psychro_moist_air_enthalpy_si_propagate`.
public func moistAirEnthalpySiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "moist_air_enthalpy_si_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_moist_air_enthalpy_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// moist_air_enthalpy: 2 inputs (t_dry_bulb, hum_ratio); 1 outputs (moist_air_enthalpy).
/// C function: `rm_psychro_moist_air_enthalpy_si_f32_u`.
public func moistAirEnthalpySi(tDryBulb: MeasuredFloat, humRatio: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_moist_air_enthalpy_si_f32_u(tDryBulb.c, humRatio.c, &o0), "moist_air_enthalpy_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// moistAirEnthalpySi
/// C function: `rm_psychro_moist_air_enthalpy_si_f32_propagate`.
public func moistAirEnthalpySiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "moist_air_enthalpy_si_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_moist_air_enthalpy_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// moist_air_enthalpy: 2 inputs (t_dry_bulb, hum_ratio); 1 outputs (moist_air_enthalpy).
/// C function: `rm_psychro_moist_air_enthalpy_ip_u`.
public func moistAirEnthalpyIp(tDryBulb: Measured, humRatio: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_moist_air_enthalpy_ip_u(tDryBulb.c, humRatio.c, &o0), "moist_air_enthalpy_ip_u")
    return MeasuredResult(o0)
}

/// moistAirEnthalpyIp
/// C function: `rm_psychro_moist_air_enthalpy_ip_propagate`.
public func moistAirEnthalpyIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "moist_air_enthalpy_ip_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_moist_air_enthalpy_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// moist_air_enthalpy: 2 inputs (t_dry_bulb, hum_ratio); 1 outputs (moist_air_enthalpy).
/// C function: `rm_psychro_moist_air_enthalpy_ip_f32_u`.
public func moistAirEnthalpyIp(tDryBulb: MeasuredFloat, humRatio: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_moist_air_enthalpy_ip_f32_u(tDryBulb.c, humRatio.c, &o0), "moist_air_enthalpy_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// moistAirEnthalpyIp
/// C function: `rm_psychro_moist_air_enthalpy_ip_f32_propagate`.
public func moistAirEnthalpyIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "moist_air_enthalpy_ip_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_moist_air_enthalpy_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// moist_air_volume: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_volume).
/// C function: `rm_psychro_moist_air_volume_si_u`.
public func moistAirVolumeSi(tDryBulb: Measured, humRatio: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_moist_air_volume_si_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "moist_air_volume_si_u")
    return MeasuredResult(o0)
}

/// moistAirVolumeSi
/// C function: `rm_psychro_moist_air_volume_si_propagate`.
public func moistAirVolumeSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "moist_air_volume_si_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_moist_air_volume_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// moist_air_volume: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_volume).
/// C function: `rm_psychro_moist_air_volume_si_f32_u`.
public func moistAirVolumeSi(tDryBulb: MeasuredFloat, humRatio: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_moist_air_volume_si_f32_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "moist_air_volume_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// moistAirVolumeSi
/// C function: `rm_psychro_moist_air_volume_si_f32_propagate`.
public func moistAirVolumeSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "moist_air_volume_si_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_moist_air_volume_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// moist_air_volume: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_volume).
/// C function: `rm_psychro_moist_air_volume_ip_u`.
public func moistAirVolumeIp(tDryBulb: Measured, humRatio: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_moist_air_volume_ip_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "moist_air_volume_ip_u")
    return MeasuredResult(o0)
}

/// moistAirVolumeIp
/// C function: `rm_psychro_moist_air_volume_ip_propagate`.
public func moistAirVolumeIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "moist_air_volume_ip_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_moist_air_volume_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// moist_air_volume: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_volume).
/// C function: `rm_psychro_moist_air_volume_ip_f32_u`.
public func moistAirVolumeIp(tDryBulb: MeasuredFloat, humRatio: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_moist_air_volume_ip_f32_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "moist_air_volume_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// moistAirVolumeIp
/// C function: `rm_psychro_moist_air_volume_ip_f32_propagate`.
public func moistAirVolumeIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "moist_air_volume_ip_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_moist_air_volume_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// rel_hum_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (rel_hum).
/// C function: `rm_psychro_rel_hum_from_hum_ratio_si_u`.
public func relHumFromHumRatioSi(tDryBulb: Measured, humRatio: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_rel_hum_from_hum_ratio_si_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "rel_hum_from_hum_ratio_si_u")
    return MeasuredResult(o0)
}

/// relHumFromHumRatioSi
/// C function: `rm_psychro_rel_hum_from_hum_ratio_si_propagate`.
public func relHumFromHumRatioSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "rel_hum_from_hum_ratio_si_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_rel_hum_from_hum_ratio_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// rel_hum_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (rel_hum).
/// C function: `rm_psychro_rel_hum_from_hum_ratio_si_f32_u`.
public func relHumFromHumRatioSi(tDryBulb: MeasuredFloat, humRatio: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_rel_hum_from_hum_ratio_si_f32_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "rel_hum_from_hum_ratio_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// relHumFromHumRatioSi
/// C function: `rm_psychro_rel_hum_from_hum_ratio_si_f32_propagate`.
public func relHumFromHumRatioSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "rel_hum_from_hum_ratio_si_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_rel_hum_from_hum_ratio_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// rel_hum_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (rel_hum).
/// C function: `rm_psychro_rel_hum_from_hum_ratio_ip_u`.
public func relHumFromHumRatioIp(tDryBulb: Measured, humRatio: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_rel_hum_from_hum_ratio_ip_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "rel_hum_from_hum_ratio_ip_u")
    return MeasuredResult(o0)
}

/// relHumFromHumRatioIp
/// C function: `rm_psychro_rel_hum_from_hum_ratio_ip_propagate`.
public func relHumFromHumRatioIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "rel_hum_from_hum_ratio_ip_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_rel_hum_from_hum_ratio_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// rel_hum_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (rel_hum).
/// C function: `rm_psychro_rel_hum_from_hum_ratio_ip_f32_u`.
public func relHumFromHumRatioIp(tDryBulb: MeasuredFloat, humRatio: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_rel_hum_from_hum_ratio_ip_f32_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "rel_hum_from_hum_ratio_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// relHumFromHumRatioIp
/// C function: `rm_psychro_rel_hum_from_hum_ratio_ip_f32_propagate`.
public func relHumFromHumRatioIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "rel_hum_from_hum_ratio_ip_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_rel_hum_from_hum_ratio_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// rel_hum_from_t_dew_point: 2 inputs (t_dry_bulb, t_dew_point); 1 outputs (rel_hum).
/// C function: `rm_psychro_rel_hum_from_t_dew_point_si_u`.
public func relHumFromTDewPointSi(tDryBulb: Measured, tDewPoint: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_rel_hum_from_t_dew_point_si_u(tDryBulb.c, tDewPoint.c, &o0), "rel_hum_from_t_dew_point_si_u")
    return MeasuredResult(o0)
}

/// relHumFromTDewPointSi
/// C function: `rm_psychro_rel_hum_from_t_dew_point_si_propagate`.
public func relHumFromTDewPointSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "rel_hum_from_t_dew_point_si_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_rel_hum_from_t_dew_point_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// rel_hum_from_t_dew_point: 2 inputs (t_dry_bulb, t_dew_point); 1 outputs (rel_hum).
/// C function: `rm_psychro_rel_hum_from_t_dew_point_si_f32_u`.
public func relHumFromTDewPointSi(tDryBulb: MeasuredFloat, tDewPoint: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_rel_hum_from_t_dew_point_si_f32_u(tDryBulb.c, tDewPoint.c, &o0), "rel_hum_from_t_dew_point_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// relHumFromTDewPointSi
/// C function: `rm_psychro_rel_hum_from_t_dew_point_si_f32_propagate`.
public func relHumFromTDewPointSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "rel_hum_from_t_dew_point_si_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_rel_hum_from_t_dew_point_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// rel_hum_from_t_dew_point: 2 inputs (t_dry_bulb, t_dew_point); 1 outputs (rel_hum).
/// C function: `rm_psychro_rel_hum_from_t_dew_point_ip_u`.
public func relHumFromTDewPointIp(tDryBulb: Measured, tDewPoint: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_rel_hum_from_t_dew_point_ip_u(tDryBulb.c, tDewPoint.c, &o0), "rel_hum_from_t_dew_point_ip_u")
    return MeasuredResult(o0)
}

/// relHumFromTDewPointIp
/// C function: `rm_psychro_rel_hum_from_t_dew_point_ip_propagate`.
public func relHumFromTDewPointIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "rel_hum_from_t_dew_point_ip_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_rel_hum_from_t_dew_point_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// rel_hum_from_t_dew_point: 2 inputs (t_dry_bulb, t_dew_point); 1 outputs (rel_hum).
/// C function: `rm_psychro_rel_hum_from_t_dew_point_ip_f32_u`.
public func relHumFromTDewPointIp(tDryBulb: MeasuredFloat, tDewPoint: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_rel_hum_from_t_dew_point_ip_f32_u(tDryBulb.c, tDewPoint.c, &o0), "rel_hum_from_t_dew_point_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// relHumFromTDewPointIp
/// C function: `rm_psychro_rel_hum_from_t_dew_point_ip_f32_propagate`.
public func relHumFromTDewPointIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "rel_hum_from_t_dew_point_ip_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_rel_hum_from_t_dew_point_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// rel_hum_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (rel_hum).
/// C function: `rm_psychro_rel_hum_from_t_wet_bulb_si_u`.
public func relHumFromTWetBulbSi(tDryBulb: Measured, tWetBulb: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_rel_hum_from_t_wet_bulb_si_u(tDryBulb.c, tWetBulb.c, pressure.c, &o0), "rel_hum_from_t_wet_bulb_si_u")
    return MeasuredResult(o0)
}

/// relHumFromTWetBulbSi
/// C function: `rm_psychro_rel_hum_from_t_wet_bulb_si_propagate`.
public func relHumFromTWetBulbSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "rel_hum_from_t_wet_bulb_si_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_rel_hum_from_t_wet_bulb_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// rel_hum_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (rel_hum).
/// C function: `rm_psychro_rel_hum_from_t_wet_bulb_si_f32_u`.
public func relHumFromTWetBulbSi(tDryBulb: MeasuredFloat, tWetBulb: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_rel_hum_from_t_wet_bulb_si_f32_u(tDryBulb.c, tWetBulb.c, pressure.c, &o0), "rel_hum_from_t_wet_bulb_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// relHumFromTWetBulbSi
/// C function: `rm_psychro_rel_hum_from_t_wet_bulb_si_f32_propagate`.
public func relHumFromTWetBulbSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "rel_hum_from_t_wet_bulb_si_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_rel_hum_from_t_wet_bulb_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// rel_hum_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (rel_hum).
/// C function: `rm_psychro_rel_hum_from_t_wet_bulb_ip_u`.
public func relHumFromTWetBulbIp(tDryBulb: Measured, tWetBulb: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_rel_hum_from_t_wet_bulb_ip_u(tDryBulb.c, tWetBulb.c, pressure.c, &o0), "rel_hum_from_t_wet_bulb_ip_u")
    return MeasuredResult(o0)
}

/// relHumFromTWetBulbIp
/// C function: `rm_psychro_rel_hum_from_t_wet_bulb_ip_propagate`.
public func relHumFromTWetBulbIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "rel_hum_from_t_wet_bulb_ip_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_rel_hum_from_t_wet_bulb_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// rel_hum_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (rel_hum).
/// C function: `rm_psychro_rel_hum_from_t_wet_bulb_ip_f32_u`.
public func relHumFromTWetBulbIp(tDryBulb: MeasuredFloat, tWetBulb: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_rel_hum_from_t_wet_bulb_ip_f32_u(tDryBulb.c, tWetBulb.c, pressure.c, &o0), "rel_hum_from_t_wet_bulb_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// relHumFromTWetBulbIp
/// C function: `rm_psychro_rel_hum_from_t_wet_bulb_ip_f32_propagate`.
public func relHumFromTWetBulbIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "rel_hum_from_t_wet_bulb_ip_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_rel_hum_from_t_wet_bulb_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// rel_hum_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (rel_hum).
/// C function: `rm_psychro_rel_hum_from_vap_pres_si_u`.
public func relHumFromVapPresSi(tDryBulb: Measured, vapPres: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_rel_hum_from_vap_pres_si_u(tDryBulb.c, vapPres.c, &o0), "rel_hum_from_vap_pres_si_u")
    return MeasuredResult(o0)
}

/// relHumFromVapPresSi
/// C function: `rm_psychro_rel_hum_from_vap_pres_si_propagate`.
public func relHumFromVapPresSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "rel_hum_from_vap_pres_si_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_rel_hum_from_vap_pres_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// rel_hum_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (rel_hum).
/// C function: `rm_psychro_rel_hum_from_vap_pres_si_f32_u`.
public func relHumFromVapPresSi(tDryBulb: MeasuredFloat, vapPres: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_rel_hum_from_vap_pres_si_f32_u(tDryBulb.c, vapPres.c, &o0), "rel_hum_from_vap_pres_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// relHumFromVapPresSi
/// C function: `rm_psychro_rel_hum_from_vap_pres_si_f32_propagate`.
public func relHumFromVapPresSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "rel_hum_from_vap_pres_si_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_rel_hum_from_vap_pres_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// rel_hum_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (rel_hum).
/// C function: `rm_psychro_rel_hum_from_vap_pres_ip_u`.
public func relHumFromVapPresIp(tDryBulb: Measured, vapPres: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_rel_hum_from_vap_pres_ip_u(tDryBulb.c, vapPres.c, &o0), "rel_hum_from_vap_pres_ip_u")
    return MeasuredResult(o0)
}

/// relHumFromVapPresIp
/// C function: `rm_psychro_rel_hum_from_vap_pres_ip_propagate`.
public func relHumFromVapPresIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "rel_hum_from_vap_pres_ip_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_rel_hum_from_vap_pres_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// rel_hum_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (rel_hum).
/// C function: `rm_psychro_rel_hum_from_vap_pres_ip_f32_u`.
public func relHumFromVapPresIp(tDryBulb: MeasuredFloat, vapPres: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_rel_hum_from_vap_pres_ip_f32_u(tDryBulb.c, vapPres.c, &o0), "rel_hum_from_vap_pres_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// relHumFromVapPresIp
/// C function: `rm_psychro_rel_hum_from_vap_pres_ip_f32_propagate`.
public func relHumFromVapPresIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "rel_hum_from_vap_pres_ip_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_rel_hum_from_vap_pres_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// sat_air_enthalpy: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_air_enthalpy).
/// C function: `rm_psychro_sat_air_enthalpy_si_u`.
public func satAirEnthalpySi(tDryBulb: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_sat_air_enthalpy_si_u(tDryBulb.c, pressure.c, &o0), "sat_air_enthalpy_si_u")
    return MeasuredResult(o0)
}

/// satAirEnthalpySi
/// C function: `rm_psychro_sat_air_enthalpy_si_propagate`.
public func satAirEnthalpySiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "sat_air_enthalpy_si_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_sat_air_enthalpy_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// sat_air_enthalpy: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_air_enthalpy).
/// C function: `rm_psychro_sat_air_enthalpy_si_f32_u`.
public func satAirEnthalpySi(tDryBulb: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_sat_air_enthalpy_si_f32_u(tDryBulb.c, pressure.c, &o0), "sat_air_enthalpy_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// satAirEnthalpySi
/// C function: `rm_psychro_sat_air_enthalpy_si_f32_propagate`.
public func satAirEnthalpySiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "sat_air_enthalpy_si_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_sat_air_enthalpy_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// sat_air_enthalpy: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_air_enthalpy).
/// C function: `rm_psychro_sat_air_enthalpy_ip_u`.
public func satAirEnthalpyIp(tDryBulb: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_sat_air_enthalpy_ip_u(tDryBulb.c, pressure.c, &o0), "sat_air_enthalpy_ip_u")
    return MeasuredResult(o0)
}

/// satAirEnthalpyIp
/// C function: `rm_psychro_sat_air_enthalpy_ip_propagate`.
public func satAirEnthalpyIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "sat_air_enthalpy_ip_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_sat_air_enthalpy_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// sat_air_enthalpy: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_air_enthalpy).
/// C function: `rm_psychro_sat_air_enthalpy_ip_f32_u`.
public func satAirEnthalpyIp(tDryBulb: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_sat_air_enthalpy_ip_f32_u(tDryBulb.c, pressure.c, &o0), "sat_air_enthalpy_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// satAirEnthalpyIp
/// C function: `rm_psychro_sat_air_enthalpy_ip_f32_propagate`.
public func satAirEnthalpyIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "sat_air_enthalpy_ip_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_sat_air_enthalpy_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// sat_hum_ratio: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_hum_ratio).
/// C function: `rm_psychro_sat_hum_ratio_si_u`.
public func satHumRatioSi(tDryBulb: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_sat_hum_ratio_si_u(tDryBulb.c, pressure.c, &o0), "sat_hum_ratio_si_u")
    return MeasuredResult(o0)
}

/// satHumRatioSi
/// C function: `rm_psychro_sat_hum_ratio_si_propagate`.
public func satHumRatioSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "sat_hum_ratio_si_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_sat_hum_ratio_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// sat_hum_ratio: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_hum_ratio).
/// C function: `rm_psychro_sat_hum_ratio_si_f32_u`.
public func satHumRatioSi(tDryBulb: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_sat_hum_ratio_si_f32_u(tDryBulb.c, pressure.c, &o0), "sat_hum_ratio_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// satHumRatioSi
/// C function: `rm_psychro_sat_hum_ratio_si_f32_propagate`.
public func satHumRatioSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "sat_hum_ratio_si_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_sat_hum_ratio_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// sat_hum_ratio: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_hum_ratio).
/// C function: `rm_psychro_sat_hum_ratio_ip_u`.
public func satHumRatioIp(tDryBulb: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_sat_hum_ratio_ip_u(tDryBulb.c, pressure.c, &o0), "sat_hum_ratio_ip_u")
    return MeasuredResult(o0)
}

/// satHumRatioIp
/// C function: `rm_psychro_sat_hum_ratio_ip_propagate`.
public func satHumRatioIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "sat_hum_ratio_ip_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_sat_hum_ratio_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// sat_hum_ratio: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_hum_ratio).
/// C function: `rm_psychro_sat_hum_ratio_ip_f32_u`.
public func satHumRatioIp(tDryBulb: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_sat_hum_ratio_ip_f32_u(tDryBulb.c, pressure.c, &o0), "sat_hum_ratio_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// satHumRatioIp
/// C function: `rm_psychro_sat_hum_ratio_ip_f32_propagate`.
public func satHumRatioIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "sat_hum_ratio_ip_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_sat_hum_ratio_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// sat_vap_pres: 1 inputs (t_dry_bulb); 1 outputs (sat_vap_pres).
/// C function: `rm_psychro_sat_vap_pres_si_u`.
public func satVapPresSi(tDryBulb: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_sat_vap_pres_si_u(tDryBulb.c, &o0), "sat_vap_pres_si_u")
    return MeasuredResult(o0)
}

/// satVapPresSi
/// C function: `rm_psychro_sat_vap_pres_si_propagate`.
public func satVapPresSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "sat_vap_pres_si_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_sat_vap_pres_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// sat_vap_pres: 1 inputs (t_dry_bulb); 1 outputs (sat_vap_pres).
/// C function: `rm_psychro_sat_vap_pres_si_f32_u`.
public func satVapPresSi(tDryBulb: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_sat_vap_pres_si_f32_u(tDryBulb.c, &o0), "sat_vap_pres_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// satVapPresSi
/// C function: `rm_psychro_sat_vap_pres_si_f32_propagate`.
public func satVapPresSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "sat_vap_pres_si_f32_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_sat_vap_pres_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// sat_vap_pres: 1 inputs (t_dry_bulb); 1 outputs (sat_vap_pres).
/// C function: `rm_psychro_sat_vap_pres_ip_u`.
public func satVapPresIp(tDryBulb: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_sat_vap_pres_ip_u(tDryBulb.c, &o0), "sat_vap_pres_ip_u")
    return MeasuredResult(o0)
}

/// satVapPresIp
/// C function: `rm_psychro_sat_vap_pres_ip_propagate`.
public func satVapPresIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "sat_vap_pres_ip_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_sat_vap_pres_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// sat_vap_pres: 1 inputs (t_dry_bulb); 1 outputs (sat_vap_pres).
/// C function: `rm_psychro_sat_vap_pres_ip_f32_u`.
public func satVapPresIp(tDryBulb: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_sat_vap_pres_ip_f32_u(tDryBulb.c, &o0), "sat_vap_pres_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// satVapPresIp
/// C function: `rm_psychro_sat_vap_pres_ip_f32_propagate`.
public func satVapPresIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "sat_vap_pres_ip_f32_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_sat_vap_pres_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// sea_level_pressure: 3 inputs (station_pressure, altitude, t_dry_bulb); 1 outputs (sea_level_pressure).
/// C function: `rm_psychro_sea_level_pressure_si_u`.
public func seaLevelPressureSi(stationPressure: Measured, altitude: Measured, tDryBulb: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_sea_level_pressure_si_u(stationPressure.c, altitude.c, tDryBulb.c, &o0), "sea_level_pressure_si_u")
    return MeasuredResult(o0)
}

/// seaLevelPressureSi
/// C function: `rm_psychro_sea_level_pressure_si_propagate`.
public func seaLevelPressureSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "sea_level_pressure_si_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_sea_level_pressure_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// sea_level_pressure: 3 inputs (station_pressure, altitude, t_dry_bulb); 1 outputs (sea_level_pressure).
/// C function: `rm_psychro_sea_level_pressure_si_f32_u`.
public func seaLevelPressureSi(stationPressure: MeasuredFloat, altitude: MeasuredFloat, tDryBulb: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_sea_level_pressure_si_f32_u(stationPressure.c, altitude.c, tDryBulb.c, &o0), "sea_level_pressure_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// seaLevelPressureSi
/// C function: `rm_psychro_sea_level_pressure_si_f32_propagate`.
public func seaLevelPressureSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "sea_level_pressure_si_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_sea_level_pressure_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// sea_level_pressure: 3 inputs (station_pressure, altitude, t_dry_bulb); 1 outputs (sea_level_pressure).
/// C function: `rm_psychro_sea_level_pressure_ip_u`.
public func seaLevelPressureIp(stationPressure: Measured, altitude: Measured, tDryBulb: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_sea_level_pressure_ip_u(stationPressure.c, altitude.c, tDryBulb.c, &o0), "sea_level_pressure_ip_u")
    return MeasuredResult(o0)
}

/// seaLevelPressureIp
/// C function: `rm_psychro_sea_level_pressure_ip_propagate`.
public func seaLevelPressureIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "sea_level_pressure_ip_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_sea_level_pressure_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// sea_level_pressure: 3 inputs (station_pressure, altitude, t_dry_bulb); 1 outputs (sea_level_pressure).
/// C function: `rm_psychro_sea_level_pressure_ip_f32_u`.
public func seaLevelPressureIp(stationPressure: MeasuredFloat, altitude: MeasuredFloat, tDryBulb: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_sea_level_pressure_ip_f32_u(stationPressure.c, altitude.c, tDryBulb.c, &o0), "sea_level_pressure_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// seaLevelPressureIp
/// C function: `rm_psychro_sea_level_pressure_ip_f32_propagate`.
public func seaLevelPressureIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "sea_level_pressure_ip_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_sea_level_pressure_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// specific_hum_from_hum_ratio: 1 inputs (hum_ratio); 1 outputs (specific_hum).
/// C function: `rm_psychro_specific_hum_from_hum_ratio_si_u`.
public func specificHumFromHumRatioSi(humRatio: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_specific_hum_from_hum_ratio_si_u(humRatio.c, &o0), "specific_hum_from_hum_ratio_si_u")
    return MeasuredResult(o0)
}

/// specificHumFromHumRatioSi
/// C function: `rm_psychro_specific_hum_from_hum_ratio_si_propagate`.
public func specificHumFromHumRatioSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "specific_hum_from_hum_ratio_si_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_specific_hum_from_hum_ratio_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// specific_hum_from_hum_ratio: 1 inputs (hum_ratio); 1 outputs (specific_hum).
/// C function: `rm_psychro_specific_hum_from_hum_ratio_si_f32_u`.
public func specificHumFromHumRatioSi(humRatio: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_specific_hum_from_hum_ratio_si_f32_u(humRatio.c, &o0), "specific_hum_from_hum_ratio_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// specificHumFromHumRatioSi
/// C function: `rm_psychro_specific_hum_from_hum_ratio_si_f32_propagate`.
public func specificHumFromHumRatioSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "specific_hum_from_hum_ratio_si_f32_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_specific_hum_from_hum_ratio_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// specific_hum_from_hum_ratio: 1 inputs (hum_ratio); 1 outputs (specific_hum).
/// C function: `rm_psychro_specific_hum_from_hum_ratio_ip_u`.
public func specificHumFromHumRatioIp(humRatio: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_specific_hum_from_hum_ratio_ip_u(humRatio.c, &o0), "specific_hum_from_hum_ratio_ip_u")
    return MeasuredResult(o0)
}

/// specificHumFromHumRatioIp
/// C function: `rm_psychro_specific_hum_from_hum_ratio_ip_propagate`.
public func specificHumFromHumRatioIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "specific_hum_from_hum_ratio_ip_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_specific_hum_from_hum_ratio_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// specific_hum_from_hum_ratio: 1 inputs (hum_ratio); 1 outputs (specific_hum).
/// C function: `rm_psychro_specific_hum_from_hum_ratio_ip_f32_u`.
public func specificHumFromHumRatioIp(humRatio: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_specific_hum_from_hum_ratio_ip_f32_u(humRatio.c, &o0), "specific_hum_from_hum_ratio_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// specificHumFromHumRatioIp
/// C function: `rm_psychro_specific_hum_from_hum_ratio_ip_f32_propagate`.
public func specificHumFromHumRatioIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "specific_hum_from_hum_ratio_ip_f32_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_specific_hum_from_hum_ratio_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// standard_atm_pressure: 1 inputs (altitude); 1 outputs (standard_atm_pressure).
/// C function: `rm_psychro_standard_atm_pressure_si_u`.
public func standardAtmPressureSi(altitude: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_standard_atm_pressure_si_u(altitude.c, &o0), "standard_atm_pressure_si_u")
    return MeasuredResult(o0)
}

/// standardAtmPressureSi
/// C function: `rm_psychro_standard_atm_pressure_si_propagate`.
public func standardAtmPressureSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "standard_atm_pressure_si_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_standard_atm_pressure_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// standard_atm_pressure: 1 inputs (altitude); 1 outputs (standard_atm_pressure).
/// C function: `rm_psychro_standard_atm_pressure_si_f32_u`.
public func standardAtmPressureSi(altitude: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_standard_atm_pressure_si_f32_u(altitude.c, &o0), "standard_atm_pressure_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// standardAtmPressureSi
/// C function: `rm_psychro_standard_atm_pressure_si_f32_propagate`.
public func standardAtmPressureSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "standard_atm_pressure_si_f32_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_standard_atm_pressure_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// standard_atm_pressure: 1 inputs (altitude); 1 outputs (standard_atm_pressure).
/// C function: `rm_psychro_standard_atm_pressure_ip_u`.
public func standardAtmPressureIp(altitude: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_standard_atm_pressure_ip_u(altitude.c, &o0), "standard_atm_pressure_ip_u")
    return MeasuredResult(o0)
}

/// standardAtmPressureIp
/// C function: `rm_psychro_standard_atm_pressure_ip_propagate`.
public func standardAtmPressureIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "standard_atm_pressure_ip_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_standard_atm_pressure_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// standard_atm_pressure: 1 inputs (altitude); 1 outputs (standard_atm_pressure).
/// C function: `rm_psychro_standard_atm_pressure_ip_f32_u`.
public func standardAtmPressureIp(altitude: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_standard_atm_pressure_ip_f32_u(altitude.c, &o0), "standard_atm_pressure_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// standardAtmPressureIp
/// C function: `rm_psychro_standard_atm_pressure_ip_f32_propagate`.
public func standardAtmPressureIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "standard_atm_pressure_ip_f32_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_standard_atm_pressure_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// standard_atm_temperature: 1 inputs (altitude); 1 outputs (standard_atm_temperature).
/// C function: `rm_psychro_standard_atm_temperature_si_u`.
public func standardAtmTemperatureSi(altitude: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_standard_atm_temperature_si_u(altitude.c, &o0), "standard_atm_temperature_si_u")
    return MeasuredResult(o0)
}

/// standardAtmTemperatureSi
/// C function: `rm_psychro_standard_atm_temperature_si_propagate`.
public func standardAtmTemperatureSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "standard_atm_temperature_si_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_standard_atm_temperature_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// standard_atm_temperature: 1 inputs (altitude); 1 outputs (standard_atm_temperature).
/// C function: `rm_psychro_standard_atm_temperature_si_f32_u`.
public func standardAtmTemperatureSi(altitude: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_standard_atm_temperature_si_f32_u(altitude.c, &o0), "standard_atm_temperature_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// standardAtmTemperatureSi
/// C function: `rm_psychro_standard_atm_temperature_si_f32_propagate`.
public func standardAtmTemperatureSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "standard_atm_temperature_si_f32_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_standard_atm_temperature_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// standard_atm_temperature: 1 inputs (altitude); 1 outputs (standard_atm_temperature).
/// C function: `rm_psychro_standard_atm_temperature_ip_u`.
public func standardAtmTemperatureIp(altitude: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_standard_atm_temperature_ip_u(altitude.c, &o0), "standard_atm_temperature_ip_u")
    return MeasuredResult(o0)
}

/// standardAtmTemperatureIp
/// C function: `rm_psychro_standard_atm_temperature_ip_propagate`.
public func standardAtmTemperatureIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "standard_atm_temperature_ip_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_standard_atm_temperature_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// standard_atm_temperature: 1 inputs (altitude); 1 outputs (standard_atm_temperature).
/// C function: `rm_psychro_standard_atm_temperature_ip_f32_u`.
public func standardAtmTemperatureIp(altitude: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_standard_atm_temperature_ip_f32_u(altitude.c, &o0), "standard_atm_temperature_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// standardAtmTemperatureIp
/// C function: `rm_psychro_standard_atm_temperature_ip_f32_propagate`.
public func standardAtmTemperatureIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "standard_atm_temperature_ip_f32_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_standard_atm_temperature_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// station_pressure: 3 inputs (sea_level_pressure, altitude, t_dry_bulb); 1 outputs (station_pressure).
/// C function: `rm_psychro_station_pressure_si_u`.
public func stationPressureSi(seaLevelPressure: Measured, altitude: Measured, tDryBulb: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_station_pressure_si_u(seaLevelPressure.c, altitude.c, tDryBulb.c, &o0), "station_pressure_si_u")
    return MeasuredResult(o0)
}

/// stationPressureSi
/// C function: `rm_psychro_station_pressure_si_propagate`.
public func stationPressureSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "station_pressure_si_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_station_pressure_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// station_pressure: 3 inputs (sea_level_pressure, altitude, t_dry_bulb); 1 outputs (station_pressure).
/// C function: `rm_psychro_station_pressure_si_f32_u`.
public func stationPressureSi(seaLevelPressure: MeasuredFloat, altitude: MeasuredFloat, tDryBulb: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_station_pressure_si_f32_u(seaLevelPressure.c, altitude.c, tDryBulb.c, &o0), "station_pressure_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// stationPressureSi
/// C function: `rm_psychro_station_pressure_si_f32_propagate`.
public func stationPressureSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "station_pressure_si_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_station_pressure_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// station_pressure: 3 inputs (sea_level_pressure, altitude, t_dry_bulb); 1 outputs (station_pressure).
/// C function: `rm_psychro_station_pressure_ip_u`.
public func stationPressureIp(seaLevelPressure: Measured, altitude: Measured, tDryBulb: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_station_pressure_ip_u(seaLevelPressure.c, altitude.c, tDryBulb.c, &o0), "station_pressure_ip_u")
    return MeasuredResult(o0)
}

/// stationPressureIp
/// C function: `rm_psychro_station_pressure_ip_propagate`.
public func stationPressureIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "station_pressure_ip_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_station_pressure_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// station_pressure: 3 inputs (sea_level_pressure, altitude, t_dry_bulb); 1 outputs (station_pressure).
/// C function: `rm_psychro_station_pressure_ip_f32_u`.
public func stationPressureIp(seaLevelPressure: MeasuredFloat, altitude: MeasuredFloat, tDryBulb: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_station_pressure_ip_f32_u(seaLevelPressure.c, altitude.c, tDryBulb.c, &o0), "station_pressure_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// stationPressureIp
/// C function: `rm_psychro_station_pressure_ip_f32_propagate`.
public func stationPressureIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "station_pressure_ip_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_station_pressure_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_celsius_from_t_kelvin: 1 inputs (t_kelvin); 1 outputs (t_celsius).
/// C function: `rm_psychro_t_celsius_from_t_kelvin_si_u`.
public func tCelsiusFromTKelvinSi(tKelvin: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_celsius_from_t_kelvin_si_u(tKelvin.c, &o0), "t_celsius_from_t_kelvin_si_u")
    return MeasuredResult(o0)
}

/// tCelsiusFromTKelvinSi
/// C function: `rm_psychro_t_celsius_from_t_kelvin_si_propagate`.
public func tCelsiusFromTKelvinSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_celsius_from_t_kelvin_si_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_celsius_from_t_kelvin_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_celsius_from_t_kelvin: 1 inputs (t_kelvin); 1 outputs (t_celsius).
/// C function: `rm_psychro_t_celsius_from_t_kelvin_si_f32_u`.
public func tCelsiusFromTKelvinSi(tKelvin: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_celsius_from_t_kelvin_si_f32_u(tKelvin.c, &o0), "t_celsius_from_t_kelvin_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// tCelsiusFromTKelvinSi
/// C function: `rm_psychro_t_celsius_from_t_kelvin_si_f32_propagate`.
public func tCelsiusFromTKelvinSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_celsius_from_t_kelvin_si_f32_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_celsius_from_t_kelvin_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dew_point_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_dew_point).
/// C function: `rm_psychro_t_dew_point_from_hum_ratio_si_u`.
public func tDewPointFromHumRatioSi(tDryBulb: Measured, humRatio: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_dew_point_from_hum_ratio_si_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "t_dew_point_from_hum_ratio_si_u")
    return MeasuredResult(o0)
}

/// tDewPointFromHumRatioSi
/// C function: `rm_psychro_t_dew_point_from_hum_ratio_si_propagate`.
public func tDewPointFromHumRatioSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_dew_point_from_hum_ratio_si_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dew_point_from_hum_ratio_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dew_point_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_dew_point).
/// C function: `rm_psychro_t_dew_point_from_hum_ratio_si_f32_u`.
public func tDewPointFromHumRatioSi(tDryBulb: MeasuredFloat, humRatio: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_dew_point_from_hum_ratio_si_f32_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "t_dew_point_from_hum_ratio_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// tDewPointFromHumRatioSi
/// C function: `rm_psychro_t_dew_point_from_hum_ratio_si_f32_propagate`.
public func tDewPointFromHumRatioSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_dew_point_from_hum_ratio_si_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dew_point_from_hum_ratio_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dew_point_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_dew_point).
/// C function: `rm_psychro_t_dew_point_from_hum_ratio_ip_u`.
public func tDewPointFromHumRatioIp(tDryBulb: Measured, humRatio: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_dew_point_from_hum_ratio_ip_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "t_dew_point_from_hum_ratio_ip_u")
    return MeasuredResult(o0)
}

/// tDewPointFromHumRatioIp
/// C function: `rm_psychro_t_dew_point_from_hum_ratio_ip_propagate`.
public func tDewPointFromHumRatioIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_dew_point_from_hum_ratio_ip_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dew_point_from_hum_ratio_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dew_point_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_dew_point).
/// C function: `rm_psychro_t_dew_point_from_hum_ratio_ip_f32_u`.
public func tDewPointFromHumRatioIp(tDryBulb: MeasuredFloat, humRatio: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_dew_point_from_hum_ratio_ip_f32_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "t_dew_point_from_hum_ratio_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// tDewPointFromHumRatioIp
/// C function: `rm_psychro_t_dew_point_from_hum_ratio_ip_f32_propagate`.
public func tDewPointFromHumRatioIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_dew_point_from_hum_ratio_ip_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dew_point_from_hum_ratio_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dew_point_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (t_dew_point).
/// C function: `rm_psychro_t_dew_point_from_rel_hum_si_u`.
public func tDewPointFromRelHumSi(tDryBulb: Measured, relHum: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_dew_point_from_rel_hum_si_u(tDryBulb.c, relHum.c, &o0), "t_dew_point_from_rel_hum_si_u")
    return MeasuredResult(o0)
}

/// tDewPointFromRelHumSi
/// C function: `rm_psychro_t_dew_point_from_rel_hum_si_propagate`.
public func tDewPointFromRelHumSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_dew_point_from_rel_hum_si_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dew_point_from_rel_hum_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dew_point_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (t_dew_point).
/// C function: `rm_psychro_t_dew_point_from_rel_hum_si_f32_u`.
public func tDewPointFromRelHumSi(tDryBulb: MeasuredFloat, relHum: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_dew_point_from_rel_hum_si_f32_u(tDryBulb.c, relHum.c, &o0), "t_dew_point_from_rel_hum_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// tDewPointFromRelHumSi
/// C function: `rm_psychro_t_dew_point_from_rel_hum_si_f32_propagate`.
public func tDewPointFromRelHumSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_dew_point_from_rel_hum_si_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dew_point_from_rel_hum_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dew_point_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (t_dew_point).
/// C function: `rm_psychro_t_dew_point_from_rel_hum_ip_u`.
public func tDewPointFromRelHumIp(tDryBulb: Measured, relHum: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_dew_point_from_rel_hum_ip_u(tDryBulb.c, relHum.c, &o0), "t_dew_point_from_rel_hum_ip_u")
    return MeasuredResult(o0)
}

/// tDewPointFromRelHumIp
/// C function: `rm_psychro_t_dew_point_from_rel_hum_ip_propagate`.
public func tDewPointFromRelHumIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_dew_point_from_rel_hum_ip_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dew_point_from_rel_hum_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dew_point_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (t_dew_point).
/// C function: `rm_psychro_t_dew_point_from_rel_hum_ip_f32_u`.
public func tDewPointFromRelHumIp(tDryBulb: MeasuredFloat, relHum: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_dew_point_from_rel_hum_ip_f32_u(tDryBulb.c, relHum.c, &o0), "t_dew_point_from_rel_hum_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// tDewPointFromRelHumIp
/// C function: `rm_psychro_t_dew_point_from_rel_hum_ip_f32_propagate`.
public func tDewPointFromRelHumIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_dew_point_from_rel_hum_ip_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dew_point_from_rel_hum_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dew_point_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (t_dew_point).
/// C function: `rm_psychro_t_dew_point_from_t_wet_bulb_si_u`.
public func tDewPointFromTWetBulbSi(tDryBulb: Measured, tWetBulb: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_dew_point_from_t_wet_bulb_si_u(tDryBulb.c, tWetBulb.c, pressure.c, &o0), "t_dew_point_from_t_wet_bulb_si_u")
    return MeasuredResult(o0)
}

/// tDewPointFromTWetBulbSi
/// C function: `rm_psychro_t_dew_point_from_t_wet_bulb_si_propagate`.
public func tDewPointFromTWetBulbSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_dew_point_from_t_wet_bulb_si_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dew_point_from_t_wet_bulb_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dew_point_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (t_dew_point).
/// C function: `rm_psychro_t_dew_point_from_t_wet_bulb_si_f32_u`.
public func tDewPointFromTWetBulbSi(tDryBulb: MeasuredFloat, tWetBulb: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_dew_point_from_t_wet_bulb_si_f32_u(tDryBulb.c, tWetBulb.c, pressure.c, &o0), "t_dew_point_from_t_wet_bulb_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// tDewPointFromTWetBulbSi
/// C function: `rm_psychro_t_dew_point_from_t_wet_bulb_si_f32_propagate`.
public func tDewPointFromTWetBulbSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_dew_point_from_t_wet_bulb_si_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dew_point_from_t_wet_bulb_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dew_point_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (t_dew_point).
/// C function: `rm_psychro_t_dew_point_from_t_wet_bulb_ip_u`.
public func tDewPointFromTWetBulbIp(tDryBulb: Measured, tWetBulb: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_dew_point_from_t_wet_bulb_ip_u(tDryBulb.c, tWetBulb.c, pressure.c, &o0), "t_dew_point_from_t_wet_bulb_ip_u")
    return MeasuredResult(o0)
}

/// tDewPointFromTWetBulbIp
/// C function: `rm_psychro_t_dew_point_from_t_wet_bulb_ip_propagate`.
public func tDewPointFromTWetBulbIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_dew_point_from_t_wet_bulb_ip_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dew_point_from_t_wet_bulb_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dew_point_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (t_dew_point).
/// C function: `rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32_u`.
public func tDewPointFromTWetBulbIp(tDryBulb: MeasuredFloat, tWetBulb: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32_u(tDryBulb.c, tWetBulb.c, pressure.c, &o0), "t_dew_point_from_t_wet_bulb_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// tDewPointFromTWetBulbIp
/// C function: `rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32_propagate`.
public func tDewPointFromTWetBulbIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_dew_point_from_t_wet_bulb_ip_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dew_point_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (t_dew_point).
/// C function: `rm_psychro_t_dew_point_from_vap_pres_si_u`.
public func tDewPointFromVapPresSi(tDryBulb: Measured, vapPres: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_dew_point_from_vap_pres_si_u(tDryBulb.c, vapPres.c, &o0), "t_dew_point_from_vap_pres_si_u")
    return MeasuredResult(o0)
}

/// tDewPointFromVapPresSi
/// C function: `rm_psychro_t_dew_point_from_vap_pres_si_propagate`.
public func tDewPointFromVapPresSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_dew_point_from_vap_pres_si_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dew_point_from_vap_pres_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dew_point_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (t_dew_point).
/// C function: `rm_psychro_t_dew_point_from_vap_pres_si_f32_u`.
public func tDewPointFromVapPresSi(tDryBulb: MeasuredFloat, vapPres: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_dew_point_from_vap_pres_si_f32_u(tDryBulb.c, vapPres.c, &o0), "t_dew_point_from_vap_pres_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// tDewPointFromVapPresSi
/// C function: `rm_psychro_t_dew_point_from_vap_pres_si_f32_propagate`.
public func tDewPointFromVapPresSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_dew_point_from_vap_pres_si_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dew_point_from_vap_pres_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dew_point_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (t_dew_point).
/// C function: `rm_psychro_t_dew_point_from_vap_pres_ip_u`.
public func tDewPointFromVapPresIp(tDryBulb: Measured, vapPres: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_dew_point_from_vap_pres_ip_u(tDryBulb.c, vapPres.c, &o0), "t_dew_point_from_vap_pres_ip_u")
    return MeasuredResult(o0)
}

/// tDewPointFromVapPresIp
/// C function: `rm_psychro_t_dew_point_from_vap_pres_ip_propagate`.
public func tDewPointFromVapPresIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_dew_point_from_vap_pres_ip_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dew_point_from_vap_pres_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dew_point_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (t_dew_point).
/// C function: `rm_psychro_t_dew_point_from_vap_pres_ip_f32_u`.
public func tDewPointFromVapPresIp(tDryBulb: MeasuredFloat, vapPres: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_dew_point_from_vap_pres_ip_f32_u(tDryBulb.c, vapPres.c, &o0), "t_dew_point_from_vap_pres_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// tDewPointFromVapPresIp
/// C function: `rm_psychro_t_dew_point_from_vap_pres_ip_f32_propagate`.
public func tDewPointFromVapPresIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_dew_point_from_vap_pres_ip_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dew_point_from_vap_pres_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dry_bulb_from_enthalpy_and_hum_ratio: 2 inputs (enthalpy, hum_ratio); 1 outputs (t_dry_bulb).
/// C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_u`.
public func tDryBulbFromEnthalpyAndHumRatioSi(enthalpy: Measured, humRatio: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_u(enthalpy.c, humRatio.c, &o0), "t_dry_bulb_from_enthalpy_and_hum_ratio_si_u")
    return MeasuredResult(o0)
}

/// tDryBulbFromEnthalpyAndHumRatioSi
/// C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_propagate`.
public func tDryBulbFromEnthalpyAndHumRatioSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_dry_bulb_from_enthalpy_and_hum_ratio_si_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dry_bulb_from_enthalpy_and_hum_ratio: 2 inputs (enthalpy, hum_ratio); 1 outputs (t_dry_bulb).
/// C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_u`.
public func tDryBulbFromEnthalpyAndHumRatioSi(enthalpy: MeasuredFloat, humRatio: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_u(enthalpy.c, humRatio.c, &o0), "t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// tDryBulbFromEnthalpyAndHumRatioSi
/// C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_propagate`.
public func tDryBulbFromEnthalpyAndHumRatioSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dry_bulb_from_enthalpy_and_hum_ratio: 2 inputs (enthalpy, hum_ratio); 1 outputs (t_dry_bulb).
/// C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_u`.
public func tDryBulbFromEnthalpyAndHumRatioIp(enthalpy: Measured, humRatio: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_u(enthalpy.c, humRatio.c, &o0), "t_dry_bulb_from_enthalpy_and_hum_ratio_ip_u")
    return MeasuredResult(o0)
}

/// tDryBulbFromEnthalpyAndHumRatioIp
/// C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_propagate`.
public func tDryBulbFromEnthalpyAndHumRatioIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_dry_bulb_from_enthalpy_and_hum_ratio_ip_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dry_bulb_from_enthalpy_and_hum_ratio: 2 inputs (enthalpy, hum_ratio); 1 outputs (t_dry_bulb).
/// C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_u`.
public func tDryBulbFromEnthalpyAndHumRatioIp(enthalpy: MeasuredFloat, humRatio: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_u(enthalpy.c, humRatio.c, &o0), "t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// tDryBulbFromEnthalpyAndHumRatioIp
/// C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_propagate`.
public func tDryBulbFromEnthalpyAndHumRatioIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dry_bulb_from_moist_air_volume_and_hum_ratio: 3 inputs (volume, hum_ratio, pressure); 1 outputs (t_dry_bulb).
/// C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_u`.
public func tDryBulbFromMoistAirVolumeAndHumRatioSi(volume: Measured, humRatio: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_u(volume.c, humRatio.c, pressure.c, &o0), "t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_u")
    return MeasuredResult(o0)
}

/// tDryBulbFromMoistAirVolumeAndHumRatioSi
/// C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_propagate`.
public func tDryBulbFromMoistAirVolumeAndHumRatioSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dry_bulb_from_moist_air_volume_and_hum_ratio: 3 inputs (volume, hum_ratio, pressure); 1 outputs (t_dry_bulb).
/// C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32_u`.
public func tDryBulbFromMoistAirVolumeAndHumRatioSi(volume: MeasuredFloat, humRatio: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32_u(volume.c, humRatio.c, pressure.c, &o0), "t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// tDryBulbFromMoistAirVolumeAndHumRatioSi
/// C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32_propagate`.
public func tDryBulbFromMoistAirVolumeAndHumRatioSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dry_bulb_from_moist_air_volume_and_hum_ratio: 3 inputs (volume, hum_ratio, pressure); 1 outputs (t_dry_bulb).
/// C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_u`.
public func tDryBulbFromMoistAirVolumeAndHumRatioIp(volume: Measured, humRatio: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_u(volume.c, humRatio.c, pressure.c, &o0), "t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_u")
    return MeasuredResult(o0)
}

/// tDryBulbFromMoistAirVolumeAndHumRatioIp
/// C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_propagate`.
public func tDryBulbFromMoistAirVolumeAndHumRatioIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_dry_bulb_from_moist_air_volume_and_hum_ratio: 3 inputs (volume, hum_ratio, pressure); 1 outputs (t_dry_bulb).
/// C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_u`.
public func tDryBulbFromMoistAirVolumeAndHumRatioIp(volume: MeasuredFloat, humRatio: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_u(volume.c, humRatio.c, pressure.c, &o0), "t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// tDryBulbFromMoistAirVolumeAndHumRatioIp
/// C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_propagate`.
public func tDryBulbFromMoistAirVolumeAndHumRatioIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_fahrenheit_from_t_rankine: 1 inputs (t_rankine); 1 outputs (t_fahrenheit).
/// C function: `rm_psychro_t_fahrenheit_from_t_rankine_ip_u`.
public func tFahrenheitFromTRankineIp(tRankine: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_fahrenheit_from_t_rankine_ip_u(tRankine.c, &o0), "t_fahrenheit_from_t_rankine_ip_u")
    return MeasuredResult(o0)
}

/// tFahrenheitFromTRankineIp
/// C function: `rm_psychro_t_fahrenheit_from_t_rankine_ip_propagate`.
public func tFahrenheitFromTRankineIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_fahrenheit_from_t_rankine_ip_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_fahrenheit_from_t_rankine_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_fahrenheit_from_t_rankine: 1 inputs (t_rankine); 1 outputs (t_fahrenheit).
/// C function: `rm_psychro_t_fahrenheit_from_t_rankine_ip_f32_u`.
public func tFahrenheitFromTRankineIp(tRankine: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_fahrenheit_from_t_rankine_ip_f32_u(tRankine.c, &o0), "t_fahrenheit_from_t_rankine_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// tFahrenheitFromTRankineIp
/// C function: `rm_psychro_t_fahrenheit_from_t_rankine_ip_f32_propagate`.
public func tFahrenheitFromTRankineIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_fahrenheit_from_t_rankine_ip_f32_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_fahrenheit_from_t_rankine_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_kelvin_from_t_celsius: 1 inputs (t_celsius); 1 outputs (t_kelvin).
/// C function: `rm_psychro_t_kelvin_from_t_celsius_si_u`.
public func tKelvinFromTCelsiusSi(tCelsius: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_kelvin_from_t_celsius_si_u(tCelsius.c, &o0), "t_kelvin_from_t_celsius_si_u")
    return MeasuredResult(o0)
}

/// tKelvinFromTCelsiusSi
/// C function: `rm_psychro_t_kelvin_from_t_celsius_si_propagate`.
public func tKelvinFromTCelsiusSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_kelvin_from_t_celsius_si_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_kelvin_from_t_celsius_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_kelvin_from_t_celsius: 1 inputs (t_celsius); 1 outputs (t_kelvin).
/// C function: `rm_psychro_t_kelvin_from_t_celsius_si_f32_u`.
public func tKelvinFromTCelsiusSi(tCelsius: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_kelvin_from_t_celsius_si_f32_u(tCelsius.c, &o0), "t_kelvin_from_t_celsius_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// tKelvinFromTCelsiusSi
/// C function: `rm_psychro_t_kelvin_from_t_celsius_si_f32_propagate`.
public func tKelvinFromTCelsiusSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_kelvin_from_t_celsius_si_f32_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_kelvin_from_t_celsius_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_rankine_from_t_fahrenheit: 1 inputs (t_fahrenheit); 1 outputs (t_rankine).
/// C function: `rm_psychro_t_rankine_from_t_fahrenheit_ip_u`.
public func tRankineFromTFahrenheitIp(tFahrenheit: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_rankine_from_t_fahrenheit_ip_u(tFahrenheit.c, &o0), "t_rankine_from_t_fahrenheit_ip_u")
    return MeasuredResult(o0)
}

/// tRankineFromTFahrenheitIp
/// C function: `rm_psychro_t_rankine_from_t_fahrenheit_ip_propagate`.
public func tRankineFromTFahrenheitIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_rankine_from_t_fahrenheit_ip_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_rankine_from_t_fahrenheit_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_rankine_from_t_fahrenheit: 1 inputs (t_fahrenheit); 1 outputs (t_rankine).
/// C function: `rm_psychro_t_rankine_from_t_fahrenheit_ip_f32_u`.
public func tRankineFromTFahrenheitIp(tFahrenheit: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_rankine_from_t_fahrenheit_ip_f32_u(tFahrenheit.c, &o0), "t_rankine_from_t_fahrenheit_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// tRankineFromTFahrenheitIp
/// C function: `rm_psychro_t_rankine_from_t_fahrenheit_ip_f32_propagate`.
public func tRankineFromTFahrenheitIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_rankine_from_t_fahrenheit_ip_f32_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_rankine_from_t_fahrenheit_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_wet_bulb_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_wet_bulb).
/// C function: `rm_psychro_t_wet_bulb_from_hum_ratio_si_u`.
public func tWetBulbFromHumRatioSi(tDryBulb: Measured, humRatio: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_wet_bulb_from_hum_ratio_si_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "t_wet_bulb_from_hum_ratio_si_u")
    return MeasuredResult(o0)
}

/// tWetBulbFromHumRatioSi
/// C function: `rm_psychro_t_wet_bulb_from_hum_ratio_si_propagate`.
public func tWetBulbFromHumRatioSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_wet_bulb_from_hum_ratio_si_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_wet_bulb_from_hum_ratio_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_wet_bulb_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_wet_bulb).
/// C function: `rm_psychro_t_wet_bulb_from_hum_ratio_si_f32_u`.
public func tWetBulbFromHumRatioSi(tDryBulb: MeasuredFloat, humRatio: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_wet_bulb_from_hum_ratio_si_f32_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "t_wet_bulb_from_hum_ratio_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// tWetBulbFromHumRatioSi
/// C function: `rm_psychro_t_wet_bulb_from_hum_ratio_si_f32_propagate`.
public func tWetBulbFromHumRatioSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_wet_bulb_from_hum_ratio_si_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_wet_bulb_from_hum_ratio_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_wet_bulb_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_wet_bulb).
/// C function: `rm_psychro_t_wet_bulb_from_hum_ratio_ip_u`.
public func tWetBulbFromHumRatioIp(tDryBulb: Measured, humRatio: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_wet_bulb_from_hum_ratio_ip_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "t_wet_bulb_from_hum_ratio_ip_u")
    return MeasuredResult(o0)
}

/// tWetBulbFromHumRatioIp
/// C function: `rm_psychro_t_wet_bulb_from_hum_ratio_ip_propagate`.
public func tWetBulbFromHumRatioIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_wet_bulb_from_hum_ratio_ip_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_wet_bulb_from_hum_ratio_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_wet_bulb_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_wet_bulb).
/// C function: `rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32_u`.
public func tWetBulbFromHumRatioIp(tDryBulb: MeasuredFloat, humRatio: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "t_wet_bulb_from_hum_ratio_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// tWetBulbFromHumRatioIp
/// C function: `rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32_propagate`.
public func tWetBulbFromHumRatioIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_wet_bulb_from_hum_ratio_ip_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_wet_bulb_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (t_wet_bulb).
/// C function: `rm_psychro_t_wet_bulb_from_rel_hum_si_u`.
public func tWetBulbFromRelHumSi(tDryBulb: Measured, relHum: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_wet_bulb_from_rel_hum_si_u(tDryBulb.c, relHum.c, pressure.c, &o0), "t_wet_bulb_from_rel_hum_si_u")
    return MeasuredResult(o0)
}

/// tWetBulbFromRelHumSi
/// C function: `rm_psychro_t_wet_bulb_from_rel_hum_si_propagate`.
public func tWetBulbFromRelHumSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_wet_bulb_from_rel_hum_si_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_wet_bulb_from_rel_hum_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_wet_bulb_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (t_wet_bulb).
/// C function: `rm_psychro_t_wet_bulb_from_rel_hum_si_f32_u`.
public func tWetBulbFromRelHumSi(tDryBulb: MeasuredFloat, relHum: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_wet_bulb_from_rel_hum_si_f32_u(tDryBulb.c, relHum.c, pressure.c, &o0), "t_wet_bulb_from_rel_hum_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// tWetBulbFromRelHumSi
/// C function: `rm_psychro_t_wet_bulb_from_rel_hum_si_f32_propagate`.
public func tWetBulbFromRelHumSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_wet_bulb_from_rel_hum_si_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_wet_bulb_from_rel_hum_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_wet_bulb_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (t_wet_bulb).
/// C function: `rm_psychro_t_wet_bulb_from_rel_hum_ip_u`.
public func tWetBulbFromRelHumIp(tDryBulb: Measured, relHum: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_wet_bulb_from_rel_hum_ip_u(tDryBulb.c, relHum.c, pressure.c, &o0), "t_wet_bulb_from_rel_hum_ip_u")
    return MeasuredResult(o0)
}

/// tWetBulbFromRelHumIp
/// C function: `rm_psychro_t_wet_bulb_from_rel_hum_ip_propagate`.
public func tWetBulbFromRelHumIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_wet_bulb_from_rel_hum_ip_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_wet_bulb_from_rel_hum_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_wet_bulb_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (t_wet_bulb).
/// C function: `rm_psychro_t_wet_bulb_from_rel_hum_ip_f32_u`.
public func tWetBulbFromRelHumIp(tDryBulb: MeasuredFloat, relHum: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_wet_bulb_from_rel_hum_ip_f32_u(tDryBulb.c, relHum.c, pressure.c, &o0), "t_wet_bulb_from_rel_hum_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// tWetBulbFromRelHumIp
/// C function: `rm_psychro_t_wet_bulb_from_rel_hum_ip_f32_propagate`.
public func tWetBulbFromRelHumIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_wet_bulb_from_rel_hum_ip_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_wet_bulb_from_rel_hum_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_wet_bulb_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 1 outputs (t_wet_bulb).
/// C function: `rm_psychro_t_wet_bulb_from_t_dew_point_si_u`.
public func tWetBulbFromTDewPointSi(tDryBulb: Measured, tDewPoint: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_wet_bulb_from_t_dew_point_si_u(tDryBulb.c, tDewPoint.c, pressure.c, &o0), "t_wet_bulb_from_t_dew_point_si_u")
    return MeasuredResult(o0)
}

/// tWetBulbFromTDewPointSi
/// C function: `rm_psychro_t_wet_bulb_from_t_dew_point_si_propagate`.
public func tWetBulbFromTDewPointSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_wet_bulb_from_t_dew_point_si_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_wet_bulb_from_t_dew_point_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_wet_bulb_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 1 outputs (t_wet_bulb).
/// C function: `rm_psychro_t_wet_bulb_from_t_dew_point_si_f32_u`.
public func tWetBulbFromTDewPointSi(tDryBulb: MeasuredFloat, tDewPoint: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_wet_bulb_from_t_dew_point_si_f32_u(tDryBulb.c, tDewPoint.c, pressure.c, &o0), "t_wet_bulb_from_t_dew_point_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// tWetBulbFromTDewPointSi
/// C function: `rm_psychro_t_wet_bulb_from_t_dew_point_si_f32_propagate`.
public func tWetBulbFromTDewPointSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_wet_bulb_from_t_dew_point_si_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_wet_bulb_from_t_dew_point_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_wet_bulb_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 1 outputs (t_wet_bulb).
/// C function: `rm_psychro_t_wet_bulb_from_t_dew_point_ip_u`.
public func tWetBulbFromTDewPointIp(tDryBulb: Measured, tDewPoint: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_t_wet_bulb_from_t_dew_point_ip_u(tDryBulb.c, tDewPoint.c, pressure.c, &o0), "t_wet_bulb_from_t_dew_point_ip_u")
    return MeasuredResult(o0)
}

/// tWetBulbFromTDewPointIp
/// C function: `rm_psychro_t_wet_bulb_from_t_dew_point_ip_propagate`.
public func tWetBulbFromTDewPointIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "t_wet_bulb_from_t_dew_point_ip_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_wet_bulb_from_t_dew_point_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// t_wet_bulb_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 1 outputs (t_wet_bulb).
/// C function: `rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32_u`.
public func tWetBulbFromTDewPointIp(tDryBulb: MeasuredFloat, tDewPoint: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32_u(tDryBulb.c, tDewPoint.c, pressure.c, &o0), "t_wet_bulb_from_t_dew_point_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// tWetBulbFromTDewPointIp
/// C function: `rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32_propagate`.
public func tWetBulbFromTDewPointIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "t_wet_bulb_from_t_dew_point_ip_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// vap_pres_from_hum_ratio: 2 inputs (hum_ratio, pressure); 1 outputs (vap_pres).
/// C function: `rm_psychro_vap_pres_from_hum_ratio_si_u`.
public func vapPresFromHumRatioSi(humRatio: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_vap_pres_from_hum_ratio_si_u(humRatio.c, pressure.c, &o0), "vap_pres_from_hum_ratio_si_u")
    return MeasuredResult(o0)
}

/// vapPresFromHumRatioSi
/// C function: `rm_psychro_vap_pres_from_hum_ratio_si_propagate`.
public func vapPresFromHumRatioSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "vap_pres_from_hum_ratio_si_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_vap_pres_from_hum_ratio_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// vap_pres_from_hum_ratio: 2 inputs (hum_ratio, pressure); 1 outputs (vap_pres).
/// C function: `rm_psychro_vap_pres_from_hum_ratio_si_f32_u`.
public func vapPresFromHumRatioSi(humRatio: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_vap_pres_from_hum_ratio_si_f32_u(humRatio.c, pressure.c, &o0), "vap_pres_from_hum_ratio_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// vapPresFromHumRatioSi
/// C function: `rm_psychro_vap_pres_from_hum_ratio_si_f32_propagate`.
public func vapPresFromHumRatioSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "vap_pres_from_hum_ratio_si_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_vap_pres_from_hum_ratio_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// vap_pres_from_hum_ratio: 2 inputs (hum_ratio, pressure); 1 outputs (vap_pres).
/// C function: `rm_psychro_vap_pres_from_hum_ratio_ip_u`.
public func vapPresFromHumRatioIp(humRatio: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_vap_pres_from_hum_ratio_ip_u(humRatio.c, pressure.c, &o0), "vap_pres_from_hum_ratio_ip_u")
    return MeasuredResult(o0)
}

/// vapPresFromHumRatioIp
/// C function: `rm_psychro_vap_pres_from_hum_ratio_ip_propagate`.
public func vapPresFromHumRatioIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "vap_pres_from_hum_ratio_ip_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_vap_pres_from_hum_ratio_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// vap_pres_from_hum_ratio: 2 inputs (hum_ratio, pressure); 1 outputs (vap_pres).
/// C function: `rm_psychro_vap_pres_from_hum_ratio_ip_f32_u`.
public func vapPresFromHumRatioIp(humRatio: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_vap_pres_from_hum_ratio_ip_f32_u(humRatio.c, pressure.c, &o0), "vap_pres_from_hum_ratio_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// vapPresFromHumRatioIp
/// C function: `rm_psychro_vap_pres_from_hum_ratio_ip_f32_propagate`.
public func vapPresFromHumRatioIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "vap_pres_from_hum_ratio_ip_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_vap_pres_from_hum_ratio_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// vap_pres_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (vap_pres).
/// C function: `rm_psychro_vap_pres_from_rel_hum_si_u`.
public func vapPresFromRelHumSi(tDryBulb: Measured, relHum: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_vap_pres_from_rel_hum_si_u(tDryBulb.c, relHum.c, &o0), "vap_pres_from_rel_hum_si_u")
    return MeasuredResult(o0)
}

/// vapPresFromRelHumSi
/// C function: `rm_psychro_vap_pres_from_rel_hum_si_propagate`.
public func vapPresFromRelHumSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "vap_pres_from_rel_hum_si_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_vap_pres_from_rel_hum_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// vap_pres_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (vap_pres).
/// C function: `rm_psychro_vap_pres_from_rel_hum_si_f32_u`.
public func vapPresFromRelHumSi(tDryBulb: MeasuredFloat, relHum: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_vap_pres_from_rel_hum_si_f32_u(tDryBulb.c, relHum.c, &o0), "vap_pres_from_rel_hum_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// vapPresFromRelHumSi
/// C function: `rm_psychro_vap_pres_from_rel_hum_si_f32_propagate`.
public func vapPresFromRelHumSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "vap_pres_from_rel_hum_si_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_vap_pres_from_rel_hum_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// vap_pres_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (vap_pres).
/// C function: `rm_psychro_vap_pres_from_rel_hum_ip_u`.
public func vapPresFromRelHumIp(tDryBulb: Measured, relHum: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_vap_pres_from_rel_hum_ip_u(tDryBulb.c, relHum.c, &o0), "vap_pres_from_rel_hum_ip_u")
    return MeasuredResult(o0)
}

/// vapPresFromRelHumIp
/// C function: `rm_psychro_vap_pres_from_rel_hum_ip_propagate`.
public func vapPresFromRelHumIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "vap_pres_from_rel_hum_ip_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_vap_pres_from_rel_hum_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// vap_pres_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (vap_pres).
/// C function: `rm_psychro_vap_pres_from_rel_hum_ip_f32_u`.
public func vapPresFromRelHumIp(tDryBulb: MeasuredFloat, relHum: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_vap_pres_from_rel_hum_ip_f32_u(tDryBulb.c, relHum.c, &o0), "vap_pres_from_rel_hum_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// vapPresFromRelHumIp
/// C function: `rm_psychro_vap_pres_from_rel_hum_ip_f32_propagate`.
public func vapPresFromRelHumIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "vap_pres_from_rel_hum_ip_f32_propagate", inputs: 2, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_vap_pres_from_rel_hum_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// vap_pres_from_t_dew_point: 1 inputs (t_dew_point); 1 outputs (vap_pres).
/// C function: `rm_psychro_vap_pres_from_t_dew_point_si_u`.
public func vapPresFromTDewPointSi(tDewPoint: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_vap_pres_from_t_dew_point_si_u(tDewPoint.c, &o0), "vap_pres_from_t_dew_point_si_u")
    return MeasuredResult(o0)
}

/// vapPresFromTDewPointSi
/// C function: `rm_psychro_vap_pres_from_t_dew_point_si_propagate`.
public func vapPresFromTDewPointSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "vap_pres_from_t_dew_point_si_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_vap_pres_from_t_dew_point_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// vap_pres_from_t_dew_point: 1 inputs (t_dew_point); 1 outputs (vap_pres).
/// C function: `rm_psychro_vap_pres_from_t_dew_point_si_f32_u`.
public func vapPresFromTDewPointSi(tDewPoint: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_vap_pres_from_t_dew_point_si_f32_u(tDewPoint.c, &o0), "vap_pres_from_t_dew_point_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// vapPresFromTDewPointSi
/// C function: `rm_psychro_vap_pres_from_t_dew_point_si_f32_propagate`.
public func vapPresFromTDewPointSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "vap_pres_from_t_dew_point_si_f32_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_vap_pres_from_t_dew_point_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// vap_pres_from_t_dew_point: 1 inputs (t_dew_point); 1 outputs (vap_pres).
/// C function: `rm_psychro_vap_pres_from_t_dew_point_ip_u`.
public func vapPresFromTDewPointIp(tDewPoint: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_vap_pres_from_t_dew_point_ip_u(tDewPoint.c, &o0), "vap_pres_from_t_dew_point_ip_u")
    return MeasuredResult(o0)
}

/// vapPresFromTDewPointIp
/// C function: `rm_psychro_vap_pres_from_t_dew_point_ip_propagate`.
public func vapPresFromTDewPointIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "vap_pres_from_t_dew_point_ip_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_vap_pres_from_t_dew_point_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// vap_pres_from_t_dew_point: 1 inputs (t_dew_point); 1 outputs (vap_pres).
/// C function: `rm_psychro_vap_pres_from_t_dew_point_ip_f32_u`.
public func vapPresFromTDewPointIp(tDewPoint: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_vap_pres_from_t_dew_point_ip_f32_u(tDewPoint.c, &o0), "vap_pres_from_t_dew_point_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// vapPresFromTDewPointIp
/// C function: `rm_psychro_vap_pres_from_t_dew_point_ip_f32_propagate`.
public func vapPresFromTDewPointIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "vap_pres_from_t_dew_point_ip_f32_propagate", inputs: 1, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_vap_pres_from_t_dew_point_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// vapor_pressure_deficit: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (vapor_pressure_deficit).
/// C function: `rm_psychro_vapor_pressure_deficit_si_u`.
public func vaporPressureDeficitSi(tDryBulb: Measured, humRatio: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_vapor_pressure_deficit_si_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "vapor_pressure_deficit_si_u")
    return MeasuredResult(o0)
}

/// vaporPressureDeficitSi
/// C function: `rm_psychro_vapor_pressure_deficit_si_propagate`.
public func vaporPressureDeficitSiPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "vapor_pressure_deficit_si_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_vapor_pressure_deficit_si_propagate(v, s, c, ov, os, on, og)
    }
}

/// vapor_pressure_deficit: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (vapor_pressure_deficit).
/// C function: `rm_psychro_vapor_pressure_deficit_si_f32_u`.
public func vaporPressureDeficitSi(tDryBulb: MeasuredFloat, humRatio: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_vapor_pressure_deficit_si_f32_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "vapor_pressure_deficit_si_f32_u")
    return MeasuredResultFloat(o0)
}

/// vaporPressureDeficitSi
/// C function: `rm_psychro_vapor_pressure_deficit_si_f32_propagate`.
public func vaporPressureDeficitSiPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "vapor_pressure_deficit_si_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_vapor_pressure_deficit_si_f32_propagate(v, s, c, ov, os, on, og)
    }
}

/// vapor_pressure_deficit: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (vapor_pressure_deficit).
/// C function: `rm_psychro_vapor_pressure_deficit_ip_u`.
public func vaporPressureDeficitIp(tDryBulb: Measured, humRatio: Measured, pressure: Measured) throws -> MeasuredResult {
    var o0 = rm_measured_out()
    try check(rm_psychro_vapor_pressure_deficit_ip_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "vapor_pressure_deficit_ip_u")
    return MeasuredResult(o0)
}

/// vaporPressureDeficitIp
/// C function: `rm_psychro_vapor_pressure_deficit_ip_propagate`.
public func vaporPressureDeficitIpPropagate(value: [Double], stdDev: [Double], correlation: [Double]? = nil) throws -> PropagateResult<Double> {
    try runPropagate(function: "vapor_pressure_deficit_ip_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_vapor_pressure_deficit_ip_propagate(v, s, c, ov, os, on, og)
    }
}

/// vapor_pressure_deficit: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (vapor_pressure_deficit).
/// C function: `rm_psychro_vapor_pressure_deficit_ip_f32_u`.
public func vaporPressureDeficitIp(tDryBulb: MeasuredFloat, humRatio: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
    var o0 = rm_measured_out_f32()
    try check(rm_psychro_vapor_pressure_deficit_ip_f32_u(tDryBulb.c, humRatio.c, pressure.c, &o0), "vapor_pressure_deficit_ip_f32_u")
    return MeasuredResultFloat(o0)
}

/// vaporPressureDeficitIp
/// C function: `rm_psychro_vapor_pressure_deficit_ip_f32_propagate`.
public func vaporPressureDeficitIpPropagate(value: [Float], stdDev: [Float], correlation: [Float]? = nil) throws -> PropagateResult<Float> {
    try runPropagate(function: "vapor_pressure_deficit_ip_f32_propagate", inputs: 3, outputs: 1,
                     value: value, stdDev: stdDev, correlation: correlation) { v, s, c, ov, os, on, og in
        rm_psychro_vapor_pressure_deficit_ip_f32_propagate(v, s, c, ov, os, on, og)
    }
}
