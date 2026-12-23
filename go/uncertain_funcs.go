package psychro

import "strings"

// The U and Propagate form of each plain function of System that has numbers in and one number out.
// U takes one Measured for each input, in the order of the plain function. Propagate takes slices of
// values and standard deviations and a correlation matrix (nil is the identity matrix). The calc_from
// functions are in uncertain.go.

func fields(names string) []string { return strings.Fields(names) }

func p1(f func(*System, float64) (float64, error)) plainFn {
	return func(s *System, x []float64) (float64, error) { return f(s, x[0]) }
}

func p2(f func(*System, float64, float64) (float64, error)) plainFn {
	return func(s *System, x []float64) (float64, error) { return f(s, x[0], x[1]) }
}

func p3(f func(*System, float64, float64, float64) (float64, error)) plainFn {
	return func(s *System, x []float64) (float64, error) { return f(s, x[0], x[1], x[2]) }
}

var uncertainSpecs = map[string]funcSpec{
	"calc_from_rel_hum": {fields("t_dry_bulb rel_hum pressure"), func(s *System, x []float64) (float64, error) {
		_, err := s.CalcFromRelHum(x[0], x[1], x[2])
		return 0, err
	}},
	"calc_from_t_dew_point": {fields("t_dry_bulb t_dew_point pressure"), func(s *System, x []float64) (float64, error) {
		_, err := s.CalcFromTDewPoint(x[0], x[1], x[2])
		return 0, err
	}},
	"calc_from_t_wet_bulb": {fields("t_dry_bulb t_wet_bulb pressure"), func(s *System, x []float64) (float64, error) {
		_, err := s.CalcFromTWetBulb(x[0], x[1], x[2])
		return 0, err
	}},

	"degree_of_saturation":                           {fields("t_dry_bulb hum_ratio pressure"), p3((*System).DegreeOfSaturation)},
	"dry_air_density":                                {fields("t_dry_bulb pressure"), p2((*System).DryAirDensity)},
	"dry_air_enthalpy":                               {fields("t_dry_bulb"), p1((*System).DryAirEnthalpy)},
	"dry_air_volume":                                 {fields("t_dry_bulb pressure"), p2((*System).DryAirVolume)},
	"hum_ratio_from_enthalpy_and_t_dry_bulb":         {fields("enthalpy t_dry_bulb"), p2((*System).HumRatioFromEnthalpyAndTDryBulb)},
	"hum_ratio_from_rel_hum":                         {fields("t_dry_bulb rel_hum pressure"), p3((*System).HumRatioFromRelHum)},
	"hum_ratio_from_specific_hum":                    {fields("specific_hum"), p1((*System).HumRatioFromSpecificHum)},
	"hum_ratio_from_t_dew_point":                     {fields("t_dew_point pressure"), p2((*System).HumRatioFromTDewPoint)},
	"hum_ratio_from_t_wet_bulb":                      {fields("t_dry_bulb t_wet_bulb pressure"), p3((*System).HumRatioFromTWetBulb)},
	"hum_ratio_from_vap_pres":                        {fields("vap_pres pressure"), p2((*System).HumRatioFromVapPres)},
	"moist_air_density":                              {fields("t_dry_bulb hum_ratio pressure"), p3((*System).MoistAirDensity)},
	"moist_air_enthalpy":                             {fields("t_dry_bulb hum_ratio"), p2((*System).MoistAirEnthalpy)},
	"moist_air_volume":                               {fields("t_dry_bulb hum_ratio pressure"), p3((*System).MoistAirVolume)},
	"rel_hum_from_hum_ratio":                         {fields("t_dry_bulb hum_ratio pressure"), p3((*System).RelHumFromHumRatio)},
	"rel_hum_from_t_dew_point":                       {fields("t_dry_bulb t_dew_point"), p2((*System).RelHumFromTDewPoint)},
	"rel_hum_from_t_wet_bulb":                        {fields("t_dry_bulb t_wet_bulb pressure"), p3((*System).RelHumFromTWetBulb)},
	"rel_hum_from_vap_pres":                          {fields("t_dry_bulb vap_pres"), p2((*System).RelHumFromVapPres)},
	"sat_air_enthalpy":                               {fields("t_dry_bulb pressure"), p2((*System).SatAirEnthalpy)},
	"sat_hum_ratio":                                  {fields("t_dry_bulb pressure"), p2((*System).SatHumRatio)},
	"sat_vap_pres":                                   {fields("t_dry_bulb"), p1((*System).SatVapPres)},
	"sea_level_pressure":                             {fields("station_pressure altitude t_dry_bulb"), p3((*System).SeaLevelPressure)},
	"specific_hum_from_hum_ratio":                    {fields("hum_ratio"), p1((*System).SpecificHumFromHumRatio)},
	"standard_atm_pressure":                          {fields("altitude"), p1((*System).StandardAtmPressure)},
	"standard_atm_temperature":                       {fields("altitude"), p1((*System).StandardAtmTemperature)},
	"station_pressure":                               {fields("sea_level_pressure altitude t_dry_bulb"), p3((*System).StationPressure)},
	"t_dew_point_from_hum_ratio":                     {fields("t_dry_bulb hum_ratio pressure"), p3((*System).TDewPointFromHumRatio)},
	"t_dew_point_from_rel_hum":                       {fields("t_dry_bulb rel_hum"), p2((*System).TDewPointFromRelHum)},
	"t_dew_point_from_t_wet_bulb":                    {fields("t_dry_bulb t_wet_bulb pressure"), p3((*System).TDewPointFromTWetBulb)},
	"t_dew_point_from_vap_pres":                      {fields("t_dry_bulb vap_pres"), p2((*System).TDewPointFromVapPres)},
	"t_dry_bulb_from_enthalpy_and_hum_ratio":         {fields("enthalpy hum_ratio"), p2((*System).TDryBulbFromEnthalpyAndHumRatio)},
	"t_dry_bulb_from_moist_air_volume_and_hum_ratio": {fields("volume hum_ratio pressure"), p3((*System).TDryBulbFromMoistAirVolumeAndHumRatio)},
	"t_wet_bulb_from_hum_ratio":                      {fields("t_dry_bulb hum_ratio pressure"), p3((*System).TWetBulbFromHumRatio)},
	"t_wet_bulb_from_rel_hum":                        {fields("t_dry_bulb rel_hum pressure"), p3((*System).TWetBulbFromRelHum)},
	"t_wet_bulb_from_t_dew_point":                    {fields("t_dry_bulb t_dew_point pressure"), p3((*System).TWetBulbFromTDewPoint)},
	"vap_pres_from_hum_ratio":                        {fields("hum_ratio pressure"), p2((*System).VapPresFromHumRatio)},
	"vap_pres_from_rel_hum":                          {fields("t_dry_bulb rel_hum"), p2((*System).VapPresFromRelHum)},
	"vap_pres_from_t_dew_point":                      {fields("t_dew_point"), p1((*System).VapPresFromTDewPoint)},
	"vapor_pressure_deficit":                         {fields("t_dry_bulb hum_ratio pressure"), p3((*System).VaporPressureDeficit)},
}

