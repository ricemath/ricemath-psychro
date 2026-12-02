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

func scalar32(v float64, err error) (float32, error)    { return float32(v), err }
func state32(v MoistAir, err error) (MoistAir32, error) { return v.To32(), err }

func widen1[T any](f func(float64) (T, error), a float32) (T, error) {
	return f(float64(a))
}

func widen2[T any](f func(float64, float64) (T, error), a, b float32) (T, error) {
	return f(float64(a), float64(b))
}

func widen3[T any](f func(float64, float64, float64) (T, error), a, b, c float32) (T, error) {
	return f(float64(a), float64(b), float64(c))
}

// DryAirEnthalpy is the single-precision version of System.DryAirEnthalpy.
func (s *System32) DryAirEnthalpy(a float32) (float32, error) {
	return scalar32(widen1(s.s.DryAirEnthalpy, a))
}

// DryAirVolume is the single-precision version of System.DryAirVolume.
func (s *System32) DryAirVolume(a, b float32) (float32, error) {
	return scalar32(widen2(s.s.DryAirVolume, a, b))
}

// DryAirDensity is the single-precision version of System.DryAirDensity.
func (s *System32) DryAirDensity(a, b float32) (float32, error) {
	return scalar32(widen2(s.s.DryAirDensity, a, b))
}

// MoistAirEnthalpy is the single-precision version of System.MoistAirEnthalpy.
func (s *System32) MoistAirEnthalpy(a, b float32) (float32, error) {
	return scalar32(widen2(s.s.MoistAirEnthalpy, a, b))
}

// TDryBulbFromEnthalpyAndHumRatio is the single-precision version of System.TDryBulbFromEnthalpyAndHumRatio.
func (s *System32) TDryBulbFromEnthalpyAndHumRatio(a, b float32) (float32, error) {
	return scalar32(widen2(s.s.TDryBulbFromEnthalpyAndHumRatio, a, b))
}

// HumRatioFromEnthalpyAndTDryBulb is the single-precision version of System.HumRatioFromEnthalpyAndTDryBulb.
func (s *System32) HumRatioFromEnthalpyAndTDryBulb(a, b float32) (float32, error) {
	return scalar32(widen2(s.s.HumRatioFromEnthalpyAndTDryBulb, a, b))
}

// MoistAirVolume is the single-precision version of System.MoistAirVolume.
func (s *System32) MoistAirVolume(a, b, c float32) (float32, error) {
	return scalar32(widen3(s.s.MoistAirVolume, a, b, c))
}

// TDryBulbFromMoistAirVolumeAndHumRatio is the single-precision version of System.TDryBulbFromMoistAirVolumeAndHumRatio.
func (s *System32) TDryBulbFromMoistAirVolumeAndHumRatio(a, b, c float32) (float32, error) {
	return scalar32(widen3(s.s.TDryBulbFromMoistAirVolumeAndHumRatio, a, b, c))
}

// MoistAirDensity is the single-precision version of System.MoistAirDensity.
func (s *System32) MoistAirDensity(a, b, c float32) (float32, error) {
	return scalar32(widen3(s.s.MoistAirDensity, a, b, c))
}

// StandardAtmPressure is the single-precision version of System.StandardAtmPressure.
func (s *System32) StandardAtmPressure(a float32) (float32, error) {
	return scalar32(widen1(s.s.StandardAtmPressure, a))
}

// StandardAtmTemperature is the single-precision version of System.StandardAtmTemperature.
func (s *System32) StandardAtmTemperature(a float32) (float32, error) {
	return scalar32(widen1(s.s.StandardAtmTemperature, a))
}

// SeaLevelPressure is the single-precision version of System.SeaLevelPressure.
func (s *System32) SeaLevelPressure(a, b, c float32) (float32, error) {
	return scalar32(widen3(s.s.SeaLevelPressure, a, b, c))
}

// StationPressure is the single-precision version of System.StationPressure.
func (s *System32) StationPressure(a, b, c float32) (float32, error) {
	return scalar32(widen3(s.s.StationPressure, a, b, c))
}

