package psychro

import (
	"math"
	"os"
	"regexp"
	"strings"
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
	r := &replayer{t: t, table: calls}
	for _, unit := range []string{"si", "ip"} {
		for _, temp := range []float64{-60, 0, 25, 60} {
			dry, pressure := temp, 101325.0
			if unit == "ip" {
				dry, pressure = temp*9/5+32, 14.696
			}
			for name, moisture := range map[string]string{"calc_from_rel_hum": "rel_hum", "calc_from_t_wet_bulb": "t_wet_bulb", "calc_from_t_dew_point": "t_dew_point"} {
				input := dry - 5
				if moisture == "rel_hum" {
					input = 0.5
				}
				args := map[string]float64{"t_dry_bulb": dry, "pressure": pressure, moisture: input}
				ratio, err := r.call(unit, "hum_ratio_from_"+strings.TrimPrefix(name, "calc_from_"), args)
				requireSystemSuccess(t, err)
				args["hum_ratio"] = ratio["hum_ratio"]
				got, err := r.call(unit, name, args)
				requireSystemSuccess(t, err)
				for _, output := range calls[name].outputs {
					want := args[output]
					if output != moisture && output != "hum_ratio" {
						part := output
						if output == "t_wet_bulb" || output == "t_dew_point" || output == "rel_hum" || output == "vap_pres" {
							part += "_from_hum_ratio"
						}
						values, err := r.call(unit, part, args)
						requireSystemSuccess(t, err)
						want = values[output]
					}
					if math.Float64bits(got[output]) != math.Float64bits(want) {
						t.Errorf("%s.%s %s: %g != %g", unit, name, output, got[output], want)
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
