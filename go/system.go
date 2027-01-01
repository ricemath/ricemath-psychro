package psychro

import (
	"errors"
	"math"

	"ricemath.com/psychro/internal/libm"
)

const (
	minHumRatio    = 1.0e-7
	molarMassRatio = 0.621_945
	volumeFactor   = 1.607_858
	bracketWidth   = 1.0e-14
	maxIterations  = 200
)

type (
	lnPws      struct{ inverse, constant, linear, square, cube, fourth, log float64 }
	wetBulbSet struct{ a, b, c, d, e float64 }
)

// System holds the constants of a unit system. Use SI or IP for calculations.
type System struct {
	pwsMin, pwsMax                                               float64
	zeroOffset, rDa, tMin, tMax, tTriple, tFreeze                float64
	ice, water                                                   lnPws
	wetBulbAbove, wetBulbBelow                                   wetBulbSet
	pressureFactor, enthalpyScale, cpAir, latentHeat, cpVapour   float64
	stdPressure0, stdPressureK, stdTemperature0, stdTemperatureK float64
	lapseHalf, scaleHeightR, scaleHeightG                        float64
}

// SI uses degrees Celsius, Pa, kg, m and J.
var SI = &System{
	// BEGIN GENERATED SI ENDPOINTS
	// tools/sverif/vap_pres_ends.py; Model.pws, 50 digits.
	pwsMin: 0.001405102123874165, pwsMax: 1555073.7456362108,
	// END GENERATED SI ENDPOINTS
	zeroOffset: 273.15, rDa: 287.042, tMin: -100.0, tMax: 200.0, tTriple: 0.01, tFreeze: 0.0,
	ice:          lnPws{-5.674_535_9e+03, 6.392_524_7, -9.677_843e-03, 6.221_570_1e-07, 2.074_782_5e-09, -9.484_024e-13, 4.163_501_9},
	water:        lnPws{-5.800_220_6e+03, 1.391_499_3, -4.864_023_9e-02, 4.176_476_8e-05, -1.445_209_3e-08, 0.0, 6.545_967_3},
	wetBulbAbove: wetBulbSet{2501.0, 2.326, 1.006, 1.86, 4.186}, wetBulbBelow: wetBulbSet{2830.0, 0.24, 1.006, 1.86, 2.1},
	pressureFactor: 1.0, enthalpyScale: 1000.0, cpAir: 1.006, latentHeat: 2501.0, cpVapour: 1.86,
	stdPressure0: 101_325.0, stdPressureK: 2.255_77e-05, stdTemperature0: 15.0, stdTemperatureK: 0.0065,
	lapseHalf: 0.0065, scaleHeightR: 287.055, scaleHeightG: 9.807,
}

// IP uses degrees Fahrenheit, psi, lb, ft and Btu.
var IP = &System{
	// BEGIN GENERATED IP ENDPOINTS
	// tools/sverif/vap_pres_ends.py; Model.pws, 50 digits.
	pwsMin: 2.0379258473778733e-07, pwsMax: 225.54421926473847,
	// END GENERATED IP ENDPOINTS
	zeroOffset: 459.67, rDa: 53.350, tMin: -148.0, tMax: 392.0, tTriple: 32.018, tFreeze: 32.0,
	ice:          lnPws{-1.021_416_5e+04, -4.893_242_8, -5.376_579_4e-03, 1.920_237_7e-07, 3.557_583_2e-10, -9.034_468_8e-14, 4.163_501_9},
	water:        lnPws{-1.044_039_7e+04, -1.129_465_0e+01, -2.702_235_5e-02, 1.289_036_0e-05, -2.478_068_1e-09, 0.0, 6.545_967_3},
	wetBulbAbove: wetBulbSet{1093.0, 0.556, 0.240, 0.444, 1.0}, wetBulbBelow: wetBulbSet{1220.0, 0.04, 0.240, 0.444, 0.48},
	pressureFactor: 144.0, enthalpyScale: 1.0, cpAir: 0.240, latentHeat: 1061.0, cpVapour: 0.444,
	stdPressure0: 14.696, stdPressureK: 6.8754e-06, stdTemperature0: 59.0, stdTemperatureK: 0.003_566_20,
	lapseHalf: 0.0036, scaleHeightR: 53.351, scaleHeightG: 1.0,
}