// CalcFromTWetBulb is the single-precision version of System.CalcFromTWetBulb.
func (s *System32) CalcFromTWetBulb(a, b, c float32) (MoistAir32, error) {
	return state32(widen3(s.s.CalcFromTWetBulb, a, b, c))
}

// CalcFromTDewPoint is the single-precision version of System.CalcFromTDewPoint.
func (s *System32) CalcFromTDewPoint(a, b, c float32) (MoistAir32, error) {
	return state32(widen3(s.s.CalcFromTDewPoint, a, b, c))
}

// CalcFromRelHum is the single-precision version of System.CalcFromRelHum.
func (s *System32) CalcFromRelHum(a, b, c float32) (MoistAir32, error) {
	return state32(widen3(s.s.CalcFromRelHum, a, b, c))
}

// HumRatioFromVapPres is the single-precision version of System.HumRatioFromVapPres.
func (s *System32) HumRatioFromVapPres(a, b float32) (float32, error) {
	return scalar32(widen2(s.s.HumRatioFromVapPres, a, b))
}

// VapPresFromHumRatio is the single-precision version of System.VapPresFromHumRatio.
func (s *System32) VapPresFromHumRatio(a, b float32) (float32, error) {
	return scalar32(widen2(s.s.VapPresFromHumRatio, a, b))
}

// SpecificHumFromHumRatio is the single-precision version of System.SpecificHumFromHumRatio.
func (s *System32) SpecificHumFromHumRatio(a float32) (float32, error) {
	return scalar32(widen1(s.s.SpecificHumFromHumRatio, a))
}

// HumRatioFromSpecificHum is the single-precision version of System.HumRatioFromSpecificHum.
func (s *System32) HumRatioFromSpecificHum(a float32) (float32, error) {
	return scalar32(widen1(s.s.HumRatioFromSpecificHum, a))
}

// SatHumRatio is the single-precision version of System.SatHumRatio.
func (s *System32) SatHumRatio(a, b float32) (float32, error) {
	return scalar32(widen2(s.s.SatHumRatio, a, b))
}

// SatAirEnthalpy is the single-precision version of System.SatAirEnthalpy.
func (s *System32) SatAirEnthalpy(a, b float32) (float32, error) {
	return scalar32(widen2(s.s.SatAirEnthalpy, a, b))
}

// DegreeOfSaturation is the single-precision version of System.DegreeOfSaturation.
func (s *System32) DegreeOfSaturation(a, b, c float32) (float32, error) {
	return scalar32(widen3(s.s.DegreeOfSaturation, a, b, c))
}

// VaporPressureDeficit is the single-precision version of System.VaporPressureDeficit.
func (s *System32) VaporPressureDeficit(a, b, c float32) (float32, error) {
	return scalar32(widen3(s.s.VaporPressureDeficit, a, b, c))
}

// SatVapPres is the single-precision version of System.SatVapPres.
func (s *System32) SatVapPres(a float32) (float32, error) { return scalar32(widen1(s.s.SatVapPres, a)) }

// VapPresFromRelHum is the single-precision version of System.VapPresFromRelHum.
func (s *System32) VapPresFromRelHum(a, b float32) (float32, error) {
	return scalar32(widen2(s.s.VapPresFromRelHum, a, b))
}

// RelHumFromVapPres is the single-precision version of System.RelHumFromVapPres.
func (s *System32) RelHumFromVapPres(a, b float32) (float32, error) {
	return scalar32(widen2(s.s.RelHumFromVapPres, a, b))
}

// VapPresFromTDewPoint is the single-precision version of System.VapPresFromTDewPoint.
func (s *System32) VapPresFromTDewPoint(a float32) (float32, error) {
	return scalar32(widen1(s.s.VapPresFromTDewPoint, a))
}

// TDewPointFromVapPres is the single-precision version of System.TDewPointFromVapPres.
func (s *System32) TDewPointFromVapPres(a, b float32) (float32, error) {
	return scalar32(widen2(s.s.TDewPointFromVapPres, a, b))
}

// RelHumFromTDewPoint is the single-precision version of System.RelHumFromTDewPoint.
func (s *System32) RelHumFromTDewPoint(a, b float32) (float32, error) {
	return scalar32(widen2(s.s.RelHumFromTDewPoint, a, b))
}

