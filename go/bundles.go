package psychro

// CalcFromTWetBulb returns a state from dry bulb, wet bulb and total pressure, preserving the wet-bulb input.
func (s *System) CalcFromTWetBulb(dry, wet, pressure float64) (MoistAir, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", dry}, namedInput{"t_wet_bulb", wet}, namedInput{"pressure", pressure}); err != nil {
		return MoistAir{}, err
	}
	w, err := s.HumRatioFromTWetBulb(dry, wet, pressure)
	if err != nil {
		return MoistAir{}, err
	}
	dew, err := s.TDewPointFromHumRatio(dry, w, pressure)
	dew, err = nameInput(dew, err, "hum_ratio", "t_wet_bulb")
	if err != nil {
		return MoistAir{}, err
	}
	rh, err := s.RelHumFromHumRatio(dry, w, pressure)
	rh, err = nameInput(rh, err, "hum_ratio", "t_wet_bulb")
	if err != nil {
		return MoistAir{}, err
	}
	return s.bundleTail(dry, pressure, "t_wet_bulb", MoistAir{HumRatio: w, TWetBulb: wet, TDewPoint: dew, RelHum: rh})
}

// CalcFromTDewPoint returns a state from dry bulb, dew point and total pressure, preserving the dew-point input.
func (s *System) CalcFromTDewPoint(dry, dew, pressure float64) (MoistAir, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", dry}, namedInput{"t_dew_point", dew}, namedInput{"pressure", pressure}); err != nil {
		return MoistAir{}, err
	}
	if dew > dry {
		return MoistAir{}, &Error{Kind: InconsistentInputs, Input: "t_dew_point"}
	}
	w, err := s.HumRatioFromTDewPoint(dew, pressure)
	if err != nil {
		return MoistAir{}, err
	}
	wet, err := s.TWetBulbFromHumRatio(dry, w, pressure)
	wet, err = nameInput(wet, err, "hum_ratio", "t_dew_point")
	if err != nil {
		return MoistAir{}, err
	}
	rh, err := s.RelHumFromHumRatio(dry, w, pressure)
	rh, err = nameInput(rh, err, "hum_ratio", "t_dew_point")
	if err != nil {
		return MoistAir{}, err
	}
	return s.bundleTail(dry, pressure, "t_dew_point", MoistAir{HumRatio: w, TWetBulb: wet, TDewPoint: dew, RelHum: rh})
}

// CalcFromRelHum returns a state from dry bulb, relative humidity and total pressure, preserving relative humidity.
func (s *System) CalcFromRelHum(dry, rh, pressure float64) (MoistAir, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", dry}, namedInput{"rel_hum", rh}, namedInput{"pressure", pressure}); err != nil {
		return MoistAir{}, err
	}
	w, err := s.HumRatioFromRelHum(dry, rh, pressure)
	if err != nil {
		return MoistAir{}, err
	}
	wet, err := s.TWetBulbFromHumRatio(dry, w, pressure)
	wet, err = nameInput(wet, err, "hum_ratio", "rel_hum")
	if err != nil {
		return MoistAir{}, err
	}
	dew, err := s.TDewPointFromHumRatio(dry, w, pressure)
	dew, err = nameInput(dew, err, "hum_ratio", "rel_hum")
	if err != nil {
		return MoistAir{}, err
	}
	return s.bundleTail(dry, pressure, "rel_hum", MoistAir{HumRatio: w, TWetBulb: wet, TDewPoint: dew, RelHum: rh})
}

func (s *System) bundleTail(dry, pressure float64, moisture string, state MoistAir) (MoistAir, error) {
	var err error
	state.VapPres, err = s.VapPresFromHumRatio(state.HumRatio, pressure)
	if err == nil {
		state.MoistAirEnthalpy, err = s.MoistAirEnthalpy(dry, state.HumRatio)
	}
	if err == nil {
		state.MoistAirVolume, err = s.MoistAirVolume(dry, state.HumRatio, pressure)
	}
	if err == nil {
		state.DegreeOfSaturation, err = s.DegreeOfSaturation(dry, state.HumRatio, pressure)
	}
	_, err = nameInput(0, err, "hum_ratio", moisture)
	if err != nil {
		return MoistAir{}, err
	}
	return state, nil
}