// DegreeOfSaturationU is DegreeOfSaturation with an uncertainty.
func (s *System) DegreeOfSaturationU(tDryBulb, humRatio, pressure Measured) (Result, error) {
	return s.scalarU("degree_of_saturation", tDryBulb, humRatio, pressure)
}

// DegreeOfSaturationPropagate is the slice form of DegreeOfSaturationU.
func (s *System) DegreeOfSaturationPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("degree_of_saturation", v, sd, r)
}

// DryAirDensityU is DryAirDensity with an uncertainty.
func (s *System) DryAirDensityU(tDryBulb, pressure Measured) (Result, error) {
	return s.scalarU("dry_air_density", tDryBulb, pressure)
}

// DryAirDensityPropagate is the slice form of DryAirDensityU.
func (s *System) DryAirDensityPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("dry_air_density", v, sd, r)
}

// DryAirEnthalpyU is DryAirEnthalpy with an uncertainty.
func (s *System) DryAirEnthalpyU(tDryBulb Measured) (Result, error) {
	return s.scalarU("dry_air_enthalpy", tDryBulb)
}

// DryAirEnthalpyPropagate is the slice form of DryAirEnthalpyU.
func (s *System) DryAirEnthalpyPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("dry_air_enthalpy", v, sd, r)
}

// DryAirVolumeU is DryAirVolume with an uncertainty.
func (s *System) DryAirVolumeU(tDryBulb, pressure Measured) (Result, error) {
	return s.scalarU("dry_air_volume", tDryBulb, pressure)
}

