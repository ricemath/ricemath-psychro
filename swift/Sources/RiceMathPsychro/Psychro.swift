// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
import CRiceMathPsychro

/// The outputs of `calcFromRelHumSi`.
public struct CalcFromRelHumSiResult: Sendable, Equatable {
    public let humRatio: Double
    public let tWetBulb: Double
    public let tDewPoint: Double
    public let vapPres: Double
    public let moistAirEnthalpy: Double
    public let moistAirVolume: Double
    public let degreeOfSaturation: Double
}

/// All main properties from dry-bulb temperature, relative humidity and pressure.
/// C function: `rm_psychro_calc_from_rel_hum_si`.
public func calcFromRelHumSi(tDryBulb: Double, relHum: Double, pressure: Double) throws -> CalcFromRelHumSiResult {
    var o0 = Double()
    var o1 = Double()
    var o2 = Double()
    var o3 = Double()
    var o4 = Double()
    var o5 = Double()
    var o6 = Double()
    try check(rm_psychro_calc_from_rel_hum_si(tDryBulb, relHum, pressure, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_rel_hum_si")
    return CalcFromRelHumSiResult(humRatio: o0, tWetBulb: o1, tDewPoint: o2, vapPres: o3, moistAirEnthalpy: o4, moistAirVolume: o5, degreeOfSaturation: o6)
}

/// The outputs of `calcFromRelHumSi`.
public struct CalcFromRelHumSiResultFloat: Sendable, Equatable {
    public let humRatio: Float
    public let tWetBulb: Float
    public let tDewPoint: Float
    public let vapPres: Float
    public let moistAirEnthalpy: Float
    public let moistAirVolume: Float
    public let degreeOfSaturation: Float
}

/// All main properties from dry-bulb temperature, relative humidity and pressure.
/// C function: `rm_psychro_calc_from_rel_hum_si_f32`.
public func calcFromRelHumSi(tDryBulb: Float, relHum: Float, pressure: Float) throws -> CalcFromRelHumSiResultFloat {
    var o0 = Float()
    var o1 = Float()
    var o2 = Float()
    var o3 = Float()
    var o4 = Float()
    var o5 = Float()
    var o6 = Float()
    try check(rm_psychro_calc_from_rel_hum_si_f32(tDryBulb, relHum, pressure, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_rel_hum_si_f32")
    return CalcFromRelHumSiResultFloat(humRatio: o0, tWetBulb: o1, tDewPoint: o2, vapPres: o3, moistAirEnthalpy: o4, moistAirVolume: o5, degreeOfSaturation: o6)
}

/// The outputs of `calcFromRelHumIp`.
public struct CalcFromRelHumIpResult: Sendable, Equatable {
    public let humRatio: Double
    public let tWetBulb: Double
    public let tDewPoint: Double
    public let vapPres: Double
    public let moistAirEnthalpy: Double
    public let moistAirVolume: Double
    public let degreeOfSaturation: Double
}

/// All main properties from dry-bulb temperature, relative humidity and pressure.
/// C function: `rm_psychro_calc_from_rel_hum_ip`.
public func calcFromRelHumIp(tDryBulb: Double, relHum: Double, pressure: Double) throws -> CalcFromRelHumIpResult {
    var o0 = Double()
    var o1 = Double()
    var o2 = Double()
    var o3 = Double()
    var o4 = Double()
    var o5 = Double()
    var o6 = Double()
    try check(rm_psychro_calc_from_rel_hum_ip(tDryBulb, relHum, pressure, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_rel_hum_ip")
    return CalcFromRelHumIpResult(humRatio: o0, tWetBulb: o1, tDewPoint: o2, vapPres: o3, moistAirEnthalpy: o4, moistAirVolume: o5, degreeOfSaturation: o6)
}

/// The outputs of `calcFromRelHumIp`.
public struct CalcFromRelHumIpResultFloat: Sendable, Equatable {
    public let humRatio: Float
    public let tWetBulb: Float
    public let tDewPoint: Float
    public let vapPres: Float
    public let moistAirEnthalpy: Float
    public let moistAirVolume: Float
    public let degreeOfSaturation: Float
}

/// All main properties from dry-bulb temperature, relative humidity and pressure.
/// C function: `rm_psychro_calc_from_rel_hum_ip_f32`.
public func calcFromRelHumIp(tDryBulb: Float, relHum: Float, pressure: Float) throws -> CalcFromRelHumIpResultFloat {
    var o0 = Float()
    var o1 = Float()
    var o2 = Float()
    var o3 = Float()
    var o4 = Float()
    var o5 = Float()
    var o6 = Float()
    try check(rm_psychro_calc_from_rel_hum_ip_f32(tDryBulb, relHum, pressure, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_rel_hum_ip_f32")
    return CalcFromRelHumIpResultFloat(humRatio: o0, tWetBulb: o1, tDewPoint: o2, vapPres: o3, moistAirEnthalpy: o4, moistAirVolume: o5, degreeOfSaturation: o6)
}

/// The outputs of `calcFromTDewPointSi`.
public struct CalcFromTDewPointSiResult: Sendable, Equatable {
    public let humRatio: Double
    public let tWetBulb: Double
    public let relHum: Double
    public let vapPres: Double
    public let moistAirEnthalpy: Double
    public let moistAirVolume: Double
    public let degreeOfSaturation: Double
}

/// All main properties from dry-bulb temperature, dew-point temperature and pressure.
/// C function: `rm_psychro_calc_from_t_dew_point_si`.
public func calcFromTDewPointSi(tDryBulb: Double, tDewPoint: Double, pressure: Double) throws -> CalcFromTDewPointSiResult {
    var o0 = Double()
    var o1 = Double()
    var o2 = Double()
    var o3 = Double()
    var o4 = Double()
    var o5 = Double()
    var o6 = Double()
    try check(rm_psychro_calc_from_t_dew_point_si(tDryBulb, tDewPoint, pressure, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_t_dew_point_si")
    return CalcFromTDewPointSiResult(humRatio: o0, tWetBulb: o1, relHum: o2, vapPres: o3, moistAirEnthalpy: o4, moistAirVolume: o5, degreeOfSaturation: o6)
}

/// The outputs of `calcFromTDewPointSi`.
public struct CalcFromTDewPointSiResultFloat: Sendable, Equatable {
    public let humRatio: Float
    public let tWetBulb: Float
    public let relHum: Float
    public let vapPres: Float
    public let moistAirEnthalpy: Float
    public let moistAirVolume: Float
    public let degreeOfSaturation: Float
}

/// All main properties from dry-bulb temperature, dew-point temperature and pressure.
/// C function: `rm_psychro_calc_from_t_dew_point_si_f32`.
public func calcFromTDewPointSi(tDryBulb: Float, tDewPoint: Float, pressure: Float) throws -> CalcFromTDewPointSiResultFloat {
    var o0 = Float()
    var o1 = Float()
    var o2 = Float()
    var o3 = Float()
    var o4 = Float()
    var o5 = Float()
    var o6 = Float()
    try check(rm_psychro_calc_from_t_dew_point_si_f32(tDryBulb, tDewPoint, pressure, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_t_dew_point_si_f32")
    return CalcFromTDewPointSiResultFloat(humRatio: o0, tWetBulb: o1, relHum: o2, vapPres: o3, moistAirEnthalpy: o4, moistAirVolume: o5, degreeOfSaturation: o6)
}

/// The outputs of `calcFromTDewPointIp`.
public struct CalcFromTDewPointIpResult: Sendable, Equatable {
    public let humRatio: Double
    public let tWetBulb: Double
    public let relHum: Double
    public let vapPres: Double
    public let moistAirEnthalpy: Double
    public let moistAirVolume: Double
    public let degreeOfSaturation: Double
}

/// All main properties from dry-bulb temperature, dew-point temperature and pressure.
/// C function: `rm_psychro_calc_from_t_dew_point_ip`.
public func calcFromTDewPointIp(tDryBulb: Double, tDewPoint: Double, pressure: Double) throws -> CalcFromTDewPointIpResult {
    var o0 = Double()
    var o1 = Double()
    var o2 = Double()
    var o3 = Double()
    var o4 = Double()
    var o5 = Double()
    var o6 = Double()
    try check(rm_psychro_calc_from_t_dew_point_ip(tDryBulb, tDewPoint, pressure, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_t_dew_point_ip")
    return CalcFromTDewPointIpResult(humRatio: o0, tWetBulb: o1, relHum: o2, vapPres: o3, moistAirEnthalpy: o4, moistAirVolume: o5, degreeOfSaturation: o6)
}

/// The outputs of `calcFromTDewPointIp`.
public struct CalcFromTDewPointIpResultFloat: Sendable, Equatable {
    public let humRatio: Float
    public let tWetBulb: Float
    public let relHum: Float
    public let vapPres: Float
    public let moistAirEnthalpy: Float
    public let moistAirVolume: Float
    public let degreeOfSaturation: Float
}

/// All main properties from dry-bulb temperature, dew-point temperature and pressure.
/// C function: `rm_psychro_calc_from_t_dew_point_ip_f32`.
public func calcFromTDewPointIp(tDryBulb: Float, tDewPoint: Float, pressure: Float) throws -> CalcFromTDewPointIpResultFloat {
    var o0 = Float()
    var o1 = Float()
    var o2 = Float()
    var o3 = Float()
    var o4 = Float()
    var o5 = Float()
    var o6 = Float()
    try check(rm_psychro_calc_from_t_dew_point_ip_f32(tDryBulb, tDewPoint, pressure, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_t_dew_point_ip_f32")
    return CalcFromTDewPointIpResultFloat(humRatio: o0, tWetBulb: o1, relHum: o2, vapPres: o3, moistAirEnthalpy: o4, moistAirVolume: o5, degreeOfSaturation: o6)
}

/// The outputs of `calcFromTWetBulbSi`.
public struct CalcFromTWetBulbSiResult: Sendable, Equatable {
    public let humRatio: Double
    public let tDewPoint: Double
    public let relHum: Double
    public let vapPres: Double
    public let moistAirEnthalpy: Double
    public let moistAirVolume: Double
    public let degreeOfSaturation: Double
}

/// All main properties from dry-bulb temperature, wet-bulb temperature and pressure.
/// C function: `rm_psychro_calc_from_t_wet_bulb_si`.
public func calcFromTWetBulbSi(tDryBulb: Double, tWetBulb: Double, pressure: Double) throws -> CalcFromTWetBulbSiResult {
    var o0 = Double()
    var o1 = Double()
    var o2 = Double()
    var o3 = Double()
    var o4 = Double()
    var o5 = Double()
    var o6 = Double()
    try check(rm_psychro_calc_from_t_wet_bulb_si(tDryBulb, tWetBulb, pressure, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_t_wet_bulb_si")
    return CalcFromTWetBulbSiResult(humRatio: o0, tDewPoint: o1, relHum: o2, vapPres: o3, moistAirEnthalpy: o4, moistAirVolume: o5, degreeOfSaturation: o6)
}

/// The outputs of `calcFromTWetBulbSi`.
public struct CalcFromTWetBulbSiResultFloat: Sendable, Equatable {
    public let humRatio: Float
    public let tDewPoint: Float
    public let relHum: Float
    public let vapPres: Float
    public let moistAirEnthalpy: Float
    public let moistAirVolume: Float
    public let degreeOfSaturation: Float
}

/// All main properties from dry-bulb temperature, wet-bulb temperature and pressure.
/// C function: `rm_psychro_calc_from_t_wet_bulb_si_f32`.
public func calcFromTWetBulbSi(tDryBulb: Float, tWetBulb: Float, pressure: Float) throws -> CalcFromTWetBulbSiResultFloat {
    var o0 = Float()
    var o1 = Float()
    var o2 = Float()
    var o3 = Float()
    var o4 = Float()
    var o5 = Float()
    var o6 = Float()
    try check(rm_psychro_calc_from_t_wet_bulb_si_f32(tDryBulb, tWetBulb, pressure, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_t_wet_bulb_si_f32")
    return CalcFromTWetBulbSiResultFloat(humRatio: o0, tDewPoint: o1, relHum: o2, vapPres: o3, moistAirEnthalpy: o4, moistAirVolume: o5, degreeOfSaturation: o6)
}

/// The outputs of `calcFromTWetBulbIp`.
public struct CalcFromTWetBulbIpResult: Sendable, Equatable {
    public let humRatio: Double
    public let tDewPoint: Double
    public let relHum: Double
    public let vapPres: Double
    public let moistAirEnthalpy: Double
    public let moistAirVolume: Double
    public let degreeOfSaturation: Double
}

/// All main properties from dry-bulb temperature, wet-bulb temperature and pressure.
/// C function: `rm_psychro_calc_from_t_wet_bulb_ip`.
public func calcFromTWetBulbIp(tDryBulb: Double, tWetBulb: Double, pressure: Double) throws -> CalcFromTWetBulbIpResult {
    var o0 = Double()
    var o1 = Double()
    var o2 = Double()
    var o3 = Double()
    var o4 = Double()
    var o5 = Double()
    var o6 = Double()
    try check(rm_psychro_calc_from_t_wet_bulb_ip(tDryBulb, tWetBulb, pressure, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_t_wet_bulb_ip")
    return CalcFromTWetBulbIpResult(humRatio: o0, tDewPoint: o1, relHum: o2, vapPres: o3, moistAirEnthalpy: o4, moistAirVolume: o5, degreeOfSaturation: o6)
}

/// The outputs of `calcFromTWetBulbIp`.
public struct CalcFromTWetBulbIpResultFloat: Sendable, Equatable {
    public let humRatio: Float
    public let tDewPoint: Float
    public let relHum: Float
    public let vapPres: Float
    public let moistAirEnthalpy: Float
    public let moistAirVolume: Float
    public let degreeOfSaturation: Float
}

/// All main properties from dry-bulb temperature, wet-bulb temperature and pressure.
/// C function: `rm_psychro_calc_from_t_wet_bulb_ip_f32`.
public func calcFromTWetBulbIp(tDryBulb: Float, tWetBulb: Float, pressure: Float) throws -> CalcFromTWetBulbIpResultFloat {
    var o0 = Float()
    var o1 = Float()
    var o2 = Float()
    var o3 = Float()
    var o4 = Float()
    var o5 = Float()
    var o6 = Float()
    try check(rm_psychro_calc_from_t_wet_bulb_ip_f32(tDryBulb, tWetBulb, pressure, &o0, &o1, &o2, &o3, &o4, &o5, &o6), "calc_from_t_wet_bulb_ip_f32")
    return CalcFromTWetBulbIpResultFloat(humRatio: o0, tDewPoint: o1, relHum: o2, vapPres: o3, moistAirEnthalpy: o4, moistAirVolume: o5, degreeOfSaturation: o6)
}

/// Degree of saturation: humidity ratio over the humidity ratio of saturated air at the same temperature and pressure.
/// C function: `rm_psychro_degree_of_saturation_si`.
public func degreeOfSaturationSi(tDryBulb: Double, humRatio: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_degree_of_saturation_si(tDryBulb, humRatio, pressure, &o0), "degree_of_saturation_si")
    return o0
}

/// Degree of saturation: humidity ratio over the humidity ratio of saturated air at the same temperature and pressure.
/// C function: `rm_psychro_degree_of_saturation_si_f32`.
public func degreeOfSaturationSi(tDryBulb: Float, humRatio: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_degree_of_saturation_si_f32(tDryBulb, humRatio, pressure, &o0), "degree_of_saturation_si_f32")
    return o0
}

/// Degree of saturation: humidity ratio over the humidity ratio of saturated air at the same temperature and pressure.
/// C function: `rm_psychro_degree_of_saturation_ip`.
public func degreeOfSaturationIp(tDryBulb: Double, humRatio: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_degree_of_saturation_ip(tDryBulb, humRatio, pressure, &o0), "degree_of_saturation_ip")
    return o0
}

/// Degree of saturation: humidity ratio over the humidity ratio of saturated air at the same temperature and pressure.
/// C function: `rm_psychro_degree_of_saturation_ip_f32`.
public func degreeOfSaturationIp(tDryBulb: Float, humRatio: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_degree_of_saturation_ip_f32(tDryBulb, humRatio, pressure, &o0), "degree_of_saturation_ip_f32")
    return o0
}

/// Density of dry air from dry-bulb temperature and pressure.
/// C function: `rm_psychro_dry_air_density_si`.
public func dryAirDensitySi(tDryBulb: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_dry_air_density_si(tDryBulb, pressure, &o0), "dry_air_density_si")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_dry_air_density_si_batch`.
public func dryAirDensitySiBatch(tDryBulb: [Double], pressure: [Double]) throws -> BatchResult<Double> {
    try runBatch(function: "dry_air_density_si_batch", inputs: [tDryBulb, pressure]) { n, i, out, st in
        rm_psychro_dry_air_density_si_batch(n, i[0], i[1], out, st)
    }
}

/// Batch with statistics. Same values and status as the plain batch call; out and
/// C function: `rm_psychro_dry_air_density_si_batch_stats`.
public func dryAirDensitySiBatchStatistics(tDryBulb: [Double], pressure: [Double], options: BatchOptions = BatchOptions(), firstRow: UInt64 = 0) throws
    -> (result: BatchResult<Double>, statistics: BatchStatistics) {
    let r = try runBatchStats(function: "dry_air_density_si_batch_stats", inputs: [tDryBulb, pressure], options: options,
                              firstRow: firstRow) { n, i, out, st, row, stats in
        rm_psychro_dry_air_density_si_batch_stats(n, i[0], i[1], out, st, row, stats)
    }
    return (BatchResult(values: r.0, status: r.1), r.2 ?? BatchStatistics.empty)
}

/// Density of dry air from dry-bulb temperature and pressure.
/// C function: `rm_psychro_dry_air_density_si_f32`.
public func dryAirDensitySi(tDryBulb: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_dry_air_density_si_f32(tDryBulb, pressure, &o0), "dry_air_density_si_f32")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_dry_air_density_si_f32_batch`.
public func dryAirDensitySiBatch(tDryBulb: [Float], pressure: [Float]) throws -> BatchResult<Float> {
    try runBatch(function: "dry_air_density_si_f32_batch", inputs: [tDryBulb, pressure]) { n, i, out, st in
        rm_psychro_dry_air_density_si_f32_batch(n, i[0], i[1], out, st)
    }
}

/// Density of dry air from dry-bulb temperature and pressure.
/// C function: `rm_psychro_dry_air_density_ip`.
public func dryAirDensityIp(tDryBulb: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_dry_air_density_ip(tDryBulb, pressure, &o0), "dry_air_density_ip")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_dry_air_density_ip_batch`.
public func dryAirDensityIpBatch(tDryBulb: [Double], pressure: [Double]) throws -> BatchResult<Double> {
    try runBatch(function: "dry_air_density_ip_batch", inputs: [tDryBulb, pressure]) { n, i, out, st in
        rm_psychro_dry_air_density_ip_batch(n, i[0], i[1], out, st)
    }
}

/// Batch with statistics. Same values and status as the plain batch call; out and
/// C function: `rm_psychro_dry_air_density_ip_batch_stats`.
public func dryAirDensityIpBatchStatistics(tDryBulb: [Double], pressure: [Double], options: BatchOptions = BatchOptions(), firstRow: UInt64 = 0) throws
    -> (result: BatchResult<Double>, statistics: BatchStatistics) {
    let r = try runBatchStats(function: "dry_air_density_ip_batch_stats", inputs: [tDryBulb, pressure], options: options,
                              firstRow: firstRow) { n, i, out, st, row, stats in
        rm_psychro_dry_air_density_ip_batch_stats(n, i[0], i[1], out, st, row, stats)
    }
    return (BatchResult(values: r.0, status: r.1), r.2 ?? BatchStatistics.empty)
}

/// Density of dry air from dry-bulb temperature and pressure.
/// C function: `rm_psychro_dry_air_density_ip_f32`.
public func dryAirDensityIp(tDryBulb: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_dry_air_density_ip_f32(tDryBulb, pressure, &o0), "dry_air_density_ip_f32")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_dry_air_density_ip_f32_batch`.
public func dryAirDensityIpBatch(tDryBulb: [Float], pressure: [Float]) throws -> BatchResult<Float> {
    try runBatch(function: "dry_air_density_ip_f32_batch", inputs: [tDryBulb, pressure]) { n, i, out, st in
        rm_psychro_dry_air_density_ip_f32_batch(n, i[0], i[1], out, st)
    }
}

/// Enthalpy of dry air from dry-bulb temperature.
/// C function: `rm_psychro_dry_air_enthalpy_si`.
public func dryAirEnthalpySi(tDryBulb: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_dry_air_enthalpy_si(tDryBulb, &o0), "dry_air_enthalpy_si")
    return o0
}

/// Enthalpy of dry air from dry-bulb temperature.
/// C function: `rm_psychro_dry_air_enthalpy_si_f32`.
public func dryAirEnthalpySi(tDryBulb: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_dry_air_enthalpy_si_f32(tDryBulb, &o0), "dry_air_enthalpy_si_f32")
    return o0
}

/// Enthalpy of dry air from dry-bulb temperature.
/// C function: `rm_psychro_dry_air_enthalpy_ip`.
public func dryAirEnthalpyIp(tDryBulb: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_dry_air_enthalpy_ip(tDryBulb, &o0), "dry_air_enthalpy_ip")
    return o0
}

/// Enthalpy of dry air from dry-bulb temperature.
/// C function: `rm_psychro_dry_air_enthalpy_ip_f32`.
public func dryAirEnthalpyIp(tDryBulb: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_dry_air_enthalpy_ip_f32(tDryBulb, &o0), "dry_air_enthalpy_ip_f32")
    return o0
}

/// Specific volume of dry air from dry-bulb temperature and pressure.
/// C function: `rm_psychro_dry_air_volume_si`.
public func dryAirVolumeSi(tDryBulb: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_dry_air_volume_si(tDryBulb, pressure, &o0), "dry_air_volume_si")
    return o0
}

/// Specific volume of dry air from dry-bulb temperature and pressure.
/// C function: `rm_psychro_dry_air_volume_si_f32`.
public func dryAirVolumeSi(tDryBulb: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_dry_air_volume_si_f32(tDryBulb, pressure, &o0), "dry_air_volume_si_f32")
    return o0
}

/// Specific volume of dry air from dry-bulb temperature and pressure.
/// C function: `rm_psychro_dry_air_volume_ip`.
public func dryAirVolumeIp(tDryBulb: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_dry_air_volume_ip(tDryBulb, pressure, &o0), "dry_air_volume_ip")
    return o0
}

/// Specific volume of dry air from dry-bulb temperature and pressure.
/// C function: `rm_psychro_dry_air_volume_ip_f32`.
public func dryAirVolumeIp(tDryBulb: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_dry_air_volume_ip_f32(tDryBulb, pressure, &o0), "dry_air_volume_ip_f32")
    return o0
}

/// Humidity ratio from moist-air enthalpy and dry-bulb temperature.
/// C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si`.
public func humRatioFromEnthalpyAndTDryBulbSi(enthalpy: Double, tDryBulb: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si(enthalpy, tDryBulb, &o0), "hum_ratio_from_enthalpy_and_t_dry_bulb_si")
    return o0
}

/// Humidity ratio from moist-air enthalpy and dry-bulb temperature.
/// C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32`.
public func humRatioFromEnthalpyAndTDryBulbSi(enthalpy: Float, tDryBulb: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32(enthalpy, tDryBulb, &o0), "hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32")
    return o0
}

/// Humidity ratio from moist-air enthalpy and dry-bulb temperature.
/// C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip`.
public func humRatioFromEnthalpyAndTDryBulbIp(enthalpy: Double, tDryBulb: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip(enthalpy, tDryBulb, &o0), "hum_ratio_from_enthalpy_and_t_dry_bulb_ip")
    return o0
}

/// Humidity ratio from moist-air enthalpy and dry-bulb temperature.
/// C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32`.
public func humRatioFromEnthalpyAndTDryBulbIp(enthalpy: Float, tDryBulb: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32(enthalpy, tDryBulb, &o0), "hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32")
    return o0
}

/// Humidity ratio from dry-bulb temperature, relative humidity and pressure.
/// C function: `rm_psychro_hum_ratio_from_rel_hum_si`.
public func humRatioFromRelHumSi(tDryBulb: Double, relHum: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_hum_ratio_from_rel_hum_si(tDryBulb, relHum, pressure, &o0), "hum_ratio_from_rel_hum_si")
    return o0
}

/// Humidity ratio from dry-bulb temperature, relative humidity and pressure.
/// C function: `rm_psychro_hum_ratio_from_rel_hum_si_f32`.
public func humRatioFromRelHumSi(tDryBulb: Float, relHum: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_hum_ratio_from_rel_hum_si_f32(tDryBulb, relHum, pressure, &o0), "hum_ratio_from_rel_hum_si_f32")
    return o0
}

/// Humidity ratio from dry-bulb temperature, relative humidity and pressure.
/// C function: `rm_psychro_hum_ratio_from_rel_hum_ip`.
public func humRatioFromRelHumIp(tDryBulb: Double, relHum: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_hum_ratio_from_rel_hum_ip(tDryBulb, relHum, pressure, &o0), "hum_ratio_from_rel_hum_ip")
    return o0
}

/// Humidity ratio from dry-bulb temperature, relative humidity and pressure.
/// C function: `rm_psychro_hum_ratio_from_rel_hum_ip_f32`.
public func humRatioFromRelHumIp(tDryBulb: Float, relHum: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_hum_ratio_from_rel_hum_ip_f32(tDryBulb, relHum, pressure, &o0), "hum_ratio_from_rel_hum_ip_f32")
    return o0
}

/// Humidity ratio from specific humidity.
/// C function: `rm_psychro_hum_ratio_from_specific_hum_si`.
public func humRatioFromSpecificHumSi(specificHum: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_hum_ratio_from_specific_hum_si(specificHum, &o0), "hum_ratio_from_specific_hum_si")
    return o0
}

/// Humidity ratio from specific humidity.
/// C function: `rm_psychro_hum_ratio_from_specific_hum_si_f32`.
public func humRatioFromSpecificHumSi(specificHum: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_hum_ratio_from_specific_hum_si_f32(specificHum, &o0), "hum_ratio_from_specific_hum_si_f32")
    return o0
}

