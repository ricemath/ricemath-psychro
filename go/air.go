package psychro

import "github.com/ricemath/ricemath-psychro-rust/go/internal/libm"

func (s *System) absolute(dry float64) (float64, error) {
	t := dry + s.zeroOffset
	if err := checkRange(t > 0, "t_dry_bulb"); err != nil {
		return 0, err
	}
	return t, nil
}

// DryAirEnthalpy returns dry-air enthalpy in J/kg (SI) or Btu/lb (IP).
func (s *System) DryAirEnthalpy(dry float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", dry}); err != nil {
		return 0, err
	}
	return finiteResult(s.enthalpyScale*s.cpAir*dry, "t_dry_bulb")
}

// DryAirVolume returns dry-air specific volume in m³/kg (SI) or ft³/lb (IP).
func (s *System) DryAirVolume(dry, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", dry}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if err := checkPressure(pressure); err != nil {
		return 0, err
	}
	t, err := s.absolute(dry)
	if err != nil {
		return 0, err
	}
	return finiteResult(s.rDa*t/(s.pressureFactor*pressure), "pressure")
}

// DryAirDensity returns dry-air density in kg/m³ (SI) or lb/ft³ (IP).
func (s *System) DryAirDensity(dry, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", dry}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if err := checkPressure(pressure); err != nil {
		return 0, err
	}
	t, err := s.absolute(dry)
	if err != nil {
		return 0, err
	}
	return finiteResult(s.pressureFactor*pressure/(s.rDa*t), "pressure")
}

// MoistAirEnthalpy returns enthalpy per mass of dry air; humidity is floored at 1e-7.
func (s *System) MoistAirEnthalpy(dry, humRatio float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", dry}, namedInput{"hum_ratio", humRatio}); err != nil {
		return 0, err
	}
	if err := checkNotNegative("hum_ratio", humRatio); err != nil {
		return 0, err
	}
	w := floorHumRatio(humRatio)
	perUnit := float64(s.cpAir*dry) + float64(w*(s.latentHeat+float64(s.cpVapour*dry)))
	return finiteResult(s.enthalpyScale*perUnit, "t_dry_bulb")
}

// TDryBulbFromEnthalpyAndHumRatio inverts moist-air enthalpy for dry-bulb temperature.
func (s *System) TDryBulbFromEnthalpyAndHumRatio(enthalpy, humRatio float64) (float64, error) {
	if err := checkFinite(namedInput{"enthalpy", enthalpy}, namedInput{"hum_ratio", humRatio}); err != nil {
		return 0, err
	}
	if err := checkNotNegative("hum_ratio", humRatio); err != nil {
		return 0, err
	}
	w := floorHumRatio(humRatio)
	t := (enthalpy/s.enthalpyScale - float64(s.latentHeat*w)) / (s.cpAir + float64(s.cpVapour*w))
	return finiteResult(t, "enthalpy")
}

// HumRatioFromEnthalpyAndTDryBulb returns humidity ratio, floored at 1e-7.
func (s *System) HumRatioFromEnthalpyAndTDryBulb(enthalpy, dry float64) (float64, error) {
	if err := checkFinite(namedInput{"enthalpy", enthalpy}, namedInput{"t_dry_bulb", dry}); err != nil {
		return 0, err
	}
	denominator := s.latentHeat + float64(s.cpVapour*dry)
	if err := checkRange(denominator > 0, "t_dry_bulb"); err != nil {
		return 0, err
	}
	w, err := finiteResult((enthalpy/s.enthalpyScale-float64(s.cpAir*dry))/denominator, "enthalpy")
	if err != nil {
		return 0, err
	}
	return floorHumRatio(w), nil
}

// MoistAirVolume returns specific volume per mass of dry air.
func (s *System) MoistAirVolume(dry, humRatio, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", dry}, namedInput{"hum_ratio", humRatio}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if err := checkNotNegative("hum_ratio", humRatio); err != nil {
		return 0, err
	}
	if err := checkPressure(pressure); err != nil {
		return 0, err
	}
	w := floorHumRatio(humRatio)
	t, err := s.absolute(dry)
	if err != nil {
		return 0, err
	}
	return finiteResult(s.rDa*t*(1+float64(volumeFactor*w))/(s.pressureFactor*pressure), "pressure")
}