// DryAirVolumePropagate is the slice form of DryAirVolumeU.
func (s *System) DryAirVolumePropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("dry_air_volume", v, sd, r)
}

// HumRatioFromEnthalpyAndTDryBulbU is HumRatioFromEnthalpyAndTDryBulb with an uncertainty.
func (s *System) HumRatioFromEnthalpyAndTDryBulbU(enthalpy, tDryBulb Measured) (Result, error) {
	return s.scalarU("hum_ratio_from_enthalpy_and_t_dry_bulb", enthalpy, tDryBulb)
}

// HumRatioFromEnthalpyAndTDryBulbPropagate is the slice form of HumRatioFromEnthalpyAndTDryBulbU.
func (s *System) HumRatioFromEnthalpyAndTDryBulbPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("hum_ratio_from_enthalpy_and_t_dry_bulb", v, sd, r)
}

// HumRatioFromRelHumU is HumRatioFromRelHum with an uncertainty.
func (s *System) HumRatioFromRelHumU(tDryBulb, relHum, pressure Measured) (Result, error) {
	return s.scalarU("hum_ratio_from_rel_hum", tDryBulb, relHum, pressure)
}

// HumRatioFromRelHumPropagate is the slice form of HumRatioFromRelHumU.
func (s *System) HumRatioFromRelHumPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("hum_ratio_from_rel_hum", v, sd, r)
}

// HumRatioFromSpecificHumU is HumRatioFromSpecificHum with an uncertainty.
func (s *System) HumRatioFromSpecificHumU(specificHum Measured) (Result, error) {
	return s.scalarU("hum_ratio_from_specific_hum", specificHum)
}

// HumRatioFromSpecificHumPropagate is the slice form of HumRatioFromSpecificHumU.
func (s *System) HumRatioFromSpecificHumPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("hum_ratio_from_specific_hum", v, sd, r)
}

// HumRatioFromTDewPointU is HumRatioFromTDewPoint with an uncertainty.
func (s *System) HumRatioFromTDewPointU(tDewPoint, pressure Measured) (Result, error) {
	return s.scalarU("hum_ratio_from_t_dew_point", tDewPoint, pressure)
}

// HumRatioFromTDewPointPropagate is the slice form of HumRatioFromTDewPointU.
func (s *System) HumRatioFromTDewPointPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("hum_ratio_from_t_dew_point", v, sd, r)
}

// HumRatioFromTWetBulbU is HumRatioFromTWetBulb with an uncertainty.
func (s *System) HumRatioFromTWetBulbU(tDryBulb, tWetBulb, pressure Measured) (Result, error) {
	return s.scalarU("hum_ratio_from_t_wet_bulb", tDryBulb, tWetBulb, pressure)
}

// HumRatioFromTWetBulbPropagate is the slice form of HumRatioFromTWetBulbU.
func (s *System) HumRatioFromTWetBulbPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("hum_ratio_from_t_wet_bulb", v, sd, r)
}

// HumRatioFromVapPresU is HumRatioFromVapPres with an uncertainty.
func (s *System) HumRatioFromVapPresU(vapPres, pressure Measured) (Result, error) {
	return s.scalarU("hum_ratio_from_vap_pres", vapPres, pressure)
}

// HumRatioFromVapPresPropagate is the slice form of HumRatioFromVapPresU.
func (s *System) HumRatioFromVapPresPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("hum_ratio_from_vap_pres", v, sd, r)
}

// MoistAirDensityU is MoistAirDensity with an uncertainty.
func (s *System) MoistAirDensityU(tDryBulb, humRatio, pressure Measured) (Result, error) {
	return s.scalarU("moist_air_density", tDryBulb, humRatio, pressure)
}

// MoistAirDensityPropagate is the slice form of MoistAirDensityU.
func (s *System) MoistAirDensityPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("moist_air_density", v, sd, r)
}

// MoistAirEnthalpyU is MoistAirEnthalpy with an uncertainty.
func (s *System) MoistAirEnthalpyU(tDryBulb, humRatio Measured) (Result, error) {
	return s.scalarU("moist_air_enthalpy", tDryBulb, humRatio)
}

// MoistAirEnthalpyPropagate is the slice form of MoistAirEnthalpyU.
func (s *System) MoistAirEnthalpyPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("moist_air_enthalpy", v, sd, r)
}