/// Humidity ratio from specific humidity.
/// C function: `rm_psychro_hum_ratio_from_specific_hum_ip`.
public func humRatioFromSpecificHumIp(specificHum: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_hum_ratio_from_specific_hum_ip(specificHum, &o0), "hum_ratio_from_specific_hum_ip")
    return o0
}

/// Humidity ratio from specific humidity.
/// C function: `rm_psychro_hum_ratio_from_specific_hum_ip_f32`.
public func humRatioFromSpecificHumIp(specificHum: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_hum_ratio_from_specific_hum_ip_f32(specificHum, &o0), "hum_ratio_from_specific_hum_ip_f32")
    return o0
}

/// Humidity ratio from dew-point temperature and pressure.
/// C function: `rm_psychro_hum_ratio_from_t_dew_point_si`.
public func humRatioFromTDewPointSi(tDewPoint: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_hum_ratio_from_t_dew_point_si(tDewPoint, pressure, &o0), "hum_ratio_from_t_dew_point_si")
    return o0
}

/// Humidity ratio from dew-point temperature and pressure.
/// C function: `rm_psychro_hum_ratio_from_t_dew_point_si_f32`.
public func humRatioFromTDewPointSi(tDewPoint: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_hum_ratio_from_t_dew_point_si_f32(tDewPoint, pressure, &o0), "hum_ratio_from_t_dew_point_si_f32")
    return o0
}

