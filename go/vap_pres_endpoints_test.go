package psychro

import (
	"math"
	"strconv"
	"strings"
	"testing"
)

// Given independent endpoint evidence, both widths agree bitwise and reject the next outside value.
func TestRoundedVapPresEndpoints(t *testing.T) {
	for _, line := range strings.Split(string(repoFile(t, "tests/sverif/generated/vap_pres_ends.tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		c := strings.Split(line, "\t")
		temp, err := strconv.ParseFloat(c[2], 64)
		requireSystemSuccess(t, err)
		want, err := strconv.ParseFloat(c[3], 64)
		requireSystemSuccess(t, err)
		s, narrow := SI, SI32
		if c[0] == "ip" {
			s, narrow = IP, IP32
		}
		if c[1] == "f64" {
			got, err := s.SatVapPres(temp)
			requireSystemSuccess(t, err)
			if math.Float64bits(got) != math.Float64bits(want) {
				t.Fatalf("%s: %g", line, got)
			}
			_, err = s.TDewPointFromVapPres(s.tMax, want)
			requireSystemSuccess(t, err)
			direction := math.Inf(1)
			if temp == s.tMin {
				direction = math.Inf(-1)
			}
			_, err = s.TDewPointFromVapPres(s.tMax, math.Nextafter(want, direction))
			assertSystemError(t, err, ErrOutOfRange, "vap_pres")
			_, err = s.TDewPointFromVapPres(s.tMax, math.Nextafter(want, -direction))
			requireSystemSuccess(t, err)
		} else {
			got, err := narrow.SatVapPres(float32(temp))
			requireSystemSuccess(t, err)
			if math.Float32bits(got) != math.Float32bits(float32(want)) {
				t.Fatalf("%s: %g", line, got)
			}
			_, err = narrow.TDewPointFromVapPres(float32(s.tMax), float32(want))
			requireSystemSuccess(t, err)
			direction := float32(math.Inf(1))
			if temp == s.tMin {
				direction = float32(math.Inf(-1))
			}
			_, err = narrow.TDewPointFromVapPres(float32(s.tMax), math.Nextafter32(float32(want), direction))
			assertSystemError(t, err, ErrOutOfRange, "vap_pres")
			_, err = narrow.TDewPointFromVapPres(float32(s.tMax), math.Nextafter32(float32(want), -direction))
			requireSystemSuccess(t, err)
		}
	}
}

// Given saturated upper endpoints, humidity conversion must preserve an invertible state.
func TestSaturatedUpperEndpointHumidityRoundTrip(t *testing.T) {
	for _, s := range []*System{SI, IP} {
		pw, err := s.SatVapPres(s.tMax)
		requireSystemSuccess(t, err)
		pressure := 2 * pw
		hum, err := s.SatHumRatio(s.tMax, pressure)
		requireSystemSuccess(t, err)
		_, err = s.TDewPointFromHumRatio(s.tMax, hum, pressure)
		requireSystemSuccess(t, err)
		_, err = s.TWetBulbFromHumRatio(s.tMax, hum, pressure)
		requireSystemSuccess(t, err)
	}
}

// Given fixed total pressures, endpoint humidity ratios stay invertible while the next upper ratio is rejected.
func TestFixedPressureEndpointHumidityRoundTrip(t *testing.T) {
	for _, s := range []*System{SI, IP} {
		pressure := 10_000_000.0
		if s == IP {
			pressure = 2_000
		}
		for _, end := range []float64{s.tMin, s.tMax} {
			hum, err := s.SatHumRatio(end, pressure)
			requireSystemSuccess(t, err)
			_, err = s.TDewPointFromHumRatio(s.tMax, hum, pressure)
			requireSystemSuccess(t, err)
			_, err = s.TWetBulbFromHumRatio(s.tMax, hum, pressure)
			requireSystemSuccess(t, err)
			if end == s.tMax {
				_, err = s.TDewPointFromHumRatio(s.tMax, math.Nextafter(hum, math.Inf(1)), pressure)
				assertSystemError(t, err, ErrOutOfRange, "hum_ratio")
			}
		}
	}
}
