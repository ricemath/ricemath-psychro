// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
import CRiceMathPsychro

/// Whole state of moist air; kind is RM_PSYCHRO_AIR_INPUT_*, second is a fraction
/// C function: `rm_psychro_air_state_si`.
public func airStateSi(tDryBulb: Double, kind: Int32, second: Double, pressure: Double) throws -> AirState {
    var o0 = rm_psychro_air_state()
    try check(rm_psychro_air_state_si(tDryBulb, kind, second, pressure, &o0), "air_state_si")
    return AirState(o0)
}