// TDryBulbFromMoistAirVolumeAndHumRatio inverts specific volume for dry-bulb temperature.
func (s *System) TDryBulbFromMoistAirVolumeAndHumRatio(volume, humRatio, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"volume", volume}, namedInput{"hum_ratio", humRatio}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if err := checkNotNegative("hum_ratio", humRatio); err != nil {
		return 0, err
	}
	if err := checkPressure(pressure); err != nil {
		return 0, err
	}
	w := floorHumRatio(humRatio)
	t := volume * s.pressureFactor * pressure / (s.rDa * (1 + float64(volumeFactor*w)))
	return finiteResult(t-s.zeroOffset, "volume")
}

// MoistAirDensity returns total moist-air mass per volume.
func (s *System) MoistAirDensity(dry, humRatio, pressure float64) (float64, error) {
	if err := checkFinite(namedInput{"t_dry_bulb", dry}, namedInput{"hum_ratio", humRatio}, namedInput{"pressure", pressure}); err != nil {
		return 0, err
	}
	if err := checkNotNegative("hum_ratio", humRatio); err != nil {
		return 0, err
	}
	if err := checkPressure(pressure); err != nil {
		return 0, err
	}
	w := floorHumRatio(humRatio)
	volume, err := s.MoistAirVolume(dry, w, pressure)
	if err != nil {
		return 0, err
	}
	return finiteResult((1+w)/volume, "pressure")
}

// StandardAtmPressure returns standard-atmosphere pressure at altitude (m in SI, ft in IP).
func (s *System) StandardAtmPressure(altitude float64) (float64, error) {
	if err := checkFinite(namedInput{"altitude", altitude}); err != nil {
		return 0, err
	}
	base := 1 - float64(s.stdPressureK*altitude)
	if err := checkRange(base >= 0, "altitude"); err != nil {
		return 0, err
	}
	return finiteResult(s.stdPressure0*libm.Pow(base, 5.2559), "altitude")
}

// StandardAtmTemperature returns standard-atmosphere temperature at altitude.
func (s *System) StandardAtmTemperature(altitude float64) (float64, error) {
	if err := checkFinite(namedInput{"altitude", altitude}); err != nil {
		return 0, err
	}
	return finiteResult(s.stdTemperature0-float64(s.stdTemperatureK*altitude), "altitude")
}

func (s *System) scaleHeight(altitude, dry float64) (float64, error) {
	column := dry + float64(s.lapseHalf*altitude)/2
	t, err := s.absolute(column)
	if err != nil {
		return 0, err
	}
	return s.scaleHeightR * t / s.scaleHeightG, nil
}

// SeaLevelPressure reduces station pressure to sea level at the given dry-bulb temperature.
func (s *System) SeaLevelPressure(stationPressure, altitude, dry float64) (float64, error) {
	if err := checkFinite(namedInput{"station_pressure", stationPressure}, namedInput{"altitude", altitude}, namedInput{"t_dry_bulb", dry}); err != nil {
		return 0, err
	}
	h, err := s.scaleHeight(altitude, dry)
	if err != nil {
		return 0, err
	}
	return finiteResult(stationPressure*libm.Exp(altitude/h), "altitude")
}

// StationPressure converts sea-level pressure to pressure at the given altitude and temperature.
func (s *System) StationPressure(seaLevelPressure, altitude, dry float64) (float64, error) {
	if err := checkFinite(namedInput{"sea_level_pressure", seaLevelPressure}, namedInput{"altitude", altitude}, namedInput{"t_dry_bulb", dry}); err != nil {
		return 0, err
	}
	h, err := s.scaleHeight(altitude, dry)
	if err != nil {
		return 0, err
	}
	return finiteResult(seaLevelPressure/libm.Exp(altitude/h), "altitude")
}
