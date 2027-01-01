package psychro

// HumRatioFromRelHum converts degC/degF, humidity fraction [0,1] and Pa/psi to kg/kg or lb/lb, floored at 1e-7. Errors: NonFinite, OutOfRange, InconsistentInputs.
func (s *System) HumRatioFromRelHum(tDryBulb, relHum, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", tDryBulb}, namedInput{"rel_hum", relHum}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if err := checkRelHum(relHum); err != nil {
		return 0, err
	}
	if err := checkPressure(pressure); err != nil {
		return 0, err
	}
	pws, err := s.pws(tDryBulb, "t_dry_bulb")
	if err != nil {
		return 0, err
	}
	return humRatioFromPw(relHum*pws, pressure)
}

// RelHumFromHumRatio converts degC/degF, nonnegative kg/kg or lb/lb and Pa/psi to humidity fraction. Errors: NonFinite, OutOfRange.
func (s *System) RelHumFromHumRatio(tDryBulb, humRatio, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", tDryBulb}, namedInput{"hum_ratio", humRatio}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if err := checkNotNegative("hum_ratio", humRatio); err != nil {
		return 0, err
	}
	if err := checkPressure(pressure); err != nil {
		return 0, err
	}
	pws, err := s.pws(tDryBulb, "t_dry_bulb")
	if err != nil {
		return 0, err
	}
	return finiteResult(pwFromHumRatio(humRatio, pressure)/pws, "pressure")
}

// HumRatioFromTDewPoint converts dew point in degC/degF and Pa/psi to kg/kg or lb/lb, floored at 1e-7. Errors: NonFinite, OutOfRange, InconsistentInputs.
func (s *System) HumRatioFromTDewPoint(tDewPoint, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dew_point", tDewPoint}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if err := checkPressure(pressure); err != nil {
		return 0, err
	}
	pws, err := s.pws(tDewPoint, "t_dew_point")
	if err != nil {
		return 0, err
	}
	return humRatioFromPw(pws, pressure)
}

// TDewPointFromHumRatio converts degC/degF, nonnegative kg/kg or lb/lb and Pa/psi to dew point, capped at dry bulb. Errors: NonFinite, OutOfRange, NoConvergence.
func (s *System) TDewPointFromHumRatio(tDryBulb, humRatio, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", tDryBulb}, namedInput{"hum_ratio", humRatio}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if err := checkNotNegative("hum_ratio", humRatio); err != nil {
		return 0, err
	}
	if err := checkPressure(pressure); err != nil {
		return 0, err
	}
	pw := pwFromHumRatio(humRatio, pressure)
	// Preserve exact forward endpoint ratios before pressure reconstruction rounds outside.
	for _, endpoint := range []float64{s.pwsMin, s.pwsMax} {
		if pw < s.pwsMin || pw > s.pwsMax {
			w, err := humRatioFromPw(endpoint, pressure)
			if err == nil && w > minHumRatio && w == floorHumRatio(humRatio) {
				pw = endpoint
			}
		}
	}
	return s.dewPointFromPw(tDryBulb, pw, "hum_ratio")
}

// HumRatioFromTWetBulb converts dry/wet bulb in degC/degF and Pa/psi to kg/kg or lb/lb, floored at 1e-7. Errors: NonFinite, OutOfRange, InconsistentInputs if wet bulb exceeds dry bulb or saturation pressure reaches total pressure.
func (s *System) HumRatioFromTWetBulb(tDryBulb, tWetBulb, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", tDryBulb}, namedInput{"t_wet_bulb", tWetBulb}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if err := checkPressure(pressure); err != nil {
		return 0, err
	}
	if tWetBulb > tDryBulb {
		return 0, &Error{Kind: InconsistentInputs, Input: "t_wet_bulb"}
	}
	pws, err := s.pws(tWetBulb, "t_wet_bulb")
	if err != nil {
		return 0, err
	}
	wSat, err := humRatioFromPw(pws, pressure)
	if err != nil {
		return 0, err
	}
	return s.wetBulbEquation(tDryBulb, tWetBulb, wSat)
}

func (s *System) wetBulbEquation(tDryBulb, tWetBulb, wSat float64) (float64, error) {
	k := s.wetBulbBelow
	if tWetBulb >= s.tFreeze {
		k = s.wetBulbAbove
	}
	denominator := (k.a + float64(k.d*tDryBulb)) - float64(k.e*tWetBulb)
	if denominator <= 0 {
		return 0, &Error{Kind: OutOfRange, Input: "t_dry_bulb"}
	}
	numerator := float64((k.a-float64(k.b*tWetBulb))*wSat) - float64(k.c*(tDryBulb-tWetBulb))
	w, err := finiteResult(numerator/denominator, "t_dry_bulb")
	if err != nil {
		return 0, err
	}
	return floorHumRatio(w), nil
}

