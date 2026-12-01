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

// conversion is a temperature conversion, which exists for its own system only.
func conversion(own *System, input, output string, f func(float64) (float64, error)) entry {
	return unary(input, output, func(s *System, v float64) (float64, error) {
		if s != own {
			return 0, fmt.Errorf("no function %s to %s in this system", input, output)
		}
		return f(v)
	})
}

var calls = map[string]entry{
	"t_celsius_from_t_kelvin":     conversion(SI, "t_kelvin", "t_celsius", TCelsiusFromTKelvin),
	"t_kelvin_from_t_celsius":     conversion(SI, "t_celsius", "t_kelvin", TKelvinFromTCelsius),
	"t_fahrenheit_from_t_rankine": conversion(IP, "t_rankine", "t_fahrenheit", TFahrenheitFromTRankine),
	"t_rankine_from_t_fahrenheit": conversion(IP, "t_fahrenheit", "t_rankine", TRankineFromTFahrenheit),
	"sat_vap_pres":                unary("t_dry_bulb", "sat_vap_pres", (*System).SatVapPres),
	"vap_pres_from_rel_hum":       binary("t_dry_bulb", "rel_hum", "vap_pres", (*System).VapPresFromRelHum),
	"rel_hum_from_vap_pres":       binary("t_dry_bulb", "vap_pres", "rel_hum", (*System).RelHumFromVapPres),
	"vap_pres_from_t_dew_point":   unary("t_dew_point", "vap_pres", (*System).VapPresFromTDewPoint),
	"t_dew_point_from_vap_pres":   binary("t_dry_bulb", "vap_pres", "t_dew_point", (*System).TDewPointFromVapPres),
	"rel_hum_from_t_dew_point":    binary("t_dry_bulb", "t_dew_point", "rel_hum", (*System).RelHumFromTDewPoint),
	"t_dew_point_from_rel_hum":    binary("t_dry_bulb", "rel_hum", "t_dew_point", (*System).TDewPointFromRelHum),
	"hum_ratio_from_vap_pres":     binary("vap_pres", "pressure", "hum_ratio", (*System).HumRatioFromVapPres),
	"vap_pres_from_hum_ratio":     binary("hum_ratio", "pressure", "vap_pres", (*System).VapPresFromHumRatio),
	"specific_hum_from_hum_ratio": unary("hum_ratio", "specific_hum", (*System).SpecificHumFromHumRatio),
	"hum_ratio_from_specific_hum": unary("specific_hum", "hum_ratio", (*System).HumRatioFromSpecificHum),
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
