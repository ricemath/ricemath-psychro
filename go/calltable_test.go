package psychro

import (
	"fmt"
	"math"
	"testing"
)

// entry calls one function by name. The inputs are in the order of the spec.
type entry struct {
	inputs, outputs []string
	call            func(s *System, in []float64) ([]float64, error)
}

func one(v float64, err error) ([]float64, error) { return []float64{v}, err }

func unary(input, output string, f func(*System, float64) (float64, error)) entry {
	return entry{[]string{input}, []string{output}, func(s *System, in []float64) ([]float64, error) {
		return one(f(s, in[0]))
	}}
}

func binary(first, second, output string, f func(*System, float64, float64) (float64, error)) entry {
	return entry{[]string{first, second}, []string{output}, func(s *System, in []float64) ([]float64, error) {
		return one(f(s, in[0], in[1]))
	}}
}

func ternary(second, output string, f func(*System, float64, float64, float64) (float64, error)) entry {
	return entry{[]string{"t_dry_bulb", second, "pressure"}, []string{output}, func(s *System, in []float64) ([]float64, error) {
		return one(f(s, in[0], in[1], in[2]))
	}}
}

// conversion is a temperature conversion, which exists for its own system only.
func conversion(own *System, input, output string, f func(float64) (float64, error)) entry {
	return unary(input, output, func(s *System, v float64) (float64, error) {
		if s != own {
			return 0, fmt.Errorf("no function %s to %s in this system", input, output)
		}
		return f(v)
	})
}

func bundle(input string, f func(*System, float64, float64, float64) (MoistAir, error)) entry {
	return entry{[]string{"t_dry_bulb", input, "pressure"}, []string{"hum_ratio", "t_wet_bulb", "t_dew_point", "rel_hum", "vap_pres", "moist_air_enthalpy", "moist_air_volume", "degree_of_saturation"}, func(s *System, in []float64) ([]float64, error) {
		m, err := f(s, in[0], in[1], in[2])
		return []float64{m.HumRatio, m.TWetBulb, m.TDewPoint, m.RelHum, m.VapPres, m.MoistAirEnthalpy, m.MoistAirVolume, m.DegreeOfSaturation}, err
	}}
}

func orderedTernary(first, second, third, output string, f func(*System, float64, float64, float64) (float64, error)) entry {
	return entry{[]string{first, second, third}, []string{output}, ternary(second, output, f).call}
}