// MoistAirVolumeU is MoistAirVolume with an uncertainty.
func (s *System) MoistAirVolumeU(tDryBulb, humRatio, pressure Measured) (Result, error) {
	return s.scalarU("moist_air_volume", tDryBulb, humRatio, pressure)
}

// MoistAirVolumePropagate is the slice form of MoistAirVolumeU.
func (s *System) MoistAirVolumePropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("moist_air_volume", v, sd, r)
}

// RelHumFromHumRatioU is RelHumFromHumRatio with an uncertainty.
func (s *System) RelHumFromHumRatioU(tDryBulb, humRatio, pressure Measured) (Result, error) {
	return s.scalarU("rel_hum_from_hum_ratio", tDryBulb, humRatio, pressure)
}

// RelHumFromHumRatioPropagate is the slice form of RelHumFromHumRatioU.
func (s *System) RelHumFromHumRatioPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("rel_hum_from_hum_ratio", v, sd, r)
}

// RelHumFromTDewPointU is RelHumFromTDewPoint with an uncertainty.
func (s *System) RelHumFromTDewPointU(tDryBulb, tDewPoint Measured) (Result, error) {
	return s.scalarU("rel_hum_from_t_dew_point", tDryBulb, tDewPoint)
}

// RelHumFromTDewPointPropagate is the slice form of RelHumFromTDewPointU.
func (s *System) RelHumFromTDewPointPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("rel_hum_from_t_dew_point", v, sd, r)
}

// RelHumFromTWetBulbU is RelHumFromTWetBulb with an uncertainty.
func (s *System) RelHumFromTWetBulbU(tDryBulb, tWetBulb, pressure Measured) (Result, error) {
	return s.scalarU("rel_hum_from_t_wet_bulb", tDryBulb, tWetBulb, pressure)
}

// RelHumFromTWetBulbPropagate is the slice form of RelHumFromTWetBulbU.
func (s *System) RelHumFromTWetBulbPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("rel_hum_from_t_wet_bulb", v, sd, r)
}

// RelHumFromVapPresU is RelHumFromVapPres with an uncertainty.
func (s *System) RelHumFromVapPresU(tDryBulb, vapPres Measured) (Result, error) {
	return s.scalarU("rel_hum_from_vap_pres", tDryBulb, vapPres)
}

// RelHumFromVapPresPropagate is the slice form of RelHumFromVapPresU.
func (s *System) RelHumFromVapPresPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("rel_hum_from_vap_pres", v, sd, r)
}

// SatAirEnthalpyU is SatAirEnthalpy with an uncertainty.
func (s *System) SatAirEnthalpyU(tDryBulb, pressure Measured) (Result, error) {
	return s.scalarU("sat_air_enthalpy", tDryBulb, pressure)
}

// SatAirEnthalpyPropagate is the slice form of SatAirEnthalpyU.
func (s *System) SatAirEnthalpyPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("sat_air_enthalpy", v, sd, r)
}

// SatHumRatioU is SatHumRatio with an uncertainty.
func (s *System) SatHumRatioU(tDryBulb, pressure Measured) (Result, error) {
	return s.scalarU("sat_hum_ratio", tDryBulb, pressure)
}

// SatHumRatioPropagate is the slice form of SatHumRatioU.
func (s *System) SatHumRatioPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("sat_hum_ratio", v, sd, r)
}

// SatVapPresU is SatVapPres with an uncertainty.
func (s *System) SatVapPresU(tDryBulb Measured) (Result, error) {
	return s.scalarU("sat_vap_pres", tDryBulb)
}

// SatVapPresPropagate is the slice form of SatVapPresU.
func (s *System) SatVapPresPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("sat_vap_pres", v, sd, r)
}

// SeaLevelPressureU is SeaLevelPressure with an uncertainty.
func (s *System) SeaLevelPressureU(stationPressure, altitude, tDryBulb Measured) (Result, error) {
	return s.scalarU("sea_level_pressure", stationPressure, altitude, tDryBulb)
}

// SeaLevelPressurePropagate is the slice form of SeaLevelPressureU.
func (s *System) SeaLevelPressurePropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("sea_level_pressure", v, sd, r)
}

// SpecificHumFromHumRatioU is SpecificHumFromHumRatio with an uncertainty.
func (s *System) SpecificHumFromHumRatioU(humRatio Measured) (Result, error) {
	return s.scalarU("specific_hum_from_hum_ratio", humRatio)
}