/// Humidity ratio from dew-point temperature and pressure.
/// C function: `rm_psychro_hum_ratio_from_t_dew_point_ip`.
public func humRatioFromTDewPointIp(tDewPoint: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_hum_ratio_from_t_dew_point_ip(tDewPoint, pressure, &o0), "hum_ratio_from_t_dew_point_ip")
    return o0
}

/// Humidity ratio from dew-point temperature and pressure.
/// C function: `rm_psychro_hum_ratio_from_t_dew_point_ip_f32`.
public func humRatioFromTDewPointIp(tDewPoint: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_hum_ratio_from_t_dew_point_ip_f32(tDewPoint, pressure, &o0), "hum_ratio_from_t_dew_point_ip_f32")
    return o0
}

/// Humidity ratio from dry-bulb and wet-bulb temperatures and pressure.
/// C function: `rm_psychro_hum_ratio_from_t_wet_bulb_si`.
public func humRatioFromTWetBulbSi(tDryBulb: Double, tWetBulb: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_hum_ratio_from_t_wet_bulb_si(tDryBulb, tWetBulb, pressure, &o0), "hum_ratio_from_t_wet_bulb_si")
    return o0
}

/// Humidity ratio from dry-bulb and wet-bulb temperatures and pressure.
/// C function: `rm_psychro_hum_ratio_from_t_wet_bulb_si_f32`.
public func humRatioFromTWetBulbSi(tDryBulb: Float, tWetBulb: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_hum_ratio_from_t_wet_bulb_si_f32(tDryBulb, tWetBulb, pressure, &o0), "hum_ratio_from_t_wet_bulb_si_f32")
    return o0
}

/// Humidity ratio from dry-bulb and wet-bulb temperatures and pressure.
/// C function: `rm_psychro_hum_ratio_from_t_wet_bulb_ip`.
public func humRatioFromTWetBulbIp(tDryBulb: Double, tWetBulb: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_hum_ratio_from_t_wet_bulb_ip(tDryBulb, tWetBulb, pressure, &o0), "hum_ratio_from_t_wet_bulb_ip")
    return o0
}

/// Humidity ratio from dry-bulb and wet-bulb temperatures and pressure.
/// C function: `rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32`.
public func humRatioFromTWetBulbIp(tDryBulb: Float, tWetBulb: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32(tDryBulb, tWetBulb, pressure, &o0), "hum_ratio_from_t_wet_bulb_ip_f32")
    return o0
}

/// Humidity ratio from vapour pressure and total pressure.
/// C function: `rm_psychro_hum_ratio_from_vap_pres_si`.
public func humRatioFromVapPresSi(vapPres: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_hum_ratio_from_vap_pres_si(vapPres, pressure, &o0), "hum_ratio_from_vap_pres_si")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_hum_ratio_from_vap_pres_si_batch`.
public func humRatioFromVapPresSiBatch(vapPres: [Double], pressure: [Double]) throws -> BatchResult<Double> {
    try runBatch(function: "hum_ratio_from_vap_pres_si_batch", inputs: [vapPres, pressure]) { n, i, out, st in
        rm_psychro_hum_ratio_from_vap_pres_si_batch(n, i[0], i[1], out, st)
    }
}

/// Batch with statistics. Same values and status as the plain batch call; out and
/// C function: `rm_psychro_hum_ratio_from_vap_pres_si_batch_stats`.
public func humRatioFromVapPresSiBatchStatistics(vapPres: [Double], pressure: [Double], options: BatchOptions = BatchOptions(), firstRow: UInt64 = 0) throws
    -> (result: BatchResult<Double>, statistics: BatchStatistics) {
    let r = try runBatchStats(function: "hum_ratio_from_vap_pres_si_batch_stats", inputs: [vapPres, pressure], options: options,
                              firstRow: firstRow) { n, i, out, st, row, stats in
        rm_psychro_hum_ratio_from_vap_pres_si_batch_stats(n, i[0], i[1], out, st, row, stats)
    }
    return (BatchResult(values: r.0, status: r.1), r.2 ?? BatchStatistics.empty)
}

/// Humidity ratio from vapour pressure and total pressure.
/// C function: `rm_psychro_hum_ratio_from_vap_pres_si_f32`.
public func humRatioFromVapPresSi(vapPres: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_hum_ratio_from_vap_pres_si_f32(vapPres, pressure, &o0), "hum_ratio_from_vap_pres_si_f32")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_hum_ratio_from_vap_pres_si_f32_batch`.
public func humRatioFromVapPresSiBatch(vapPres: [Float], pressure: [Float]) throws -> BatchResult<Float> {
    try runBatch(function: "hum_ratio_from_vap_pres_si_f32_batch", inputs: [vapPres, pressure]) { n, i, out, st in
        rm_psychro_hum_ratio_from_vap_pres_si_f32_batch(n, i[0], i[1], out, st)
    }
}