type namedInput struct {
	name  string
	value float64
}

func checkFinite(inputs ...namedInput) error {
	for _, in := range inputs {
		if math.IsNaN(in.value) || math.IsInf(in.value, 0) {
			return &Error{Kind: NonFinite, Input: in.name}
		}
	}
	return nil
}

func checkPressure(p float64) error                 { return checkRange(!(p <= 0), "pressure") }
func checkNotNegative(name string, v float64) error { return checkRange(!(v < 0), name) }
func checkRelHum(r float64) error                   { return checkRange(r >= 0 && r <= 1, "rel_hum") }

func checkRange(valid bool, name string) error {
	if !valid {
		return &Error{Kind: OutOfRange, Input: name}
	}
	return nil
}

func finiteResult(value float64, input string) (float64, error) {
	if math.IsNaN(value) || math.IsInf(value, 0) {
		return 0, &Error{Kind: OutOfRange, Input: input}
	}
	return value, nil
}
func floorHumRatio(humRatio float64) float64 { return math.Max(humRatio, minHumRatio) }
func nameInput(value float64, err error, from, to string) (float64, error) {
	var e *Error
	if errors.As(err, &e) && e.Input == from {
		return 0, &Error{Kind: e.Kind, Input: to}
	}
	return value, err
}

func shift(name string, value, delta float64) (float64, error) {
	if err := checkFinite(namedInput{name, value}); err != nil {
		return 0, err
	}
	// delta is a decimal with two places; add back the part a binary float loses, so that the
	// cancellation near the zero of the scale follows the decimal offset (finding F6).
	// Only where the sum is tiny against delta; elsewhere the plain sum is kept.
	sum := float64(value + delta)
	if math.Abs(sum) > math.Abs(delta)*1e-12 {
		return finiteResult(sum, name)
	}
	hundredths := math.Round(delta * 100.0)
	low := math.FMA(delta, -100.0, hundredths) / 100.0
	virtual := float64(sum - value)
	rounding := float64(value-float64(sum-virtual)) + float64(delta-virtual)
	result := float64(sum + float64(rounding+low))
	if math.IsInf(result, 0) || math.IsNaN(result) {
		result = sum
	}
	return finiteResult(result, name)
}

func bisect(lo, hi float64, maxIterations uint32, input string, atOrAbove func(float64) (bool, error)) (float64, error) {
	for range maxIterations {
		mid := 0.5 * (lo + hi)
		if math.IsInf(mid, 0) || math.IsNaN(mid) {
			mid = float64(0.5*lo) + float64(0.5*hi)
		}
		if hi-lo <= bracketWidth || mid <= lo || mid >= hi {
			return mid, nil
		}
		above, err := atOrAbove(mid)
		if err != nil {
			return 0, err
		}
		if above {
			hi = mid
		} else {
			lo = mid
		}
	}
	return 0, &Error{Kind: NoConvergence, Input: input}
}

func (c lnPws) lnPws(t float64) float64 {
	poly := float64(t * (c.linear + float64(t*(c.square+float64(t*(c.cube+float64(t*c.fourth)))))))
	return c.inverse/t + c.constant + poly + float64(c.log*libm.Log(t))
}

func (s *System) pwsUnchecked(t float64) float64 {
	if t == s.tMin {
		return s.pwsMin
	}
	if t == s.tMax {
		return s.pwsMax
	}
	c := s.water
	if t < s.tTriple {
		c = s.ice
	}
	return libm.Exp(c.lnPws(t + s.zeroOffset))
}

func (s *System) pws(t float64, name string) (float64, error) {
	if t < s.tMin || t > s.tMax {
		return 0, &Error{Kind: OutOfRange, Input: name}
	}
	return s.pwsUnchecked(t), nil
}