// SpecificHumFromHumRatioPropagate is the slice form of SpecificHumFromHumRatioU.
func (s *System) SpecificHumFromHumRatioPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("specific_hum_from_hum_ratio", v, sd, r)
}

// StandardAtmPressureU is StandardAtmPressure with an uncertainty.
func (s *System) StandardAtmPressureU(altitude Measured) (Result, error) {
	return s.scalarU("standard_atm_pressure", altitude)
}

// StandardAtmPressurePropagate is the slice form of StandardAtmPressureU.
func (s *System) StandardAtmPressurePropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("standard_atm_pressure", v, sd, r)
}

// StandardAtmTemperatureU is StandardAtmTemperature with an uncertainty.
func (s *System) StandardAtmTemperatureU(altitude Measured) (Result, error) {
	return s.scalarU("standard_atm_temperature", altitude)
}

// StandardAtmTemperaturePropagate is the slice form of StandardAtmTemperatureU.
func (s *System) StandardAtmTemperaturePropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("standard_atm_temperature", v, sd, r)
}

// StationPressureU is StationPressure with an uncertainty.
func (s *System) StationPressureU(seaLevelPressure, altitude, tDryBulb Measured) (Result, error) {
	return s.scalarU("station_pressure", seaLevelPressure, altitude, tDryBulb)
}

// StationPressurePropagate is the slice form of StationPressureU.
func (s *System) StationPressurePropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("station_pressure", v, sd, r)
}

// TDewPointFromHumRatioU is TDewPointFromHumRatio with an uncertainty.
func (s *System) TDewPointFromHumRatioU(tDryBulb, humRatio, pressure Measured) (Result, error) {
	return s.scalarU("t_dew_point_from_hum_ratio", tDryBulb, humRatio, pressure)
}

// TDewPointFromHumRatioPropagate is the slice form of TDewPointFromHumRatioU.
func (s *System) TDewPointFromHumRatioPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("t_dew_point_from_hum_ratio", v, sd, r)
}

// TDewPointFromRelHumU is TDewPointFromRelHum with an uncertainty.
func (s *System) TDewPointFromRelHumU(tDryBulb, relHum Measured) (Result, error) {
	return s.scalarU("t_dew_point_from_rel_hum", tDryBulb, relHum)
}

// TDewPointFromRelHumPropagate is the slice form of TDewPointFromRelHumU.
func (s *System) TDewPointFromRelHumPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("t_dew_point_from_rel_hum", v, sd, r)
}

// TDewPointFromTWetBulbU is TDewPointFromTWetBulb with an uncertainty.
func (s *System) TDewPointFromTWetBulbU(tDryBulb, tWetBulb, pressure Measured) (Result, error) {
	return s.scalarU("t_dew_point_from_t_wet_bulb", tDryBulb, tWetBulb, pressure)
}

// TDewPointFromTWetBulbPropagate is the slice form of TDewPointFromTWetBulbU.
func (s *System) TDewPointFromTWetBulbPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("t_dew_point_from_t_wet_bulb", v, sd, r)
}

// TDewPointFromVapPresU is TDewPointFromVapPres with an uncertainty.
func (s *System) TDewPointFromVapPresU(tDryBulb, vapPres Measured) (Result, error) {
	return s.scalarU("t_dew_point_from_vap_pres", tDryBulb, vapPres)
}

// TDewPointFromVapPresPropagate is the slice form of TDewPointFromVapPresU.
func (s *System) TDewPointFromVapPresPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("t_dew_point_from_vap_pres", v, sd, r)
}

// TDryBulbFromEnthalpyAndHumRatioU is TDryBulbFromEnthalpyAndHumRatio with an uncertainty.
func (s *System) TDryBulbFromEnthalpyAndHumRatioU(enthalpy, humRatio Measured) (Result, error) {
	return s.scalarU("t_dry_bulb_from_enthalpy_and_hum_ratio", enthalpy, humRatio)
}

// TDryBulbFromEnthalpyAndHumRatioPropagate is the slice form of TDryBulbFromEnthalpyAndHumRatioU.
func (s *System) TDryBulbFromEnthalpyAndHumRatioPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("t_dry_bulb_from_enthalpy_and_hum_ratio", v, sd, r)
}