var calls = map[string]entry{
	"dry_air_enthalpy":                               unary("t_dry_bulb", "dry_air_enthalpy", (*System).DryAirEnthalpy),
	"dry_air_volume":                                 binary("t_dry_bulb", "pressure", "dry_air_volume", (*System).DryAirVolume),
	"dry_air_density":                                binary("t_dry_bulb", "pressure", "dry_air_density", (*System).DryAirDensity),
	"moist_air_enthalpy":                             binary("t_dry_bulb", "hum_ratio", "moist_air_enthalpy", (*System).MoistAirEnthalpy),
	"t_dry_bulb_from_enthalpy_and_hum_ratio":         binary("enthalpy", "hum_ratio", "t_dry_bulb", (*System).TDryBulbFromEnthalpyAndHumRatio),
	"hum_ratio_from_enthalpy_and_t_dry_bulb":         binary("enthalpy", "t_dry_bulb", "hum_ratio", (*System).HumRatioFromEnthalpyAndTDryBulb),
	"moist_air_volume":                               ternary("hum_ratio", "moist_air_volume", (*System).MoistAirVolume),
	"t_dry_bulb_from_moist_air_volume_and_hum_ratio": orderedTernary("volume", "hum_ratio", "pressure", "t_dry_bulb", (*System).TDryBulbFromMoistAirVolumeAndHumRatio),
	"moist_air_density":                              ternary("hum_ratio", "moist_air_density", (*System).MoistAirDensity),
	"standard_atm_pressure":                          unary("altitude", "standard_atm_pressure", (*System).StandardAtmPressure),
	"standard_atm_temperature":                       unary("altitude", "standard_atm_temperature", (*System).StandardAtmTemperature),
	"sea_level_pressure":                             orderedTernary("station_pressure", "altitude", "t_dry_bulb", "sea_level_pressure", (*System).SeaLevelPressure),
	"station_pressure":                               orderedTernary("sea_level_pressure", "altitude", "t_dry_bulb", "station_pressure", (*System).StationPressure),
	"calc_from_t_wet_bulb":                           bundle("t_wet_bulb", (*System).CalcFromTWetBulb),
	"calc_from_t_dew_point":                          bundle("t_dew_point", (*System).CalcFromTDewPoint),
	"calc_from_rel_hum":                              bundle("rel_hum", (*System).CalcFromRelHum),
	"hum_ratio_from_rel_hum":                         ternary("rel_hum", "hum_ratio", (*System).HumRatioFromRelHum),
	"rel_hum_from_hum_ratio":                         ternary("hum_ratio", "rel_hum", (*System).RelHumFromHumRatio),
	"hum_ratio_from_t_dew_point":                     binary("t_dew_point", "pressure", "hum_ratio", (*System).HumRatioFromTDewPoint),
	"t_dew_point_from_hum_ratio":                     ternary("hum_ratio", "t_dew_point", (*System).TDewPointFromHumRatio),
	"hum_ratio_from_t_wet_bulb":                      ternary("t_wet_bulb", "hum_ratio", (*System).HumRatioFromTWetBulb),
	"t_wet_bulb_from_hum_ratio":                      ternary("hum_ratio", "t_wet_bulb", (*System).TWetBulbFromHumRatio),
	"t_wet_bulb_from_t_dew_point":                    ternary("t_dew_point", "t_wet_bulb", (*System).TWetBulbFromTDewPoint),
	"t_wet_bulb_from_rel_hum":                        ternary("rel_hum", "t_wet_bulb", (*System).TWetBulbFromRelHum),
	"rel_hum_from_t_wet_bulb":                        ternary("t_wet_bulb", "rel_hum", (*System).RelHumFromTWetBulb),
	"t_dew_point_from_t_wet_bulb":                    ternary("t_wet_bulb", "t_dew_point", (*System).TDewPointFromTWetBulb),
	"sat_hum_ratio":                                  binary("t_dry_bulb", "pressure", "sat_hum_ratio", (*System).SatHumRatio),
	"sat_air_enthalpy":                               binary("t_dry_bulb", "pressure", "sat_air_enthalpy", (*System).SatAirEnthalpy),
	"degree_of_saturation":                           ternary("hum_ratio", "degree_of_saturation", (*System).DegreeOfSaturation),
	"vapor_pressure_deficit":                         ternary("hum_ratio", "vapor_pressure_deficit", (*System).VaporPressureDeficit),
	"t_celsius_from_t_kelvin":                        conversion(SI, "t_kelvin", "t_celsius", TCelsiusFromTKelvin),
	"t_kelvin_from_t_celsius":                        conversion(SI, "t_celsius", "t_kelvin", TKelvinFromTCelsius),
	"t_fahrenheit_from_t_rankine":                    conversion(IP, "t_rankine", "t_fahrenheit", TFahrenheitFromTRankine),
	"t_rankine_from_t_fahrenheit":                    conversion(IP, "t_fahrenheit", "t_rankine", TRankineFromTFahrenheit),
	"sat_vap_pres":                                   unary("t_dry_bulb", "sat_vap_pres", (*System).SatVapPres),
	"vap_pres_from_rel_hum":                          binary("t_dry_bulb", "rel_hum", "vap_pres", (*System).VapPresFromRelHum),
	"rel_hum_from_vap_pres":                          binary("t_dry_bulb", "vap_pres", "rel_hum", (*System).RelHumFromVapPres),
	"vap_pres_from_t_dew_point":                      unary("t_dew_point", "vap_pres", (*System).VapPresFromTDewPoint),
	"t_dew_point_from_vap_pres":                      binary("t_dry_bulb", "vap_pres", "t_dew_point", (*System).TDewPointFromVapPres),
	"rel_hum_from_t_dew_point":                       binary("t_dry_bulb", "t_dew_point", "rel_hum", (*System).RelHumFromTDewPoint),
	"t_dew_point_from_rel_hum":                       binary("t_dry_bulb", "rel_hum", "t_dew_point", (*System).TDewPointFromRelHum),
	"hum_ratio_from_vap_pres":                        binary("vap_pres", "pressure", "hum_ratio", (*System).HumRatioFromVapPres),
	"vap_pres_from_hum_ratio":                        binary("hum_ratio", "pressure", "vap_pres", (*System).VapPresFromHumRatio),
	"specific_hum_from_hum_ratio":                    unary("hum_ratio", "specific_hum", (*System).SpecificHumFromHumRatio),
	"hum_ratio_from_specific_hum":                    unary("specific_hum", "hum_ratio", (*System).HumRatioFromSpecificHum),
}

func TestHumRatioOverflowAndVapourAtPressure(t *testing.T) {
	huge := math.MaxFloat64
	got, err := SI.VapPresFromHumRatio(huge, huge)
	if err != nil || got != huge {
		t.Fatalf("overflowing product: got %g, %v", got, err)
	}
	_, err = IP.HumRatioFromVapPres(huge, huge)
	assertSystemError(t, err, ErrInconsistentInputs, "pressure")
}