/// Humidity ratio from vapour pressure and total pressure.
/// C function: `rm_psychro_hum_ratio_from_vap_pres_ip`.
public func humRatioFromVapPresIp(vapPres: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_hum_ratio_from_vap_pres_ip(vapPres, pressure, &o0), "hum_ratio_from_vap_pres_ip")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_hum_ratio_from_vap_pres_ip_batch`.
public func humRatioFromVapPresIpBatch(vapPres: [Double], pressure: [Double]) throws -> BatchResult<Double> {
    try runBatch(function: "hum_ratio_from_vap_pres_ip_batch", inputs: [vapPres, pressure]) { n, i, out, st in
        rm_psychro_hum_ratio_from_vap_pres_ip_batch(n, i[0], i[1], out, st)
    }
}

/// Batch with statistics. Same values and status as the plain batch call; out and
/// C function: `rm_psychro_hum_ratio_from_vap_pres_ip_batch_stats`.
public func humRatioFromVapPresIpBatchStatistics(vapPres: [Double], pressure: [Double], options: BatchOptions = BatchOptions(), firstRow: UInt64 = 0) throws
    -> (result: BatchResult<Double>, statistics: BatchStatistics) {
    let r = try runBatchStats(function: "hum_ratio_from_vap_pres_ip_batch_stats", inputs: [vapPres, pressure], options: options,
                              firstRow: firstRow) { n, i, out, st, row, stats in
        rm_psychro_hum_ratio_from_vap_pres_ip_batch_stats(n, i[0], i[1], out, st, row, stats)
    }
    return (BatchResult(values: r.0, status: r.1), r.2 ?? BatchStatistics.empty)
}

/// Humidity ratio from vapour pressure and total pressure.
/// C function: `rm_psychro_hum_ratio_from_vap_pres_ip_f32`.
public func humRatioFromVapPresIp(vapPres: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_hum_ratio_from_vap_pres_ip_f32(vapPres, pressure, &o0), "hum_ratio_from_vap_pres_ip_f32")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_hum_ratio_from_vap_pres_ip_f32_batch`.
public func humRatioFromVapPresIpBatch(vapPres: [Float], pressure: [Float]) throws -> BatchResult<Float> {
    try runBatch(function: "hum_ratio_from_vap_pres_ip_f32_batch", inputs: [vapPres, pressure]) { n, i, out, st in
        rm_psychro_hum_ratio_from_vap_pres_ip_f32_batch(n, i[0], i[1], out, st)
    }
}

/// Density of moist air: mass of dry air plus water per volume.
/// C function: `rm_psychro_moist_air_density_si`.
public func moistAirDensitySi(tDryBulb: Double, humRatio: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_moist_air_density_si(tDryBulb, humRatio, pressure, &o0), "moist_air_density_si")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_moist_air_density_si_batch`.
public func moistAirDensitySiBatch(tDryBulb: [Double], humRatio: [Double], pressure: [Double]) throws -> BatchResult<Double> {
    try runBatch(function: "moist_air_density_si_batch", inputs: [tDryBulb, humRatio, pressure]) { n, i, out, st in
        rm_psychro_moist_air_density_si_batch(n, i[0], i[1], i[2], out, st)
    }
}

/// Batch with statistics. Same values and status as the plain batch call; out and
/// C function: `rm_psychro_moist_air_density_si_batch_stats`.
public func moistAirDensitySiBatchStatistics(tDryBulb: [Double], humRatio: [Double], pressure: [Double], options: BatchOptions = BatchOptions(), firstRow: UInt64 = 0) throws
    -> (result: BatchResult<Double>, statistics: BatchStatistics) {
    let r = try runBatchStats(function: "moist_air_density_si_batch_stats", inputs: [tDryBulb, humRatio, pressure], options: options,
                              firstRow: firstRow) { n, i, out, st, row, stats in
        rm_psychro_moist_air_density_si_batch_stats(n, i[0], i[1], i[2], out, st, row, stats)
    }
    return (BatchResult(values: r.0, status: r.1), r.2 ?? BatchStatistics.empty)
}

/// Density of moist air: mass of dry air plus water per volume.
/// C function: `rm_psychro_moist_air_density_si_f32`.
public func moistAirDensitySi(tDryBulb: Float, humRatio: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_moist_air_density_si_f32(tDryBulb, humRatio, pressure, &o0), "moist_air_density_si_f32")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_moist_air_density_si_f32_batch`.
public func moistAirDensitySiBatch(tDryBulb: [Float], humRatio: [Float], pressure: [Float]) throws -> BatchResult<Float> {
    try runBatch(function: "moist_air_density_si_f32_batch", inputs: [tDryBulb, humRatio, pressure]) { n, i, out, st in
        rm_psychro_moist_air_density_si_f32_batch(n, i[0], i[1], i[2], out, st)
    }
}

/// Density of moist air: mass of dry air plus water per volume.
/// C function: `rm_psychro_moist_air_density_ip`.
public func moistAirDensityIp(tDryBulb: Double, humRatio: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_moist_air_density_ip(tDryBulb, humRatio, pressure, &o0), "moist_air_density_ip")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_moist_air_density_ip_batch`.
public func moistAirDensityIpBatch(tDryBulb: [Double], humRatio: [Double], pressure: [Double]) throws -> BatchResult<Double> {
    try runBatch(function: "moist_air_density_ip_batch", inputs: [tDryBulb, humRatio, pressure]) { n, i, out, st in
        rm_psychro_moist_air_density_ip_batch(n, i[0], i[1], i[2], out, st)
    }
}

/// Batch with statistics. Same values and status as the plain batch call; out and
/// C function: `rm_psychro_moist_air_density_ip_batch_stats`.
public func moistAirDensityIpBatchStatistics(tDryBulb: [Double], humRatio: [Double], pressure: [Double], options: BatchOptions = BatchOptions(), firstRow: UInt64 = 0) throws
    -> (result: BatchResult<Double>, statistics: BatchStatistics) {
    let r = try runBatchStats(function: "moist_air_density_ip_batch_stats", inputs: [tDryBulb, humRatio, pressure], options: options,
                              firstRow: firstRow) { n, i, out, st, row, stats in
        rm_psychro_moist_air_density_ip_batch_stats(n, i[0], i[1], i[2], out, st, row, stats)
    }
    return (BatchResult(values: r.0, status: r.1), r.2 ?? BatchStatistics.empty)
}

/// Density of moist air: mass of dry air plus water per volume.
/// C function: `rm_psychro_moist_air_density_ip_f32`.
public func moistAirDensityIp(tDryBulb: Float, humRatio: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_moist_air_density_ip_f32(tDryBulb, humRatio, pressure, &o0), "moist_air_density_ip_f32")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_moist_air_density_ip_f32_batch`.
public func moistAirDensityIpBatch(tDryBulb: [Float], humRatio: [Float], pressure: [Float]) throws -> BatchResult<Float> {
    try runBatch(function: "moist_air_density_ip_f32_batch", inputs: [tDryBulb, humRatio, pressure]) { n, i, out, st in
        rm_psychro_moist_air_density_ip_f32_batch(n, i[0], i[1], i[2], out, st)
    }
}

/// Enthalpy of moist air per mass of dry air.
/// C function: `rm_psychro_moist_air_enthalpy_si`.
public func moistAirEnthalpySi(tDryBulb: Double, humRatio: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_moist_air_enthalpy_si(tDryBulb, humRatio, &o0), "moist_air_enthalpy_si")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_moist_air_enthalpy_si_batch`.
public func moistAirEnthalpySiBatch(tDryBulb: [Double], humRatio: [Double]) throws -> BatchResult<Double> {
    try runBatch(function: "moist_air_enthalpy_si_batch", inputs: [tDryBulb, humRatio]) { n, i, out, st in
        rm_psychro_moist_air_enthalpy_si_batch(n, i[0], i[1], out, st)
    }
}

/// Batch with statistics. Same values and status as the plain batch call; out and
/// C function: `rm_psychro_moist_air_enthalpy_si_batch_stats`.
public func moistAirEnthalpySiBatchStatistics(tDryBulb: [Double], humRatio: [Double], options: BatchOptions = BatchOptions(), firstRow: UInt64 = 0) throws
    -> (result: BatchResult<Double>, statistics: BatchStatistics) {
    let r = try runBatchStats(function: "moist_air_enthalpy_si_batch_stats", inputs: [tDryBulb, humRatio], options: options,
                              firstRow: firstRow) { n, i, out, st, row, stats in
        rm_psychro_moist_air_enthalpy_si_batch_stats(n, i[0], i[1], out, st, row, stats)
    }
    return (BatchResult(values: r.0, status: r.1), r.2 ?? BatchStatistics.empty)
}

/// Enthalpy of moist air per mass of dry air.
/// C function: `rm_psychro_moist_air_enthalpy_si_f32`.
public func moistAirEnthalpySi(tDryBulb: Float, humRatio: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_moist_air_enthalpy_si_f32(tDryBulb, humRatio, &o0), "moist_air_enthalpy_si_f32")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_moist_air_enthalpy_si_f32_batch`.
public func moistAirEnthalpySiBatch(tDryBulb: [Float], humRatio: [Float]) throws -> BatchResult<Float> {
    try runBatch(function: "moist_air_enthalpy_si_f32_batch", inputs: [tDryBulb, humRatio]) { n, i, out, st in
        rm_psychro_moist_air_enthalpy_si_f32_batch(n, i[0], i[1], out, st)
    }
}

/// Enthalpy of moist air per mass of dry air.
/// C function: `rm_psychro_moist_air_enthalpy_ip`.
public func moistAirEnthalpyIp(tDryBulb: Double, humRatio: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_moist_air_enthalpy_ip(tDryBulb, humRatio, &o0), "moist_air_enthalpy_ip")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_moist_air_enthalpy_ip_batch`.
public func moistAirEnthalpyIpBatch(tDryBulb: [Double], humRatio: [Double]) throws -> BatchResult<Double> {
    try runBatch(function: "moist_air_enthalpy_ip_batch", inputs: [tDryBulb, humRatio]) { n, i, out, st in
        rm_psychro_moist_air_enthalpy_ip_batch(n, i[0], i[1], out, st)
    }
}

/// Batch with statistics. Same values and status as the plain batch call; out and
/// C function: `rm_psychro_moist_air_enthalpy_ip_batch_stats`.
public func moistAirEnthalpyIpBatchStatistics(tDryBulb: [Double], humRatio: [Double], options: BatchOptions = BatchOptions(), firstRow: UInt64 = 0) throws
    -> (result: BatchResult<Double>, statistics: BatchStatistics) {
    let r = try runBatchStats(function: "moist_air_enthalpy_ip_batch_stats", inputs: [tDryBulb, humRatio], options: options,
                              firstRow: firstRow) { n, i, out, st, row, stats in
        rm_psychro_moist_air_enthalpy_ip_batch_stats(n, i[0], i[1], out, st, row, stats)
    }
    return (BatchResult(values: r.0, status: r.1), r.2 ?? BatchStatistics.empty)
}

/// Enthalpy of moist air per mass of dry air.
/// C function: `rm_psychro_moist_air_enthalpy_ip_f32`.
public func moistAirEnthalpyIp(tDryBulb: Float, humRatio: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_moist_air_enthalpy_ip_f32(tDryBulb, humRatio, &o0), "moist_air_enthalpy_ip_f32")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_moist_air_enthalpy_ip_f32_batch`.
public func moistAirEnthalpyIpBatch(tDryBulb: [Float], humRatio: [Float]) throws -> BatchResult<Float> {
    try runBatch(function: "moist_air_enthalpy_ip_f32_batch", inputs: [tDryBulb, humRatio]) { n, i, out, st in
        rm_psychro_moist_air_enthalpy_ip_f32_batch(n, i[0], i[1], out, st)
    }
}

