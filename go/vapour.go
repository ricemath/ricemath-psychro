package psychro

import "math"

// SatVapPres ports si::sat_vap_pres / ip::sat_vap_pres: degC to Pa or degF to psi.
// Errors: NonFinite or OutOfRange on t_dry_bulb (-100..200 degC, -148..392 degF).
func (s *System) SatVapPres(tDryBulb float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", tDryBulb}); err != nil {
		return 0, err
	}
	return s.pws(tDryBulb, "t_dry_bulb")
}

// VapPresFromRelHum ports si::vap_pres_from_rel_hum / ip::vap_pres_from_rel_hum.
// Inputs: degC/degF and humidity fraction [0,1]; output: Pa/psi. Errors: NonFinite, OutOfRange.
func (s *System) VapPresFromRelHum(tDryBulb, relHum float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", tDryBulb}, namedInput{"rel_hum", relHum}); err != nil {
		return 0, err
	}
	if err := checkRelHum(relHum); err != nil {
		return 0, err
	}
	pw, err := s.pws(tDryBulb, "t_dry_bulb")
	return relHum * pw, err
}

// RelHumFromVapPres ports si::rel_hum_from_vap_pres / ip::rel_hum_from_vap_pres.
// Inputs: degC/degF and nonnegative Pa/psi; output: fraction. Errors: NonFinite, OutOfRange.
func (s *System) RelHumFromVapPres(tDryBulb, vapPres float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", tDryBulb}, namedInput{"vap_pres", vapPres}); err != nil {
		return 0, err
	}
	if err := checkNotNegative("vap_pres", vapPres); err != nil {
		return 0, err
	}
	pw, err := s.pws(tDryBulb, "t_dry_bulb")
	if err != nil {
		return 0, err
	}
	return finiteResult(vapPres/pw, "vap_pres")
}

// VapPresFromTDewPoint ports si::vap_pres_from_t_dew_point / ip::vap_pres_from_t_dew_point.
// Input: degC/degF; output: Pa/psi. Errors: NonFinite, OutOfRange.
func (s *System) VapPresFromTDewPoint(tDewPoint float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dew_point", tDewPoint}); err != nil {
		return 0, err
	}
	return s.pws(tDewPoint, "t_dew_point")
}

func (s *System) dewPointFromPw(tDryBulb, vapPres float64, name string) (float64, error) {
	if vapPres < s.pwsUnchecked(s.tMin) || vapPres > s.pwsUnchecked(s.tMax) {
		return 0, &Error{Kind: OutOfRange, Input: name}
	}
	if tDryBulb < s.tMin || tDryBulb > s.tMax {
		return 0, &Error{Kind: OutOfRange, Input: "t_dry_bulb"}
	}
	dew, err := bisect(s.tMin, s.tMax, maxIterations, name, func(t float64) (bool, error) { return s.pwsUnchecked(t) >= vapPres, nil })
	return math.Min(dew, tDryBulb), err
}

// TDewPointFromVapPres ports si::t_dew_point_from_vap_pres / ip::t_dew_point_from_vap_pres.
// Inputs: degC/degF and Pa/psi; output: degC/degF, capped at dry bulb.
// Errors: NonFinite, OutOfRange (pressure checked first), NoConvergence.
func (s *System) TDewPointFromVapPres(tDryBulb, vapPres float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", tDryBulb}, namedInput{"vap_pres", vapPres}); err != nil {
		return 0, err
	}
	return s.dewPointFromPw(tDryBulb, vapPres, "vap_pres")
}

// RelHumFromTDewPoint ports si::rel_hum_from_t_dew_point / ip::rel_hum_from_t_dew_point.
// Inputs: degC/degF; output: fraction. Errors: NonFinite, OutOfRange,
// InconsistentInputs if dew point exceeds dry bulb.
func (s *System) RelHumFromTDewPoint(tDryBulb, tDewPoint float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", tDryBulb}, namedInput{"t_dew_point", tDewPoint}); err != nil {
		return 0, err
	}
	if tDewPoint > tDryBulb {
		return 0, &Error{Kind: InconsistentInputs, Input: "t_dew_point"}
	}
	pw, err := s.pws(tDewPoint, "t_dew_point")
	if err != nil {
		return 0, err
	}
	dry, err := s.pws(tDryBulb, "t_dry_bulb")
	if err != nil {
		return 0, err
	}
	return pw / dry, nil
}

// TDewPointFromRelHum ports si::t_dew_point_from_rel_hum / ip::t_dew_point_from_rel_hum.
// Inputs: degC/degF and humidity fraction [0,1]; output: degC/degF, capped at dry bulb.
// Errors: NonFinite, OutOfRange (including zero humidity), NoConvergence.
func (s *System) TDewPointFromRelHum(tDryBulb, relHum float64) (float64, error) {
	pw, err := s.VapPresFromRelHum(tDryBulb, relHum)
	if err != nil {
		return 0, err
	}
	return s.dewPointFromPw(tDryBulb, pw, "rel_hum")
}

// TCelsiusFromTKelvin ports si::t_celsius_from_t_kelvin: kelvin to degC.
// Errors: NonFinite input or OutOfRange result.
func TCelsiusFromTKelvin(tKelvin float64) (float64, error) {
	return shift("t_kelvin", tKelvin, -273.15)
}

// TKelvinFromTCelsius ports si::t_kelvin_from_t_celsius: degC to kelvin.
// Errors: NonFinite input or OutOfRange result.
func TKelvinFromTCelsius(tCelsius float64) (float64, error) {
	return shift("t_celsius", tCelsius, 273.15)
}

// TFahrenheitFromTRankine ports ip::t_fahrenheit_from_t_rankine: degR to degF.
// Errors: NonFinite input or OutOfRange result.
func TFahrenheitFromTRankine(tRankine float64) (float64, error) {
	return shift("t_rankine", tRankine, -459.67)
}

// TRankineFromTFahrenheit ports ip::t_rankine_from_t_fahrenheit: degF to degR.
// Errors: NonFinite input or OutOfRange result.
func TRankineFromTFahrenheit(tFahrenheit float64) (float64, error) {
	return shift("t_fahrenheit", tFahrenheit, 459.67)
}