func (s *System) wetBulbProbeIsAbove(tDryBulb, tWetBulb, pressure, target float64) (bool, error) {
	pws, err := s.pws(tWetBulb, "t_dry_bulb")
	if err != nil {
		return false, err
	}
	// Hot probes can exceed total pressure; match the Rust solver's floor convention.
	wSat := minHumRatio
	if pws == pressure {
		return true, nil
	} else if pws < pressure {
		wSat, err = humRatioFromPw(pws, pressure)
		if err != nil {
			return false, err
		}
	}
	w, err := s.wetBulbEquation(tDryBulb, tWetBulb, wSat)
	return w > target, err
}

// TWetBulbFromHumRatio converts degC/degF, nonnegative kg/kg or lb/lb and Pa/psi to wet bulb between dew point and dry bulb. Errors: NonFinite, OutOfRange, NoConvergence.
func (s *System) TWetBulbFromHumRatio(tDryBulb, humRatio, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", tDryBulb}, namedInput{"hum_ratio", humRatio}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if err := checkNotNegative("hum_ratio", humRatio); err != nil {
		return 0, err
	}
	if err := checkPressure(pressure); err != nil {
		return 0, err
	}
	target := floorHumRatio(humRatio)
	dew, err := s.TDewPointFromHumRatio(tDryBulb, target, pressure)
	if err != nil {
		return 0, err
	}
	return bisect(dew, tDryBulb, maxIterations, "hum_ratio", func(wet float64) (bool, error) {
		return s.wetBulbProbeIsAbove(tDryBulb, wet, pressure, target)
	})
}

// TWetBulbFromTDewPoint converts dry/dew point in degC/degF and Pa/psi to wet bulb. Errors: NonFinite, OutOfRange, InconsistentInputs if dew point exceeds dry bulb, NoConvergence.
func (s *System) TWetBulbFromTDewPoint(tDryBulb, tDewPoint, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", tDryBulb}, namedInput{"t_dew_point", tDewPoint}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if tDewPoint > tDryBulb {
		return 0, &Error{Kind: InconsistentInputs, Input: "t_dew_point"}
	}
	w, err := s.HumRatioFromTDewPoint(tDewPoint, pressure)
	if err != nil {
		return 0, err
	}
	wet, err := s.TWetBulbFromHumRatio(tDryBulb, w, pressure)
	return nameInput(wet, err, "hum_ratio", "t_dew_point")
}

// TWetBulbFromRelHum converts degC/degF, humidity fraction [0,1] and Pa/psi to wet bulb. Errors: NonFinite, OutOfRange, InconsistentInputs, NoConvergence.
func (s *System) TWetBulbFromRelHum(tDryBulb, relHum, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", tDryBulb}, namedInput{"rel_hum", relHum}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if err := checkRelHum(relHum); err != nil {
		return 0, err
	}
	w, err := s.HumRatioFromRelHum(tDryBulb, relHum, pressure)
	if err != nil {
		return 0, err
	}
	wet, err := s.TWetBulbFromHumRatio(tDryBulb, w, pressure)
	return nameInput(wet, err, "hum_ratio", "rel_hum")
}

// RelHumFromTWetBulb converts dry/wet bulb in degC/degF and Pa/psi to humidity fraction. Errors: NonFinite, OutOfRange, InconsistentInputs.
func (s *System) RelHumFromTWetBulb(tDryBulb, tWetBulb, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", tDryBulb}, namedInput{"t_wet_bulb", tWetBulb}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if tWetBulb > tDryBulb {
		return 0, &Error{Kind: InconsistentInputs, Input: "t_wet_bulb"}
	}
	w, err := s.HumRatioFromTWetBulb(tDryBulb, tWetBulb, pressure)
	if err != nil {
		return 0, err
	}
	rh, err := s.RelHumFromHumRatio(tDryBulb, w, pressure)
	return nameInput(rh, err, "hum_ratio", "t_wet_bulb")
}

// TDewPointFromTWetBulb converts dry/wet bulb in degC/degF and Pa/psi to dew point. Errors: NonFinite, OutOfRange, InconsistentInputs, NoConvergence.
func (s *System) TDewPointFromTWetBulb(tDryBulb, tWetBulb, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", tDryBulb}, namedInput{"t_wet_bulb", tWetBulb}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if tWetBulb > tDryBulb {
		return 0, &Error{Kind: InconsistentInputs, Input: "t_wet_bulb"}
	}
	w, err := s.HumRatioFromTWetBulb(tDryBulb, tWetBulb, pressure)
	if err != nil {
		return 0, err
	}
	dew, err := s.TDewPointFromHumRatio(tDryBulb, w, pressure)
	return nameInput(dew, err, "hum_ratio", "t_wet_bulb")
}