/// Specific volume of moist air per mass of dry air.
/// C function: `rm_psychro_moist_air_volume_si`.
public func moistAirVolumeSi(tDryBulb: Double, humRatio: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_moist_air_volume_si(tDryBulb, humRatio, pressure, &o0), "moist_air_volume_si")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_moist_air_volume_si_batch`.
public func moistAirVolumeSiBatch(tDryBulb: [Double], humRatio: [Double], pressure: [Double]) throws -> BatchResult<Double> {
    try runBatch(function: "moist_air_volume_si_batch", inputs: [tDryBulb, humRatio, pressure]) { n, i, out, st in
        rm_psychro_moist_air_volume_si_batch(n, i[0], i[1], i[2], out, st)
    }
}

/// Batch with statistics. Same values and status as the plain batch call; out and
/// C function: `rm_psychro_moist_air_volume_si_batch_stats`.
public func moistAirVolumeSiBatchStatistics(tDryBulb: [Double], humRatio: [Double], pressure: [Double], options: BatchOptions = BatchOptions(), firstRow: UInt64 = 0) throws
    -> (result: BatchResult<Double>, statistics: BatchStatistics) {
    let r = try runBatchStats(function: "moist_air_volume_si_batch_stats", inputs: [tDryBulb, humRatio, pressure], options: options,
                              firstRow: firstRow) { n, i, out, st, row, stats in
        rm_psychro_moist_air_volume_si_batch_stats(n, i[0], i[1], i[2], out, st, row, stats)
    }
    return (BatchResult(values: r.0, status: r.1), r.2 ?? BatchStatistics.empty)
}

/// Specific volume of moist air per mass of dry air.
/// C function: `rm_psychro_moist_air_volume_si_f32`.
public func moistAirVolumeSi(tDryBulb: Float, humRatio: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_moist_air_volume_si_f32(tDryBulb, humRatio, pressure, &o0), "moist_air_volume_si_f32")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_moist_air_volume_si_f32_batch`.
public func moistAirVolumeSiBatch(tDryBulb: [Float], humRatio: [Float], pressure: [Float]) throws -> BatchResult<Float> {
    try runBatch(function: "moist_air_volume_si_f32_batch", inputs: [tDryBulb, humRatio, pressure]) { n, i, out, st in
        rm_psychro_moist_air_volume_si_f32_batch(n, i[0], i[1], i[2], out, st)
    }
}

/// Specific volume of moist air per mass of dry air.
/// C function: `rm_psychro_moist_air_volume_ip`.
public func moistAirVolumeIp(tDryBulb: Double, humRatio: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_moist_air_volume_ip(tDryBulb, humRatio, pressure, &o0), "moist_air_volume_ip")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_moist_air_volume_ip_batch`.
public func moistAirVolumeIpBatch(tDryBulb: [Double], humRatio: [Double], pressure: [Double]) throws -> BatchResult<Double> {
    try runBatch(function: "moist_air_volume_ip_batch", inputs: [tDryBulb, humRatio, pressure]) { n, i, out, st in
        rm_psychro_moist_air_volume_ip_batch(n, i[0], i[1], i[2], out, st)
    }
}

/// Batch with statistics. Same values and status as the plain batch call; out and
/// C function: `rm_psychro_moist_air_volume_ip_batch_stats`.
public func moistAirVolumeIpBatchStatistics(tDryBulb: [Double], humRatio: [Double], pressure: [Double], options: BatchOptions = BatchOptions(), firstRow: UInt64 = 0) throws
    -> (result: BatchResult<Double>, statistics: BatchStatistics) {
    let r = try runBatchStats(function: "moist_air_volume_ip_batch_stats", inputs: [tDryBulb, humRatio, pressure], options: options,
                              firstRow: firstRow) { n, i, out, st, row, stats in
        rm_psychro_moist_air_volume_ip_batch_stats(n, i[0], i[1], i[2], out, st, row, stats)
    }
    return (BatchResult(values: r.0, status: r.1), r.2 ?? BatchStatistics.empty)
}

/// Specific volume of moist air per mass of dry air.
/// C function: `rm_psychro_moist_air_volume_ip_f32`.
public func moistAirVolumeIp(tDryBulb: Float, humRatio: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_moist_air_volume_ip_f32(tDryBulb, humRatio, pressure, &o0), "moist_air_volume_ip_f32")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_moist_air_volume_ip_f32_batch`.
public func moistAirVolumeIpBatch(tDryBulb: [Float], humRatio: [Float], pressure: [Float]) throws -> BatchResult<Float> {
    try runBatch(function: "moist_air_volume_ip_f32_batch", inputs: [tDryBulb, humRatio, pressure]) { n, i, out, st in
        rm_psychro_moist_air_volume_ip_f32_batch(n, i[0], i[1], i[2], out, st)
    }
}

/// Relative humidity from dry-bulb temperature, humidity ratio and pressure.
/// C function: `rm_psychro_rel_hum_from_hum_ratio_si`.
public func relHumFromHumRatioSi(tDryBulb: Double, humRatio: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_rel_hum_from_hum_ratio_si(tDryBulb, humRatio, pressure, &o0), "rel_hum_from_hum_ratio_si")
    return o0
}

/// Relative humidity from dry-bulb temperature, humidity ratio and pressure.
/// C function: `rm_psychro_rel_hum_from_hum_ratio_si_f32`.
public func relHumFromHumRatioSi(tDryBulb: Float, humRatio: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_rel_hum_from_hum_ratio_si_f32(tDryBulb, humRatio, pressure, &o0), "rel_hum_from_hum_ratio_si_f32")
    return o0
}

/// Relative humidity from dry-bulb temperature, humidity ratio and pressure.
/// C function: `rm_psychro_rel_hum_from_hum_ratio_ip`.
public func relHumFromHumRatioIp(tDryBulb: Double, humRatio: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_rel_hum_from_hum_ratio_ip(tDryBulb, humRatio, pressure, &o0), "rel_hum_from_hum_ratio_ip")
    return o0
}

/// Relative humidity from dry-bulb temperature, humidity ratio and pressure.
/// C function: `rm_psychro_rel_hum_from_hum_ratio_ip_f32`.
public func relHumFromHumRatioIp(tDryBulb: Float, humRatio: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_rel_hum_from_hum_ratio_ip_f32(tDryBulb, humRatio, pressure, &o0), "rel_hum_from_hum_ratio_ip_f32")
    return o0
}

/// Relative humidity from dry-bulb and dew-point temperatures.
/// C function: `rm_psychro_rel_hum_from_t_dew_point_si`.
public func relHumFromTDewPointSi(tDryBulb: Double, tDewPoint: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_rel_hum_from_t_dew_point_si(tDryBulb, tDewPoint, &o0), "rel_hum_from_t_dew_point_si")
    return o0
}

/// Relative humidity from dry-bulb and dew-point temperatures.
/// C function: `rm_psychro_rel_hum_from_t_dew_point_si_f32`.
public func relHumFromTDewPointSi(tDryBulb: Float, tDewPoint: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_rel_hum_from_t_dew_point_si_f32(tDryBulb, tDewPoint, &o0), "rel_hum_from_t_dew_point_si_f32")
    return o0
}

/// Relative humidity from dry-bulb and dew-point temperatures.
/// C function: `rm_psychro_rel_hum_from_t_dew_point_ip`.
public func relHumFromTDewPointIp(tDryBulb: Double, tDewPoint: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_rel_hum_from_t_dew_point_ip(tDryBulb, tDewPoint, &o0), "rel_hum_from_t_dew_point_ip")
    return o0
}

/// Relative humidity from dry-bulb and dew-point temperatures.
/// C function: `rm_psychro_rel_hum_from_t_dew_point_ip_f32`.
public func relHumFromTDewPointIp(tDryBulb: Float, tDewPoint: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_rel_hum_from_t_dew_point_ip_f32(tDryBulb, tDewPoint, &o0), "rel_hum_from_t_dew_point_ip_f32")
    return o0
}

/// Relative humidity from dry-bulb and wet-bulb temperatures and pressure.
/// C function: `rm_psychro_rel_hum_from_t_wet_bulb_si`.
public func relHumFromTWetBulbSi(tDryBulb: Double, tWetBulb: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_rel_hum_from_t_wet_bulb_si(tDryBulb, tWetBulb, pressure, &o0), "rel_hum_from_t_wet_bulb_si")
    return o0
}

/// Relative humidity from dry-bulb and wet-bulb temperatures and pressure.
/// C function: `rm_psychro_rel_hum_from_t_wet_bulb_si_f32`.
public func relHumFromTWetBulbSi(tDryBulb: Float, tWetBulb: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_rel_hum_from_t_wet_bulb_si_f32(tDryBulb, tWetBulb, pressure, &o0), "rel_hum_from_t_wet_bulb_si_f32")
    return o0
}

/// Relative humidity from dry-bulb and wet-bulb temperatures and pressure.
/// C function: `rm_psychro_rel_hum_from_t_wet_bulb_ip`.
public func relHumFromTWetBulbIp(tDryBulb: Double, tWetBulb: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_rel_hum_from_t_wet_bulb_ip(tDryBulb, tWetBulb, pressure, &o0), "rel_hum_from_t_wet_bulb_ip")
    return o0
}

/// Relative humidity from dry-bulb and wet-bulb temperatures and pressure.
/// C function: `rm_psychro_rel_hum_from_t_wet_bulb_ip_f32`.
public func relHumFromTWetBulbIp(tDryBulb: Float, tWetBulb: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_rel_hum_from_t_wet_bulb_ip_f32(tDryBulb, tWetBulb, pressure, &o0), "rel_hum_from_t_wet_bulb_ip_f32")
    return o0
}

/// Relative humidity from dry-bulb temperature and vapour pressure.
/// C function: `rm_psychro_rel_hum_from_vap_pres_si`.
public func relHumFromVapPresSi(tDryBulb: Double, vapPres: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_rel_hum_from_vap_pres_si(tDryBulb, vapPres, &o0), "rel_hum_from_vap_pres_si")
    return o0
}

/// Relative humidity from dry-bulb temperature and vapour pressure.
/// C function: `rm_psychro_rel_hum_from_vap_pres_si_f32`.
public func relHumFromVapPresSi(tDryBulb: Float, vapPres: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_rel_hum_from_vap_pres_si_f32(tDryBulb, vapPres, &o0), "rel_hum_from_vap_pres_si_f32")
    return o0
}

/// Relative humidity from dry-bulb temperature and vapour pressure.
/// C function: `rm_psychro_rel_hum_from_vap_pres_ip`.
public func relHumFromVapPresIp(tDryBulb: Double, vapPres: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_rel_hum_from_vap_pres_ip(tDryBulb, vapPres, &o0), "rel_hum_from_vap_pres_ip")
    return o0
}

/// Relative humidity from dry-bulb temperature and vapour pressure.
/// C function: `rm_psychro_rel_hum_from_vap_pres_ip_f32`.
public func relHumFromVapPresIp(tDryBulb: Float, vapPres: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_rel_hum_from_vap_pres_ip_f32(tDryBulb, vapPres, &o0), "rel_hum_from_vap_pres_ip_f32")
    return o0
}

/// Enthalpy of saturated air from dry-bulb temperature and pressure.
/// C function: `rm_psychro_sat_air_enthalpy_si`.
public func satAirEnthalpySi(tDryBulb: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_sat_air_enthalpy_si(tDryBulb, pressure, &o0), "sat_air_enthalpy_si")
    return o0
}

/// Enthalpy of saturated air from dry-bulb temperature and pressure.
/// C function: `rm_psychro_sat_air_enthalpy_si_f32`.
public func satAirEnthalpySi(tDryBulb: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_sat_air_enthalpy_si_f32(tDryBulb, pressure, &o0), "sat_air_enthalpy_si_f32")
    return o0
}

