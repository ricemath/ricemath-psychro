package psychro

// System32 widens inputs to float64 and rounds each successful output once to float32.
// Units and errors match System. Use SI32 or IP32 for calculations.
type System32 struct{ s *System }

// SI32 uses degrees Celsius, Pa, kg, m and J.
var (
	SI32 = &System32{SI}
	// IP32 uses degrees Fahrenheit, psi, lb, ft and Btu.
	IP32 = &System32{IP}
)

func roundFloat32(v float64) float32 { return float32(v) }

func call1[T, U any](f func(float64) (T, error), round func(T) U, a float32) (U, error) {
	v, err := f(float64(a))
	if err != nil {
		var zero U
		return zero, err
	}
	return round(v), nil
}

func call2[T, U any](f func(float64, float64) (T, error), round func(T) U, a, b float32) (U, error) {
	v, err := f(float64(a), float64(b))
	if err != nil {
		var zero U
		return zero, err
	}
	return round(v), nil
}

func call3[T, U any](f func(float64, float64, float64) (T, error), round func(T) U, a, b, c float32) (U, error) {
	v, err := f(float64(a), float64(b), float64(c))
	if err != nil {
		var zero U
		return zero, err
	}
	return round(v), nil
}

// DryAirEnthalpy is the single-precision version of System.DryAirEnthalpy.
func (s *System32) DryAirEnthalpy(dry float32) (float32, error) {
	return call1(s.s.DryAirEnthalpy, roundFloat32, dry)
}

// DryAirVolume is the single-precision version of System.DryAirVolume.
func (s *System32) DryAirVolume(dry, pressure float32) (float32, error) {
	return call2(s.s.DryAirVolume, roundFloat32, dry, pressure)
}

// DryAirDensity is the single-precision version of System.DryAirDensity.
func (s *System32) DryAirDensity(dry, pressure float32) (float32, error) {
	return call2(s.s.DryAirDensity, roundFloat32, dry, pressure)
}

// MoistAirEnthalpy is the single-precision version of System.MoistAirEnthalpy.
func (s *System32) MoistAirEnthalpy(dry, humRatio float32) (float32, error) {
	return call2(s.s.MoistAirEnthalpy, roundFloat32, dry, humRatio)
}

// TDryBulbFromEnthalpyAndHumRatio is the single-precision version of System.TDryBulbFromEnthalpyAndHumRatio.
func (s *System32) TDryBulbFromEnthalpyAndHumRatio(enthalpy, humRatio float32) (float32, error) {
	return call2(s.s.TDryBulbFromEnthalpyAndHumRatio, roundFloat32, enthalpy, humRatio)
}

// HumRatioFromEnthalpyAndTDryBulb is the single-precision version of System.HumRatioFromEnthalpyAndTDryBulb.
func (s *System32) HumRatioFromEnthalpyAndTDryBulb(enthalpy, dry float32) (float32, error) {
	return call2(s.s.HumRatioFromEnthalpyAndTDryBulb, roundFloat32, enthalpy, dry)
}

// MoistAirVolume is the single-precision version of System.MoistAirVolume.
func (s *System32) MoistAirVolume(dry, humRatio, pressure float32) (float32, error) {
	return call3(s.s.MoistAirVolume, roundFloat32, dry, humRatio, pressure)
}

// TDryBulbFromMoistAirVolumeAndHumRatio is the single-precision version of System.TDryBulbFromMoistAirVolumeAndHumRatio.
func (s *System32) TDryBulbFromMoistAirVolumeAndHumRatio(volume, humRatio, pressure float32) (float32, error) {
	return call3(s.s.TDryBulbFromMoistAirVolumeAndHumRatio, roundFloat32, volume, humRatio, pressure)
}

// MoistAirDensity is the single-precision version of System.MoistAirDensity.
func (s *System32) MoistAirDensity(dry, humRatio, pressure float32) (float32, error) {
	return call3(s.s.MoistAirDensity, roundFloat32, dry, humRatio, pressure)
}

// StandardAtmPressure is the single-precision version of System.StandardAtmPressure.
func (s *System32) StandardAtmPressure(altitude float32) (float32, error) {
	return call1(s.s.StandardAtmPressure, roundFloat32, altitude)
}

// StandardAtmTemperature is the single-precision version of System.StandardAtmTemperature.
func (s *System32) StandardAtmTemperature(altitude float32) (float32, error) {
	return call1(s.s.StandardAtmTemperature, roundFloat32, altitude)
}

// SeaLevelPressure is the single-precision version of System.SeaLevelPressure.
func (s *System32) SeaLevelPressure(stationPressure, altitude, dry float32) (float32, error) {
	return call3(s.s.SeaLevelPressure, roundFloat32, stationPressure, altitude, dry)
}

