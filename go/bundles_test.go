package psychro

import (
	"math"
	"os"
	"regexp"
	"testing"
)

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	all := map[string]bool{}
	for _, unit := range []string{"si", "ip"} {
		source, err := os.ReadFile("../src/" + unit + ".rs")
		requireSystemSuccess(t, err)
		names := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)\(`).FindAllSubmatch(source, -1)
		own := map[string]bool{}
		for _, match := range names {
			name := string(match[1])
			own[name] = true
			all[name] = true
			if _, ok := calls[name]; !ok {
				t.Errorf("%s.%s missing from calls", unit, name)
			}
		}
		for name := range calls {
			if unit == "si" && (name == "t_fahrenheit_from_t_rankine" || name == "t_rankine_from_t_fahrenheit") {
				continue
			}
			if unit == "ip" && (name == "t_celsius_from_t_kelvin" || name == "t_kelvin_from_t_celsius") {
				continue
			}
			if !own[name] {
				t.Errorf("calls has no Rust counterpart: %s.%s", unit, name)
			}
		}
	}
	if len(all) != len(calls) {
		t.Fatalf("Rust names %d, calls %d", len(all), len(calls))
	}
}

func TestBundleFieldsEqualParts(t *testing.T) {
	for _, s := range []*System{SI, IP} {
		for _, temp := range []float64{-60, 0, 25, 60} {
			dry, pressure := temp, 101325.0
			if s == IP {
				dry, pressure = temp*9/5+32, 14.696
			}
			for _, rh := range []float64{0, 0.5, 1} {
				w, err := s.HumRatioFromRelHum(dry, rh, pressure)
				requireSystemSuccess(t, err)
				wet, err := s.TWetBulbFromHumRatio(dry, w, pressure)
				requireSystemSuccess(t, err)
				dew, err := s.TDewPointFromHumRatio(dry, w, pressure)
				requireSystemSuccess(t, err)
				for name, input := range map[string]float64{"calc_from_rel_hum": rh, "calc_from_t_wet_bulb": wet, "calc_from_t_dew_point": dew} {
					e := calls[name]
					got, err := e.call(s, []float64{dry, input, pressure})
					requireSystemSuccess(t, err)
					ratio := got[0]
					expected := []struct {
						value float64
						err   error
					}{}
					add := func(v float64, err error) {
						expected = append(expected, struct {
							value float64
							err   error
						}{v, err})
					}
					switch name {
					case "calc_from_rel_hum":
						add(s.HumRatioFromRelHum(dry, input, pressure))
					case "calc_from_t_wet_bulb":
						add(s.HumRatioFromTWetBulb(dry, input, pressure))
					default:
						add(s.HumRatioFromTDewPoint(input, pressure))
					}
					if name == "calc_from_t_wet_bulb" {
						add(input, nil)
					} else {
						add(s.TWetBulbFromHumRatio(dry, ratio, pressure))
					}
					if name == "calc_from_t_dew_point" {
						add(input, nil)
					} else {
						add(s.TDewPointFromHumRatio(dry, ratio, pressure))
					}
					if name == "calc_from_rel_hum" {
						add(input, nil)
					} else {
						add(s.RelHumFromHumRatio(dry, ratio, pressure))
					}
					add(s.VapPresFromHumRatio(ratio, pressure))
					add(s.MoistAirEnthalpy(dry, ratio))
					add(s.MoistAirVolume(dry, ratio, pressure))
					add(s.DegreeOfSaturation(dry, ratio, pressure))
					for i, want := range expected {
						requireSystemSuccess(t, want.err)
						if math.Float64bits(got[i]) != math.Float64bits(want.value) {
							t.Errorf("%s %s: %g != %g", name, e.outputs[i], got[i], want.value)
						}
					}
				}
			}
		}
	}
}

func TestAtmPressureBounds(t *testing.T) {
	got, err := SI.StandardAtmPressure(0)
	requireSystemSuccess(t, err)
	if got != 101325 {
		t.Fatalf("sea-level pressure: %g", got)
	}
	for _, s := range []*System{SI, IP} {
		_, err := s.StandardAtmPressure(2 / s.stdPressureK)
		assertSystemError(t, err, ErrOutOfRange, "altitude")
		got, err := s.StandardAtmPressure(1 / s.stdPressureK)
		requireSystemSuccess(t, err)
		if got != 0 {
			t.Fatalf("zero base: %g", got)
		}
	}
}