/// Enthalpy of saturated air from dry-bulb temperature and pressure.
/// C function: `rm_psychro_sat_air_enthalpy_ip`.
public func satAirEnthalpyIp(tDryBulb: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_sat_air_enthalpy_ip(tDryBulb, pressure, &o0), "sat_air_enthalpy_ip")
    return o0
}

/// Enthalpy of saturated air from dry-bulb temperature and pressure.
/// C function: `rm_psychro_sat_air_enthalpy_ip_f32`.
public func satAirEnthalpyIp(tDryBulb: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_sat_air_enthalpy_ip_f32(tDryBulb, pressure, &o0), "sat_air_enthalpy_ip_f32")
    return o0
}

/// Humidity ratio of saturated air from dry-bulb temperature and pressure.
/// C function: `rm_psychro_sat_hum_ratio_si`.
public func satHumRatioSi(tDryBulb: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_sat_hum_ratio_si(tDryBulb, pressure, &o0), "sat_hum_ratio_si")
    return o0
}

/// Humidity ratio of saturated air from dry-bulb temperature and pressure.
/// C function: `rm_psychro_sat_hum_ratio_si_f32`.
public func satHumRatioSi(tDryBulb: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_sat_hum_ratio_si_f32(tDryBulb, pressure, &o0), "sat_hum_ratio_si_f32")
    return o0
}

/// Humidity ratio of saturated air from dry-bulb temperature and pressure.
/// C function: `rm_psychro_sat_hum_ratio_ip`.
public func satHumRatioIp(tDryBulb: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_sat_hum_ratio_ip(tDryBulb, pressure, &o0), "sat_hum_ratio_ip")
    return o0
}

/// Humidity ratio of saturated air from dry-bulb temperature and pressure.
/// C function: `rm_psychro_sat_hum_ratio_ip_f32`.
public func satHumRatioIp(tDryBulb: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_sat_hum_ratio_ip_f32(tDryBulb, pressure, &o0), "sat_hum_ratio_ip_f32")
    return o0
}

/// Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature.
/// C function: `rm_psychro_sat_vap_pres_si`.
public func satVapPresSi(tDryBulb: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_sat_vap_pres_si(tDryBulb, &o0), "sat_vap_pres_si")
    return o0
}

/// Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature.
/// C function: `rm_psychro_sat_vap_pres_si_f32`.
public func satVapPresSi(tDryBulb: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_sat_vap_pres_si_f32(tDryBulb, &o0), "sat_vap_pres_si_f32")
    return o0
}

/// Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature.
/// C function: `rm_psychro_sat_vap_pres_ip`.
public func satVapPresIp(tDryBulb: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_sat_vap_pres_ip(tDryBulb, &o0), "sat_vap_pres_ip")
    return o0
}

/// Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature.
/// C function: `rm_psychro_sat_vap_pres_ip_f32`.
public func satVapPresIp(tDryBulb: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_sat_vap_pres_ip_f32(tDryBulb, &o0), "sat_vap_pres_ip_f32")
    return o0
}

/// Sea-level pressure from station pressure, altitude and dry-bulb temperature.
/// C function: `rm_psychro_sea_level_pressure_si`.
public func seaLevelPressureSi(stationPressure: Double, altitude: Double, tDryBulb: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_sea_level_pressure_si(stationPressure, altitude, tDryBulb, &o0), "sea_level_pressure_si")
    return o0
}

/// Sea-level pressure from station pressure, altitude and dry-bulb temperature.
/// C function: `rm_psychro_sea_level_pressure_si_f32`.
public func seaLevelPressureSi(stationPressure: Float, altitude: Float, tDryBulb: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_sea_level_pressure_si_f32(stationPressure, altitude, tDryBulb, &o0), "sea_level_pressure_si_f32")
    return o0
}

/// Sea-level pressure from station pressure, altitude and dry-bulb temperature.
/// C function: `rm_psychro_sea_level_pressure_ip`.
public func seaLevelPressureIp(stationPressure: Double, altitude: Double, tDryBulb: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_sea_level_pressure_ip(stationPressure, altitude, tDryBulb, &o0), "sea_level_pressure_ip")
    return o0
}

/// Sea-level pressure from station pressure, altitude and dry-bulb temperature.
/// C function: `rm_psychro_sea_level_pressure_ip_f32`.
public func seaLevelPressureIp(stationPressure: Float, altitude: Float, tDryBulb: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_sea_level_pressure_ip_f32(stationPressure, altitude, tDryBulb, &o0), "sea_level_pressure_ip_f32")
    return o0
}

/// Specific humidity (water per mass of moist air) from humidity ratio.
/// C function: `rm_psychro_specific_hum_from_hum_ratio_si`.
public func specificHumFromHumRatioSi(humRatio: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_specific_hum_from_hum_ratio_si(humRatio, &o0), "specific_hum_from_hum_ratio_si")
    return o0
}

/// Specific humidity (water per mass of moist air) from humidity ratio.
/// C function: `rm_psychro_specific_hum_from_hum_ratio_si_f32`.
public func specificHumFromHumRatioSi(humRatio: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_specific_hum_from_hum_ratio_si_f32(humRatio, &o0), "specific_hum_from_hum_ratio_si_f32")
    return o0
}

/// Specific humidity (water per mass of moist air) from humidity ratio.
/// C function: `rm_psychro_specific_hum_from_hum_ratio_ip`.
public func specificHumFromHumRatioIp(humRatio: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_specific_hum_from_hum_ratio_ip(humRatio, &o0), "specific_hum_from_hum_ratio_ip")
    return o0
}

/// Specific humidity (water per mass of moist air) from humidity ratio.
/// C function: `rm_psychro_specific_hum_from_hum_ratio_ip_f32`.
public func specificHumFromHumRatioIp(humRatio: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_specific_hum_from_hum_ratio_ip_f32(humRatio, &o0), "specific_hum_from_hum_ratio_ip_f32")
    return o0
}

/// Pressure of the standard atmosphere at an altitude.
/// C function: `rm_psychro_standard_atm_pressure_si`.
public func standardAtmPressureSi(altitude: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_standard_atm_pressure_si(altitude, &o0), "standard_atm_pressure_si")
    return o0
}

/// Pressure of the standard atmosphere at an altitude.
/// C function: `rm_psychro_standard_atm_pressure_si_f32`.
public func standardAtmPressureSi(altitude: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_standard_atm_pressure_si_f32(altitude, &o0), "standard_atm_pressure_si_f32")
    return o0
}

/// Pressure of the standard atmosphere at an altitude.
/// C function: `rm_psychro_standard_atm_pressure_ip`.
public func standardAtmPressureIp(altitude: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_standard_atm_pressure_ip(altitude, &o0), "standard_atm_pressure_ip")
    return o0
}

/// Pressure of the standard atmosphere at an altitude.
/// C function: `rm_psychro_standard_atm_pressure_ip_f32`.
public func standardAtmPressureIp(altitude: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_standard_atm_pressure_ip_f32(altitude, &o0), "standard_atm_pressure_ip_f32")
    return o0
}

/// Temperature of the standard atmosphere at an altitude.
/// C function: `rm_psychro_standard_atm_temperature_si`.
public func standardAtmTemperatureSi(altitude: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_standard_atm_temperature_si(altitude, &o0), "standard_atm_temperature_si")
    return o0
}

/// Temperature of the standard atmosphere at an altitude.
/// C function: `rm_psychro_standard_atm_temperature_si_f32`.
public func standardAtmTemperatureSi(altitude: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_standard_atm_temperature_si_f32(altitude, &o0), "standard_atm_temperature_si_f32")
    return o0
}

/// Temperature of the standard atmosphere at an altitude.
/// C function: `rm_psychro_standard_atm_temperature_ip`.
public func standardAtmTemperatureIp(altitude: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_standard_atm_temperature_ip(altitude, &o0), "standard_atm_temperature_ip")
    return o0
}

/// Temperature of the standard atmosphere at an altitude.
/// C function: `rm_psychro_standard_atm_temperature_ip_f32`.
public func standardAtmTemperatureIp(altitude: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_standard_atm_temperature_ip_f32(altitude, &o0), "standard_atm_temperature_ip_f32")
    return o0
}

/// Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse of sea_level_pressure).
/// C function: `rm_psychro_station_pressure_si`.
public func stationPressureSi(seaLevelPressure: Double, altitude: Double, tDryBulb: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_station_pressure_si(seaLevelPressure, altitude, tDryBulb, &o0), "station_pressure_si")
    return o0
}

/// Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse of sea_level_pressure).
/// C function: `rm_psychro_station_pressure_si_f32`.
public func stationPressureSi(seaLevelPressure: Float, altitude: Float, tDryBulb: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_station_pressure_si_f32(seaLevelPressure, altitude, tDryBulb, &o0), "station_pressure_si_f32")
    return o0
}

/// Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse of sea_level_pressure).
/// C function: `rm_psychro_station_pressure_ip`.
public func stationPressureIp(seaLevelPressure: Double, altitude: Double, tDryBulb: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_station_pressure_ip(seaLevelPressure, altitude, tDryBulb, &o0), "station_pressure_ip")
    return o0
}

/// Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse of sea_level_pressure).
/// C function: `rm_psychro_station_pressure_ip_f32`.
public func stationPressureIp(seaLevelPressure: Float, altitude: Float, tDryBulb: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_station_pressure_ip_f32(seaLevelPressure, altitude, tDryBulb, &o0), "station_pressure_ip_f32")
    return o0
}

/// Convert a temperature from kelvin to degrees Celsius.
/// C function: `rm_psychro_t_celsius_from_t_kelvin_si`.
public func tCelsiusFromTKelvinSi(tKelvin: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_celsius_from_t_kelvin_si(tKelvin, &o0), "t_celsius_from_t_kelvin_si")
    return o0
}

/// Convert a temperature from kelvin to degrees Celsius.
/// C function: `rm_psychro_t_celsius_from_t_kelvin_si_f32`.
public func tCelsiusFromTKelvinSi(tKelvin: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_celsius_from_t_kelvin_si_f32(tKelvin, &o0), "t_celsius_from_t_kelvin_si_f32")
    return o0
}

/// Dew-point temperature from dry-bulb temperature, humidity ratio and pressure.
/// C function: `rm_psychro_t_dew_point_from_hum_ratio_si`.
public func tDewPointFromHumRatioSi(tDryBulb: Double, humRatio: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_dew_point_from_hum_ratio_si(tDryBulb, humRatio, pressure, &o0), "t_dew_point_from_hum_ratio_si")
    return o0
}

/// Dew-point temperature from dry-bulb temperature, humidity ratio and pressure.
/// C function: `rm_psychro_t_dew_point_from_hum_ratio_si_f32`.
public func tDewPointFromHumRatioSi(tDryBulb: Float, humRatio: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_dew_point_from_hum_ratio_si_f32(tDryBulb, humRatio, pressure, &o0), "t_dew_point_from_hum_ratio_si_f32")
    return o0
}

/// Dew-point temperature from dry-bulb temperature, humidity ratio and pressure.
/// C function: `rm_psychro_t_dew_point_from_hum_ratio_ip`.
public func tDewPointFromHumRatioIp(tDryBulb: Double, humRatio: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_dew_point_from_hum_ratio_ip(tDryBulb, humRatio, pressure, &o0), "t_dew_point_from_hum_ratio_ip")
    return o0
}