// StationPressure is the single-precision version of System.StationPressure.
func (s *System32) StationPressure(seaLevelPressure, altitude, dry float32) (float32, error) {
	return call3(s.s.StationPressure, roundFloat32, seaLevelPressure, altitude, dry)
}

// CalcFromTWetBulb is the single-precision version of System.CalcFromTWetBulb.
func (s *System32) CalcFromTWetBulb(dry, wet, pressure float32) (MoistAir32, error) {
	return call3(s.s.CalcFromTWetBulb, MoistAir.To32, dry, wet, pressure)
}

// CalcFromTDewPoint is the single-precision version of System.CalcFromTDewPoint.
func (s *System32) CalcFromTDewPoint(dry, dew, pressure float32) (MoistAir32, error) {
	return call3(s.s.CalcFromTDewPoint, MoistAir.To32, dry, dew, pressure)
}

// CalcFromRelHum is the single-precision version of System.CalcFromRelHum.
func (s *System32) CalcFromRelHum(dry, rh, pressure float32) (MoistAir32, error) {
	return call3(s.s.CalcFromRelHum, MoistAir.To32, dry, rh, pressure)
}

// HumRatioFromVapPres is the single-precision version of System.HumRatioFromVapPres.
func (s *System32) HumRatioFromVapPres(vapPres, pressure float32) (float32, error) {
	return call2(s.s.HumRatioFromVapPres, roundFloat32, vapPres, pressure)
}

// VapPresFromHumRatio is the single-precision version of System.VapPresFromHumRatio.
func (s *System32) VapPresFromHumRatio(humRatio, pressure float32) (float32, error) {
	return call2(s.s.VapPresFromHumRatio, roundFloat32, humRatio, pressure)
}

// SpecificHumFromHumRatio is the single-precision version of System.SpecificHumFromHumRatio.
func (s *System32) SpecificHumFromHumRatio(humRatio float32) (float32, error) {
	return call1(s.s.SpecificHumFromHumRatio, roundFloat32, humRatio)
}

// HumRatioFromSpecificHum is the single-precision version of System.HumRatioFromSpecificHum.
func (s *System32) HumRatioFromSpecificHum(specificHum float32) (float32, error) {
	return call1(s.s.HumRatioFromSpecificHum, roundFloat32, specificHum)
}

// SatHumRatio is the single-precision version of System.SatHumRatio.
func (s *System32) SatHumRatio(tDryBulb, pressure float32) (float32, error) {
	return call2(s.s.SatHumRatio, roundFloat32, tDryBulb, pressure)
}

// SatAirEnthalpy is the single-precision version of System.SatAirEnthalpy.
func (s *System32) SatAirEnthalpy(tDryBulb, pressure float32) (float32, error) {
	return call2(s.s.SatAirEnthalpy, roundFloat32, tDryBulb, pressure)
}

// DegreeOfSaturation is the single-precision version of System.DegreeOfSaturation.
func (s *System32) DegreeOfSaturation(tDryBulb, humRatio, pressure float32) (float32, error) {
	return call3(s.s.DegreeOfSaturation, roundFloat32, tDryBulb, humRatio, pressure)
}

// VaporPressureDeficit is the single-precision version of System.VaporPressureDeficit.
func (s *System32) VaporPressureDeficit(tDryBulb, humRatio, pressure float32) (float32, error) {
	return call3(s.s.VaporPressureDeficit, roundFloat32, tDryBulb, humRatio, pressure)
}

// SatVapPres is the single-precision version of System.SatVapPres.
func (s *System32) SatVapPres(tDryBulb float32) (float32, error) {
	return call1(s.s.SatVapPres, roundFloat32, tDryBulb)
}

// VapPresFromRelHum is the single-precision version of System.VapPresFromRelHum.
func (s *System32) VapPresFromRelHum(tDryBulb, relHum float32) (float32, error) {
	return call2(s.s.VapPresFromRelHum, roundFloat32, tDryBulb, relHum)
}

// RelHumFromVapPres is the single-precision version of System.RelHumFromVapPres.
func (s *System32) RelHumFromVapPres(tDryBulb, vapPres float32) (float32, error) {
	return call2(s.s.RelHumFromVapPres, roundFloat32, tDryBulb, vapPres)
}

// VapPresFromTDewPoint is the single-precision version of System.VapPresFromTDewPoint.
func (s *System32) VapPresFromTDewPoint(tDewPoint float32) (float32, error) {
	return call1(s.s.VapPresFromTDewPoint, roundFloat32, tDewPoint)
}

// TDewPointFromVapPres is the single-precision version of System.TDewPointFromVapPres.
func (s *System32) TDewPointFromVapPres(tDryBulb, vapPres float32) (float32, error) {
	return call2(s.s.TDewPointFromVapPres, roundFloat32, tDryBulb, vapPres)
}