// TDewPointFromRelHum is the single-precision version of System.TDewPointFromRelHum.
func (s *System32) TDewPointFromRelHum(a, b float32) (float32, error) {
	return scalar32(widen2(s.s.TDewPointFromRelHum, a, b))
}

// HumRatioFromRelHum is the single-precision version of System.HumRatioFromRelHum.
func (s *System32) HumRatioFromRelHum(a, b, c float32) (float32, error) {
	return scalar32(widen3(s.s.HumRatioFromRelHum, a, b, c))
}

// RelHumFromHumRatio is the single-precision version of System.RelHumFromHumRatio.
func (s *System32) RelHumFromHumRatio(a, b, c float32) (float32, error) {
	return scalar32(widen3(s.s.RelHumFromHumRatio, a, b, c))
}

// HumRatioFromTDewPoint is the single-precision version of System.HumRatioFromTDewPoint.
func (s *System32) HumRatioFromTDewPoint(a, b float32) (float32, error) {
	return scalar32(widen2(s.s.HumRatioFromTDewPoint, a, b))
}

// TDewPointFromHumRatio is the single-precision version of System.TDewPointFromHumRatio.
func (s *System32) TDewPointFromHumRatio(a, b, c float32) (float32, error) {
	return scalar32(widen3(s.s.TDewPointFromHumRatio, a, b, c))
}

// HumRatioFromTWetBulb is the single-precision version of System.HumRatioFromTWetBulb.
func (s *System32) HumRatioFromTWetBulb(a, b, c float32) (float32, error) {
	return scalar32(widen3(s.s.HumRatioFromTWetBulb, a, b, c))
}

// TWetBulbFromHumRatio is the single-precision version of System.TWetBulbFromHumRatio.
func (s *System32) TWetBulbFromHumRatio(a, b, c float32) (float32, error) {
	return scalar32(widen3(s.s.TWetBulbFromHumRatio, a, b, c))
}

// TWetBulbFromTDewPoint is the single-precision version of System.TWetBulbFromTDewPoint.
func (s *System32) TWetBulbFromTDewPoint(a, b, c float32) (float32, error) {
	return scalar32(widen3(s.s.TWetBulbFromTDewPoint, a, b, c))
}

// TWetBulbFromRelHum is the single-precision version of System.TWetBulbFromRelHum.
func (s *System32) TWetBulbFromRelHum(a, b, c float32) (float32, error) {
	return scalar32(widen3(s.s.TWetBulbFromRelHum, a, b, c))
}

// RelHumFromTWetBulb is the single-precision version of System.RelHumFromTWetBulb.
func (s *System32) RelHumFromTWetBulb(a, b, c float32) (float32, error) {
	return scalar32(widen3(s.s.RelHumFromTWetBulb, a, b, c))
}

// TDewPointFromTWetBulb is the single-precision version of System.TDewPointFromTWetBulb.
func (s *System32) TDewPointFromTWetBulb(a, b, c float32) (float32, error) {
	return scalar32(widen3(s.s.TDewPointFromTWetBulb, a, b, c))
}

// TCelsiusFromTKelvin32 is the single-precision version of TCelsiusFromTKelvin.
func TCelsiusFromTKelvin32(a float32) (float32, error) {
	return scalar32(widen1(TCelsiusFromTKelvin, a))
}

// TKelvinFromTCelsius32 is the single-precision version of TKelvinFromTCelsius.
func TKelvinFromTCelsius32(a float32) (float32, error) {
	return scalar32(widen1(TKelvinFromTCelsius, a))
}

// TFahrenheitFromTRankine32 is the single-precision version of TFahrenheitFromTRankine.
func TFahrenheitFromTRankine32(a float32) (float32, error) {
	return scalar32(widen1(TFahrenheitFromTRankine, a))
}

// TRankineFromTFahrenheit32 is the single-precision version of TRankineFromTFahrenheit.
func TRankineFromTFahrenheit32(a float32) (float32, error) {
	return scalar32(widen1(TRankineFromTFahrenheit, a))
}