/// Dew-point temperature from dry-bulb temperature, humidity ratio and pressure.
/// C function: `rm_psychro_t_dew_point_from_hum_ratio_ip_f32`.
public func tDewPointFromHumRatioIp(tDryBulb: Float, humRatio: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_dew_point_from_hum_ratio_ip_f32(tDryBulb, humRatio, pressure, &o0), "t_dew_point_from_hum_ratio_ip_f32")
    return o0
}

/// Dew-point temperature from dry-bulb temperature and relative humidity.
/// C function: `rm_psychro_t_dew_point_from_rel_hum_si`.
public func tDewPointFromRelHumSi(tDryBulb: Double, relHum: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_dew_point_from_rel_hum_si(tDryBulb, relHum, &o0), "t_dew_point_from_rel_hum_si")
    return o0
}

/// Dew-point temperature from dry-bulb temperature and relative humidity.
/// C function: `rm_psychro_t_dew_point_from_rel_hum_si_f32`.
public func tDewPointFromRelHumSi(tDryBulb: Float, relHum: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_dew_point_from_rel_hum_si_f32(tDryBulb, relHum, &o0), "t_dew_point_from_rel_hum_si_f32")
    return o0
}

/// Dew-point temperature from dry-bulb temperature and relative humidity.
/// C function: `rm_psychro_t_dew_point_from_rel_hum_ip`.
public func tDewPointFromRelHumIp(tDryBulb: Double, relHum: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_dew_point_from_rel_hum_ip(tDryBulb, relHum, &o0), "t_dew_point_from_rel_hum_ip")
    return o0
}

/// Dew-point temperature from dry-bulb temperature and relative humidity.
/// C function: `rm_psychro_t_dew_point_from_rel_hum_ip_f32`.
public func tDewPointFromRelHumIp(tDryBulb: Float, relHum: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_dew_point_from_rel_hum_ip_f32(tDryBulb, relHum, &o0), "t_dew_point_from_rel_hum_ip_f32")
    return o0
}

/// Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure.
/// C function: `rm_psychro_t_dew_point_from_t_wet_bulb_si`.
public func tDewPointFromTWetBulbSi(tDryBulb: Double, tWetBulb: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_dew_point_from_t_wet_bulb_si(tDryBulb, tWetBulb, pressure, &o0), "t_dew_point_from_t_wet_bulb_si")
    return o0
}

/// Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure.
/// C function: `rm_psychro_t_dew_point_from_t_wet_bulb_si_f32`.
public func tDewPointFromTWetBulbSi(tDryBulb: Float, tWetBulb: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_dew_point_from_t_wet_bulb_si_f32(tDryBulb, tWetBulb, pressure, &o0), "t_dew_point_from_t_wet_bulb_si_f32")
    return o0
}

/// Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure.
/// C function: `rm_psychro_t_dew_point_from_t_wet_bulb_ip`.
public func tDewPointFromTWetBulbIp(tDryBulb: Double, tWetBulb: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_dew_point_from_t_wet_bulb_ip(tDryBulb, tWetBulb, pressure, &o0), "t_dew_point_from_t_wet_bulb_ip")
    return o0
}

/// Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure.
/// C function: `rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32`.
public func tDewPointFromTWetBulbIp(tDryBulb: Float, tWetBulb: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32(tDryBulb, tWetBulb, pressure, &o0), "t_dew_point_from_t_wet_bulb_ip_f32")
    return o0
}

/// Dew-point temperature from vapour pressure, by inverting eqn 5 and 6.
/// C function: `rm_psychro_t_dew_point_from_vap_pres_si`.
public func tDewPointFromVapPresSi(tDryBulb: Double, vapPres: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_dew_point_from_vap_pres_si(tDryBulb, vapPres, &o0), "t_dew_point_from_vap_pres_si")
    return o0
}

/// Dew-point temperature from vapour pressure, by inverting eqn 5 and 6.
/// C function: `rm_psychro_t_dew_point_from_vap_pres_si_f32`.
public func tDewPointFromVapPresSi(tDryBulb: Float, vapPres: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_dew_point_from_vap_pres_si_f32(tDryBulb, vapPres, &o0), "t_dew_point_from_vap_pres_si_f32")
    return o0
}

/// Dew-point temperature from vapour pressure, by inverting eqn 5 and 6.
/// C function: `rm_psychro_t_dew_point_from_vap_pres_ip`.
public func tDewPointFromVapPresIp(tDryBulb: Double, vapPres: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_dew_point_from_vap_pres_ip(tDryBulb, vapPres, &o0), "t_dew_point_from_vap_pres_ip")
    return o0
}

/// Dew-point temperature from vapour pressure, by inverting eqn 5 and 6.
/// C function: `rm_psychro_t_dew_point_from_vap_pres_ip_f32`.
public func tDewPointFromVapPresIp(tDryBulb: Float, vapPres: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_dew_point_from_vap_pres_ip_f32(tDryBulb, vapPres, &o0), "t_dew_point_from_vap_pres_ip_f32")
    return o0
}

/// Dry-bulb temperature from moist-air enthalpy and humidity ratio.
/// C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si`.
public func tDryBulbFromEnthalpyAndHumRatioSi(enthalpy: Double, humRatio: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si(enthalpy, humRatio, &o0), "t_dry_bulb_from_enthalpy_and_hum_ratio_si")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_batch`.
public func tDryBulbFromEnthalpyAndHumRatioSiBatch(enthalpy: [Double], humRatio: [Double]) throws -> BatchResult<Double> {
    try runBatch(function: "t_dry_bulb_from_enthalpy_and_hum_ratio_si_batch", inputs: [enthalpy, humRatio]) { n, i, out, st in
        rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_batch(n, i[0], i[1], out, st)
    }
}

/// Batch with statistics. Same values and status as the plain batch call; out and
/// C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_batch_stats`.
public func tDryBulbFromEnthalpyAndHumRatioSiBatchStatistics(enthalpy: [Double], humRatio: [Double], options: BatchOptions = BatchOptions(), firstRow: UInt64 = 0) throws
    -> (result: BatchResult<Double>, statistics: BatchStatistics) {
    let r = try runBatchStats(function: "t_dry_bulb_from_enthalpy_and_hum_ratio_si_batch_stats", inputs: [enthalpy, humRatio], options: options,
                              firstRow: firstRow) { n, i, out, st, row, stats in
        rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_batch_stats(n, i[0], i[1], out, st, row, stats)
    }
    return (BatchResult(values: r.0, status: r.1), r.2 ?? BatchStatistics.empty)
}

/// Dry-bulb temperature from moist-air enthalpy and humidity ratio.
/// C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32`.
public func tDryBulbFromEnthalpyAndHumRatioSi(enthalpy: Float, humRatio: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32(enthalpy, humRatio, &o0), "t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_batch`.
public func tDryBulbFromEnthalpyAndHumRatioSiBatch(enthalpy: [Float], humRatio: [Float]) throws -> BatchResult<Float> {
    try runBatch(function: "t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_batch", inputs: [enthalpy, humRatio]) { n, i, out, st in
        rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_batch(n, i[0], i[1], out, st)
    }
}

/// Dry-bulb temperature from moist-air enthalpy and humidity ratio.
/// C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip`.
public func tDryBulbFromEnthalpyAndHumRatioIp(enthalpy: Double, humRatio: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip(enthalpy, humRatio, &o0), "t_dry_bulb_from_enthalpy_and_hum_ratio_ip")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch`.
public func tDryBulbFromEnthalpyAndHumRatioIpBatch(enthalpy: [Double], humRatio: [Double]) throws -> BatchResult<Double> {
    try runBatch(function: "t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch", inputs: [enthalpy, humRatio]) { n, i, out, st in
        rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch(n, i[0], i[1], out, st)
    }
}

/// Batch with statistics. Same values and status as the plain batch call; out and
/// C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch_stats`.
public func tDryBulbFromEnthalpyAndHumRatioIpBatchStatistics(enthalpy: [Double], humRatio: [Double], options: BatchOptions = BatchOptions(), firstRow: UInt64 = 0) throws
    -> (result: BatchResult<Double>, statistics: BatchStatistics) {
    let r = try runBatchStats(function: "t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch_stats", inputs: [enthalpy, humRatio], options: options,
                              firstRow: firstRow) { n, i, out, st, row, stats in
        rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch_stats(n, i[0], i[1], out, st, row, stats)
    }
    return (BatchResult(values: r.0, status: r.1), r.2 ?? BatchStatistics.empty)
}

/// Dry-bulb temperature from moist-air enthalpy and humidity ratio.
/// C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32`.
public func tDryBulbFromEnthalpyAndHumRatioIp(enthalpy: Float, humRatio: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32(enthalpy, humRatio, &o0), "t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32")
    return o0
}

/// Batch: scalar units and guards apply to every lane. Status 0 means success;
/// C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_batch`.
public func tDryBulbFromEnthalpyAndHumRatioIpBatch(enthalpy: [Float], humRatio: [Float]) throws -> BatchResult<Float> {
    try runBatch(function: "t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_batch", inputs: [enthalpy, humRatio]) { n, i, out, st in
        rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_batch(n, i[0], i[1], out, st)
    }
}

/// Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure.
/// C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si`.
public func tDryBulbFromMoistAirVolumeAndHumRatioSi(volume: Double, humRatio: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si(volume, humRatio, pressure, &o0), "t_dry_bulb_from_moist_air_volume_and_hum_ratio_si")
    return o0
}

/// Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure.
/// C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32`.
public func tDryBulbFromMoistAirVolumeAndHumRatioSi(volume: Float, humRatio: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32(volume, humRatio, pressure, &o0), "t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32")
    return o0
}

/// Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure.
/// C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip`.
public func tDryBulbFromMoistAirVolumeAndHumRatioIp(volume: Double, humRatio: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip(volume, humRatio, pressure, &o0), "t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip")
    return o0
}

/// Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure.
/// C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32`.
public func tDryBulbFromMoistAirVolumeAndHumRatioIp(volume: Float, humRatio: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32(volume, humRatio, pressure, &o0), "t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32")
    return o0
}

/// Convert a temperature from degrees Rankine to degrees Fahrenheit.
/// C function: `rm_psychro_t_fahrenheit_from_t_rankine_ip`.
public func tFahrenheitFromTRankineIp(tRankine: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_fahrenheit_from_t_rankine_ip(tRankine, &o0), "t_fahrenheit_from_t_rankine_ip")
    return o0
}

/// Convert a temperature from degrees Rankine to degrees Fahrenheit.
/// C function: `rm_psychro_t_fahrenheit_from_t_rankine_ip_f32`.
public func tFahrenheitFromTRankineIp(tRankine: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_fahrenheit_from_t_rankine_ip_f32(tRankine, &o0), "t_fahrenheit_from_t_rankine_ip_f32")
    return o0
}

/// Convert a temperature from degrees Celsius to kelvin.
/// C function: `rm_psychro_t_kelvin_from_t_celsius_si`.
public func tKelvinFromTCelsiusSi(tCelsius: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_kelvin_from_t_celsius_si(tCelsius, &o0), "t_kelvin_from_t_celsius_si")
    return o0
}

/// Convert a temperature from degrees Celsius to kelvin.
/// C function: `rm_psychro_t_kelvin_from_t_celsius_si_f32`.
public func tKelvinFromTCelsiusSi(tCelsius: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_kelvin_from_t_celsius_si_f32(tCelsius, &o0), "t_kelvin_from_t_celsius_si_f32")
    return o0
}

