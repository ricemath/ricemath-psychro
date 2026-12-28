// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
import CRiceMathPsychro

/// The result struct `MixResult` of the C library.
public struct MixResult: Sendable, Equatable {
    public let dryAirFlow: Double
    public let tDryBulb: Double
    public let humRatio: Double
    public let enthalpy: Double
    public let relHum: Double
    public let fog: Int32
    init(_ c: rm_psychro_mix_result) {
        dryAirFlow = c.dry_air_flow
        tDryBulb = c.t_dry_bulb
        humRatio = c.hum_ratio
        enthalpy = c.enthalpy
        relHum = c.rel_hum
        fog = c.fog
    }
}

/// The result struct `ProcessState` of the C library.
public struct ProcessState: Sendable, Equatable {
    public let tDryBulb: Double
    public let humRatio: Double
    public let enthalpy: Double
    public let relHum: Double
    init(_ c: rm_psychro_process_state) {
        tDryBulb = c.t_dry_bulb
        humRatio = c.hum_ratio
        enthalpy = c.enthalpy
        relHum = c.rel_hum
    }
}

/// The result struct `CoilLoads` of the C library.
public struct CoilLoads: Sendable, Equatable {
    public let condensateFlow: Double
    public let total: Double
    public let sensible: Double
    public let latent: Double
    public let sensibleHeatRatio: Double
    init(_ c: rm_psychro_coil_loads) {
        condensateFlow = c.condensate_flow
        total = c.total
        sensible = c.sensible
        latent = c.latent
        sensibleHeatRatio = c.sensible_heat_ratio
    }
}

/// The result struct `MixResultU` of the C library.
public struct MixResultU: Sendable, Equatable {
    public let dryAirFlow: MeasuredResult
    public let tDryBulb: MeasuredResult
    public let humRatio: MeasuredResult
    public let enthalpy: MeasuredResult
    public let relHum: MeasuredResult
    public let fog: Int32
    init(_ c: rm_psychro_mix_result_u) {
        dryAirFlow = MeasuredResult(c.dry_air_flow)
        tDryBulb = MeasuredResult(c.t_dry_bulb)
        humRatio = MeasuredResult(c.hum_ratio)
        enthalpy = MeasuredResult(c.enthalpy)
        relHum = MeasuredResult(c.rel_hum)
        fog = c.fog
    }
}

/// The result struct `CoilLoadsU` of the C library.
public struct CoilLoadsU: Sendable, Equatable {
    public let condensateFlow: MeasuredResult
    public let total: MeasuredResult
    public let sensible: MeasuredResult
    public let latent: MeasuredResult
    public let sensibleHeatRatio: MeasuredResult
    init(_ c: rm_psychro_coil_loads_u) {
        condensateFlow = MeasuredResult(c.condensate_flow)
        total = MeasuredResult(c.total)
        sensible = MeasuredResult(c.sensible)
        latent = MeasuredResult(c.latent)
        sensibleHeatRatio = MeasuredResult(c.sensible_heat_ratio)
    }
}

/// The result struct `AirState` of the C library.
public struct AirState: Sendable, Equatable {
    public let tDryBulb: Double
    public let pressure: Double
    public let relHum: Double
    public let humRatio: Double
    public let specificHum: Double
    public let tWetBulb: Double
    public let tDewPoint: Double
    public let vapPres: Double
    public let vaporPressureDeficit: Double
    public let enthalpy: Double
    public let volume: Double
    public let density: Double
    public let degreeOfSaturation: Double
    init(_ c: rm_psychro_air_state) {
        tDryBulb = c.t_dry_bulb
        pressure = c.pressure
        relHum = c.rel_hum
        humRatio = c.hum_ratio
        specificHum = c.specific_hum
        tWetBulb = c.t_wet_bulb
        tDewPoint = c.t_dew_point
        vapPres = c.vap_pres
        vaporPressureDeficit = c.vapor_pressure_deficit
        enthalpy = c.enthalpy
        volume = c.volume
        density = c.density
        degreeOfSaturation = c.degree_of_saturation
    }
}