// RelHumFromTDewPoint is the single-precision version of System.RelHumFromTDewPoint.
func (s *System32) RelHumFromTDewPoint(tDryBulb, tDewPoint float32) (float32, error) {
	return call2(s.s.RelHumFromTDewPoint, roundFloat32, tDryBulb, tDewPoint)
}

// TDewPointFromRelHum is the single-precision version of System.TDewPointFromRelHum.
func (s *System32) TDewPointFromRelHum(tDryBulb, relHum float32) (float32, error) {
	return call2(s.s.TDewPointFromRelHum, roundFloat32, tDryBulb, relHum)
}

// HumRatioFromRelHum is the single-precision version of System.HumRatioFromRelHum.
func (s *System32) HumRatioFromRelHum(tDryBulb, relHum, pressure float32) (float32, error) {
	return call3(s.s.HumRatioFromRelHum, roundFloat32, tDryBulb, relHum, pressure)
}

// RelHumFromHumRatio is the single-precision version of System.RelHumFromHumRatio.
func (s *System32) RelHumFromHumRatio(tDryBulb, humRatio, pressure float32) (float32, error) {
	return call3(s.s.RelHumFromHumRatio, roundFloat32, tDryBulb, humRatio, pressure)
}

// HumRatioFromTDewPoint is the single-precision version of System.HumRatioFromTDewPoint.
func (s *System32) HumRatioFromTDewPoint(tDewPoint, pressure float32) (float32, error) {
	return call2(s.s.HumRatioFromTDewPoint, roundFloat32, tDewPoint, pressure)
}

// TDewPointFromHumRatio is the single-precision version of System.TDewPointFromHumRatio.
func (s *System32) TDewPointFromHumRatio(tDryBulb, humRatio, pressure float32) (float32, error) {
	return call3(s.s.TDewPointFromHumRatio, roundFloat32, tDryBulb, humRatio, pressure)
}

// HumRatioFromTWetBulb is the single-precision version of System.HumRatioFromTWetBulb.
func (s *System32) HumRatioFromTWetBulb(tDryBulb, tWetBulb, pressure float32) (float32, error) {
	return call3(s.s.HumRatioFromTWetBulb, roundFloat32, tDryBulb, tWetBulb, pressure)
}

// TWetBulbFromHumRatio is the single-precision version of System.TWetBulbFromHumRatio.
func (s *System32) TWetBulbFromHumRatio(tDryBulb, humRatio, pressure float32) (float32, error) {
	return call3(s.s.TWetBulbFromHumRatio, roundFloat32, tDryBulb, humRatio, pressure)
}

// TWetBulbFromTDewPoint is the single-precision version of System.TWetBulbFromTDewPoint.
func (s *System32) TWetBulbFromTDewPoint(tDryBulb, tDewPoint, pressure float32) (float32, error) {
	return call3(s.s.TWetBulbFromTDewPoint, roundFloat32, tDryBulb, tDewPoint, pressure)
}

// TWetBulbFromRelHum is the single-precision version of System.TWetBulbFromRelHum.
func (s *System32) TWetBulbFromRelHum(tDryBulb, relHum, pressure float32) (float32, error) {
	return call3(s.s.TWetBulbFromRelHum, roundFloat32, tDryBulb, relHum, pressure)
}

// RelHumFromTWetBulb is the single-precision version of System.RelHumFromTWetBulb.
func (s *System32) RelHumFromTWetBulb(tDryBulb, tWetBulb, pressure float32) (float32, error) {
	return call3(s.s.RelHumFromTWetBulb, roundFloat32, tDryBulb, tWetBulb, pressure)
}

// TDewPointFromTWetBulb is the single-precision version of System.TDewPointFromTWetBulb.
func (s *System32) TDewPointFromTWetBulb(tDryBulb, tWetBulb, pressure float32) (float32, error) {
	return call3(s.s.TDewPointFromTWetBulb, roundFloat32, tDryBulb, tWetBulb, pressure)
}

// TCelsiusFromTKelvin32 is the single-precision version of TCelsiusFromTKelvin.
func TCelsiusFromTKelvin32(t float32) (float32, error) {
	return call1(TCelsiusFromTKelvin, roundFloat32, t)
}

// TKelvinFromTCelsius32 is the single-precision version of TKelvinFromTCelsius.
func TKelvinFromTCelsius32(t float32) (float32, error) {
	return call1(TKelvinFromTCelsius, roundFloat32, t)
}

// TFahrenheitFromTRankine32 is the single-precision version of TFahrenheitFromTRankine.
func TFahrenheitFromTRankine32(t float32) (float32, error) {
	return call1(TFahrenheitFromTRankine, roundFloat32, t)
}

// TRankineFromTFahrenheit32 is the single-precision version of TRankineFromTFahrenheit.
func TRankineFromTFahrenheit32(t float32) (float32, error) {
	return call1(TRankineFromTFahrenheit, roundFloat32, t)
}
