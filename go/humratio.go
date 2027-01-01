package psychro

import "math"

func humRatioFromPw(vapPres, pressure float64) (float64, error) {
	if vapPres >= pressure {
		return 0, &Error{Kind: InconsistentInputs, Input: "pressure"}
	}
	w, err := finiteResult(molarMassRatio*vapPres/(pressure-vapPres), "pressure")
	if err != nil {
		return 0, err
	}
	return floorHumRatio(w), nil
}

// pwFromHumRatio takes a humidity ratio and a pressure that were checked.
func pwFromHumRatio(humRatio, pressure float64) float64 {
	w := floorHumRatio(humRatio)
	// Equal denominator terms give an exact half, including at saturation endpoints.
	if w == molarMassRatio {
		return pressure / 2
	}
	direct := pressure * w / (molarMassRatio + w)
	if !math.IsInf(direct, 0) && !math.IsNaN(direct) {
		return direct
	}
	// The product overflowed; w/(m+w) is at most 1, so this order cannot.
	return pressure * (w / (molarMassRatio + w))
}

// HumRatioFromVapPres ports si::hum_ratio_from_vap_pres / ip::hum_ratio_from_vap_pres. Inputs: vapor and total pressure in Pa/psi; output: kg/kg or lb/lb. Errors: NonFinite, OutOfRange, InconsistentInputs if vapor pressure reaches pressure.
func (s *System) HumRatioFromVapPres(vapPres, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"vap_pres", vapPres}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if err := checkNotNegative("vap_pres", vapPres); err != nil {
		return 0, err
	}
	if err := checkPressure(pressure); err != nil {
		return 0, err
	}
	return humRatioFromPw(vapPres, pressure)
}

// VapPresFromHumRatio ports si::vap_pres_from_hum_ratio / ip::vap_pres_from_hum_ratio. Inputs: humidity ratio and Pa/psi; output: Pa/psi. Errors: NonFinite, OutOfRange.
func (s *System) VapPresFromHumRatio(humRatio, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"hum_ratio", humRatio}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if err := checkNotNegative("hum_ratio", humRatio); err != nil {
		return 0, err
	}
	if err := checkPressure(pressure); err != nil {
		return 0, err
	}
	return pwFromHumRatio(humRatio, pressure), nil
}

// SpecificHumFromHumRatio ports si::specific_hum_from_hum_ratio / ip::specific_hum_from_hum_ratio. Input: humidity ratio; output: mass of water per mass of moist air. Errors: NonFinite, OutOfRange.
func (s *System) SpecificHumFromHumRatio(humRatio float64) (float64, error) {
	if err := checkFinite(namedInput{"hum_ratio", humRatio}); err != nil {
		return 0, err
	}
	if err := checkNotNegative("hum_ratio", humRatio); err != nil {
		return 0, err
	}
	w := floorHumRatio(humRatio)
	return w / (1.0 + w), nil
}

// HumRatioFromSpecificHum ports si::hum_ratio_from_specific_hum / ip::hum_ratio_from_specific_hum. Input: specific humidity in [0,1); output: humidity ratio. Errors: NonFinite, OutOfRange.
func (s *System) HumRatioFromSpecificHum(specificHum float64) (float64, error) {
	if err := checkFinite(namedInput{"specific_hum", specificHum}); err != nil {
		return 0, err
	}
	if err := checkRange(specificHum >= 0 && specificHum < 1, "specific_hum"); err != nil {
		return 0, err
	}
	return floorHumRatio(specificHum / (1.0 - specificHum)), nil
}
