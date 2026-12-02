package psychro

// SatHumRatio converts degC/degF and Pa/psi to saturated kg/kg or lb/lb, floored at 1e-7. Errors: NonFinite, OutOfRange, InconsistentInputs when saturation pressure reaches total pressure.
func (s *System) SatHumRatio(tDryBulb, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", tDryBulb}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if err := checkPressure(pressure); err != nil {
		return 0, err
	}
	pws, err := s.pws(tDryBulb, "t_dry_bulb")
	if err != nil {
		return 0, err
	}
	return humRatioFromPw(pws, pressure)
}

// SatAirEnthalpy converts degC/degF and Pa/psi to saturated enthalpy in J/kg or Btu/lb of dry air. Errors: NonFinite, OutOfRange, InconsistentInputs.
func (s *System) SatAirEnthalpy(tDryBulb, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", tDryBulb}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	wSat, err := s.SatHumRatio(tDryBulb, pressure)
	if err != nil {
		return 0, err
	}
	// The moist-air enthalpy equation, evaluated at saturation.
	perUnit := float64(s.cpAir*tDryBulb) + float64(floorHumRatio(wSat)*(s.latentHeat+float64(s.cpVapour*tDryBulb)))
	return finiteResult(s.enthalpyScale*perUnit, "t_dry_bulb")
}

// DegreeOfSaturation converts degC/degF, nonnegative kg/kg or lb/lb and Pa/psi to humidity ratio divided by saturated humidity ratio. Errors: NonFinite, OutOfRange, InconsistentInputs.
func (s *System) DegreeOfSaturation(tDryBulb, humRatio, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", tDryBulb}, namedInput{"hum_ratio", humRatio}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if err := checkNotNegative("hum_ratio", humRatio); err != nil {
		return 0, err
	}
	wSat, err := s.SatHumRatio(tDryBulb, pressure)
	if err != nil {
		return 0, err
	}
	return finiteResult(floorHumRatio(humRatio)/wSat, "hum_ratio")
}

// VaporPressureDeficit converts degC/degF, nonnegative kg/kg or lb/lb and Pa/psi to saturation pressure minus vapour pressure, in Pa/psi. Errors: NonFinite, OutOfRange.
func (s *System) VaporPressureDeficit(tDryBulb, humRatio, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", tDryBulb}, namedInput{"hum_ratio", humRatio}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if err := checkNotNegative("hum_ratio", humRatio); err != nil {
		return 0, err
	}
	rh, err := s.RelHumFromHumRatio(tDryBulb, humRatio, pressure)
	if err != nil {
		return 0, err
	}
	pws, err := s.pws(tDryBulb, "t_dry_bulb")
	if err != nil {
		return 0, err
	}
	return finiteResult(pws*(1-rh), "pressure")
}