// TDryBulbFromMoistAirVolumeAndHumRatioU is TDryBulbFromMoistAirVolumeAndHumRatio with an uncertainty.
func (s *System) TDryBulbFromMoistAirVolumeAndHumRatioU(volume, humRatio, pressure Measured) (Result, error) {
	return s.scalarU("t_dry_bulb_from_moist_air_volume_and_hum_ratio", volume, humRatio, pressure)
}

// TDryBulbFromMoistAirVolumeAndHumRatioPropagate is the slice form of TDryBulbFromMoistAirVolumeAndHumRatioU.
func (s *System) TDryBulbFromMoistAirVolumeAndHumRatioPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("t_dry_bulb_from_moist_air_volume_and_hum_ratio", v, sd, r)
}

// TWetBulbFromHumRatioU is TWetBulbFromHumRatio with an uncertainty. The wet bulb is not available
// (an error) near the band where two wet bulbs fit.
func (s *System) TWetBulbFromHumRatioU(tDryBulb, humRatio, pressure Measured) (Result, error) {
	return s.scalarU("t_wet_bulb_from_hum_ratio", tDryBulb, humRatio, pressure)
}

// TWetBulbFromHumRatioPropagate is the slice form of TWetBulbFromHumRatioU.
func (s *System) TWetBulbFromHumRatioPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("t_wet_bulb_from_hum_ratio", v, sd, r)
}

// TWetBulbFromRelHumU is TWetBulbFromRelHum with an uncertainty.
func (s *System) TWetBulbFromRelHumU(tDryBulb, relHum, pressure Measured) (Result, error) {
	return s.scalarU("t_wet_bulb_from_rel_hum", tDryBulb, relHum, pressure)
}

// TWetBulbFromRelHumPropagate is the slice form of TWetBulbFromRelHumU.
func (s *System) TWetBulbFromRelHumPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("t_wet_bulb_from_rel_hum", v, sd, r)
}

// TWetBulbFromTDewPointU is TWetBulbFromTDewPoint with an uncertainty.
func (s *System) TWetBulbFromTDewPointU(tDryBulb, tDewPoint, pressure Measured) (Result, error) {
	return s.scalarU("t_wet_bulb_from_t_dew_point", tDryBulb, tDewPoint, pressure)
}

// TWetBulbFromTDewPointPropagate is the slice form of TWetBulbFromTDewPointU.
func (s *System) TWetBulbFromTDewPointPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("t_wet_bulb_from_t_dew_point", v, sd, r)
}

// VapPresFromHumRatioU is VapPresFromHumRatio with an uncertainty.
func (s *System) VapPresFromHumRatioU(humRatio, pressure Measured) (Result, error) {
	return s.scalarU("vap_pres_from_hum_ratio", humRatio, pressure)
}

// VapPresFromHumRatioPropagate is the slice form of VapPresFromHumRatioU.
func (s *System) VapPresFromHumRatioPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("vap_pres_from_hum_ratio", v, sd, r)
}

// VapPresFromRelHumU is VapPresFromRelHum with an uncertainty.
func (s *System) VapPresFromRelHumU(tDryBulb, relHum Measured) (Result, error) {
	return s.scalarU("vap_pres_from_rel_hum", tDryBulb, relHum)
}

// VapPresFromRelHumPropagate is the slice form of VapPresFromRelHumU.
func (s *System) VapPresFromRelHumPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("vap_pres_from_rel_hum", v, sd, r)
}

// VapPresFromTDewPointU is VapPresFromTDewPoint with an uncertainty.
func (s *System) VapPresFromTDewPointU(tDewPoint Measured) (Result, error) {
	return s.scalarU("vap_pres_from_t_dew_point", tDewPoint)
}

// VapPresFromTDewPointPropagate is the slice form of VapPresFromTDewPointU.
func (s *System) VapPresFromTDewPointPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("vap_pres_from_t_dew_point", v, sd, r)
}

// VaporPressureDeficitU is VaporPressureDeficit with an uncertainty.
func (s *System) VaporPressureDeficitU(tDryBulb, humRatio, pressure Measured) (Result, error) {
	return s.scalarU("vapor_pressure_deficit", tDryBulb, humRatio, pressure)
}

// VaporPressureDeficitPropagate is the slice form of VaporPressureDeficitU.
func (s *System) VaporPressureDeficitPropagate(v, sd []float64, r [][]float64) (Result, error) {
	return s.scalarP("vapor_pressure_deficit", v, sd, r)
}