/// Convert a temperature from degrees Fahrenheit to degrees Rankine.
/// C function: `rm_psychro_t_rankine_from_t_fahrenheit_ip`.
public func tRankineFromTFahrenheitIp(tFahrenheit: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_rankine_from_t_fahrenheit_ip(tFahrenheit, &o0), "t_rankine_from_t_fahrenheit_ip")
    return o0
}

/// Convert a temperature from degrees Fahrenheit to degrees Rankine.
/// C function: `rm_psychro_t_rankine_from_t_fahrenheit_ip_f32`.
public func tRankineFromTFahrenheitIp(tFahrenheit: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_rankine_from_t_fahrenheit_ip_f32(tFahrenheit, &o0), "t_rankine_from_t_fahrenheit_ip_f32")
    return o0
}

/// Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, by solving eqn 33 and 35.
/// C function: `rm_psychro_t_wet_bulb_from_hum_ratio_si`.
public func tWetBulbFromHumRatioSi(tDryBulb: Double, humRatio: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_wet_bulb_from_hum_ratio_si(tDryBulb, humRatio, pressure, &o0), "t_wet_bulb_from_hum_ratio_si")
    return o0
}

/// Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, by solving eqn 33 and 35.
/// C function: `rm_psychro_t_wet_bulb_from_hum_ratio_si_f32`.
public func tWetBulbFromHumRatioSi(tDryBulb: Float, humRatio: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_wet_bulb_from_hum_ratio_si_f32(tDryBulb, humRatio, pressure, &o0), "t_wet_bulb_from_hum_ratio_si_f32")
    return o0
}

/// Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, by solving eqn 33 and 35.
/// C function: `rm_psychro_t_wet_bulb_from_hum_ratio_ip`.
public func tWetBulbFromHumRatioIp(tDryBulb: Double, humRatio: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_wet_bulb_from_hum_ratio_ip(tDryBulb, humRatio, pressure, &o0), "t_wet_bulb_from_hum_ratio_ip")
    return o0
}

/// Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, by solving eqn 33 and 35.
/// C function: `rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32`.
public func tWetBulbFromHumRatioIp(tDryBulb: Float, humRatio: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32(tDryBulb, humRatio, pressure, &o0), "t_wet_bulb_from_hum_ratio_ip_f32")
    return o0
}

/// Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure.
/// C function: `rm_psychro_t_wet_bulb_from_rel_hum_si`.
public func tWetBulbFromRelHumSi(tDryBulb: Double, relHum: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_wet_bulb_from_rel_hum_si(tDryBulb, relHum, pressure, &o0), "t_wet_bulb_from_rel_hum_si")
    return o0
}

/// Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure.
/// C function: `rm_psychro_t_wet_bulb_from_rel_hum_si_f32`.
public func tWetBulbFromRelHumSi(tDryBulb: Float, relHum: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_wet_bulb_from_rel_hum_si_f32(tDryBulb, relHum, pressure, &o0), "t_wet_bulb_from_rel_hum_si_f32")
    return o0
}

/// Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure.
/// C function: `rm_psychro_t_wet_bulb_from_rel_hum_ip`.
public func tWetBulbFromRelHumIp(tDryBulb: Double, relHum: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_wet_bulb_from_rel_hum_ip(tDryBulb, relHum, pressure, &o0), "t_wet_bulb_from_rel_hum_ip")
    return o0
}

/// Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure.
/// C function: `rm_psychro_t_wet_bulb_from_rel_hum_ip_f32`.
public func tWetBulbFromRelHumIp(tDryBulb: Float, relHum: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_wet_bulb_from_rel_hum_ip_f32(tDryBulb, relHum, pressure, &o0), "t_wet_bulb_from_rel_hum_ip_f32")
    return o0
}

/// Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure.
/// C function: `rm_psychro_t_wet_bulb_from_t_dew_point_si`.
public func tWetBulbFromTDewPointSi(tDryBulb: Double, tDewPoint: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_wet_bulb_from_t_dew_point_si(tDryBulb, tDewPoint, pressure, &o0), "t_wet_bulb_from_t_dew_point_si")
    return o0
}

/// Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure.
/// C function: `rm_psychro_t_wet_bulb_from_t_dew_point_si_f32`.
public func tWetBulbFromTDewPointSi(tDryBulb: Float, tDewPoint: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_wet_bulb_from_t_dew_point_si_f32(tDryBulb, tDewPoint, pressure, &o0), "t_wet_bulb_from_t_dew_point_si_f32")
    return o0
}

/// Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure.
/// C function: `rm_psychro_t_wet_bulb_from_t_dew_point_ip`.
public func tWetBulbFromTDewPointIp(tDryBulb: Double, tDewPoint: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_t_wet_bulb_from_t_dew_point_ip(tDryBulb, tDewPoint, pressure, &o0), "t_wet_bulb_from_t_dew_point_ip")
    return o0
}

/// Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure.
/// C function: `rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32`.
public func tWetBulbFromTDewPointIp(tDryBulb: Float, tDewPoint: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32(tDryBulb, tDewPoint, pressure, &o0), "t_wet_bulb_from_t_dew_point_ip_f32")
    return o0
}

/// Vapour pressure from humidity ratio and total pressure.
/// C function: `rm_psychro_vap_pres_from_hum_ratio_si`.
public func vapPresFromHumRatioSi(humRatio: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_vap_pres_from_hum_ratio_si(humRatio, pressure, &o0), "vap_pres_from_hum_ratio_si")
    return o0
}

/// Vapour pressure from humidity ratio and total pressure.
/// C function: `rm_psychro_vap_pres_from_hum_ratio_si_f32`.
public func vapPresFromHumRatioSi(humRatio: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_vap_pres_from_hum_ratio_si_f32(humRatio, pressure, &o0), "vap_pres_from_hum_ratio_si_f32")
    return o0
}

/// Vapour pressure from humidity ratio and total pressure.
/// C function: `rm_psychro_vap_pres_from_hum_ratio_ip`.
public func vapPresFromHumRatioIp(humRatio: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_vap_pres_from_hum_ratio_ip(humRatio, pressure, &o0), "vap_pres_from_hum_ratio_ip")
    return o0
}

/// Vapour pressure from humidity ratio and total pressure.
/// C function: `rm_psychro_vap_pres_from_hum_ratio_ip_f32`.
public func vapPresFromHumRatioIp(humRatio: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_vap_pres_from_hum_ratio_ip_f32(humRatio, pressure, &o0), "vap_pres_from_hum_ratio_ip_f32")
    return o0
}

/// Partial pressure of water vapour from dry-bulb temperature and relative humidity.
/// C function: `rm_psychro_vap_pres_from_rel_hum_si`.
public func vapPresFromRelHumSi(tDryBulb: Double, relHum: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_vap_pres_from_rel_hum_si(tDryBulb, relHum, &o0), "vap_pres_from_rel_hum_si")
    return o0
}

/// Partial pressure of water vapour from dry-bulb temperature and relative humidity.
/// C function: `rm_psychro_vap_pres_from_rel_hum_si_f32`.
public func vapPresFromRelHumSi(tDryBulb: Float, relHum: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_vap_pres_from_rel_hum_si_f32(tDryBulb, relHum, &o0), "vap_pres_from_rel_hum_si_f32")
    return o0
}

/// Partial pressure of water vapour from dry-bulb temperature and relative humidity.
/// C function: `rm_psychro_vap_pres_from_rel_hum_ip`.
public func vapPresFromRelHumIp(tDryBulb: Double, relHum: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_vap_pres_from_rel_hum_ip(tDryBulb, relHum, &o0), "vap_pres_from_rel_hum_ip")
    return o0
}

/// Partial pressure of water vapour from dry-bulb temperature and relative humidity.
/// C function: `rm_psychro_vap_pres_from_rel_hum_ip_f32`.
public func vapPresFromRelHumIp(tDryBulb: Float, relHum: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_vap_pres_from_rel_hum_ip_f32(tDryBulb, relHum, &o0), "vap_pres_from_rel_hum_ip_f32")
    return o0
}

/// Vapour pressure from dew-point temperature (the saturation pressure at the dew point).
/// C function: `rm_psychro_vap_pres_from_t_dew_point_si`.
public func vapPresFromTDewPointSi(tDewPoint: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_vap_pres_from_t_dew_point_si(tDewPoint, &o0), "vap_pres_from_t_dew_point_si")
    return o0
}

/// Vapour pressure from dew-point temperature (the saturation pressure at the dew point).
/// C function: `rm_psychro_vap_pres_from_t_dew_point_si_f32`.
public func vapPresFromTDewPointSi(tDewPoint: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_vap_pres_from_t_dew_point_si_f32(tDewPoint, &o0), "vap_pres_from_t_dew_point_si_f32")
    return o0
}

/// Vapour pressure from dew-point temperature (the saturation pressure at the dew point).
/// C function: `rm_psychro_vap_pres_from_t_dew_point_ip`.
public func vapPresFromTDewPointIp(tDewPoint: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_vap_pres_from_t_dew_point_ip(tDewPoint, &o0), "vap_pres_from_t_dew_point_ip")
    return o0
}

/// Vapour pressure from dew-point temperature (the saturation pressure at the dew point).
/// C function: `rm_psychro_vap_pres_from_t_dew_point_ip_f32`.
public func vapPresFromTDewPointIp(tDewPoint: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_vap_pres_from_t_dew_point_ip_f32(tDewPoint, &o0), "vap_pres_from_t_dew_point_ip_f32")
    return o0
}

/// Vapour pressure deficit: saturation pressure minus actual vapour pressure.
/// C function: `rm_psychro_vapor_pressure_deficit_si`.
public func vaporPressureDeficitSi(tDryBulb: Double, humRatio: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_vapor_pressure_deficit_si(tDryBulb, humRatio, pressure, &o0), "vapor_pressure_deficit_si")
    return o0
}

/// Vapour pressure deficit: saturation pressure minus actual vapour pressure.
/// C function: `rm_psychro_vapor_pressure_deficit_si_f32`.
public func vaporPressureDeficitSi(tDryBulb: Float, humRatio: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_vapor_pressure_deficit_si_f32(tDryBulb, humRatio, pressure, &o0), "vapor_pressure_deficit_si_f32")
    return o0
}

/// Vapour pressure deficit: saturation pressure minus actual vapour pressure.
/// C function: `rm_psychro_vapor_pressure_deficit_ip`.
public func vaporPressureDeficitIp(tDryBulb: Double, humRatio: Double, pressure: Double) throws -> Double {
    var o0 = Double()
    try check(rm_psychro_vapor_pressure_deficit_ip(tDryBulb, humRatio, pressure, &o0), "vapor_pressure_deficit_ip")
    return o0
}

/// Vapour pressure deficit: saturation pressure minus actual vapour pressure.
/// C function: `rm_psychro_vapor_pressure_deficit_ip_f32`.
public func vaporPressureDeficitIp(tDryBulb: Float, humRatio: Float, pressure: Float) throws -> Float {
    var o0 = Float()
    try check(rm_psychro_vapor_pressure_deficit_ip_f32(tDryBulb, humRatio, pressure, &o0), "vapor_pressure_deficit_ip_f32")
    return o0
}
