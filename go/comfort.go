package psychro

import (
	"math"

	"ricemath.com/psychro/internal/libm"
)

// Comfort indices. These functions port ricemath_psychro::comfort. Temperatures are in the unit
// named by the function, relative humidity is a fraction (0 to 1), and no function allocates on
// the success path.

const (
	mphInKmh   = 1.609_344
	hiMinTF    = 80.0
	hiMinRH    = 0.4
	wcMaxTF    = 50.0
	wcMinVMph  = 3.0
	kelvinZero = 273.15
)

// HumidexBand is the comfort band of a humidex value.
type HumidexBand int

// Bands of the humidex scale.
const (
	HumidexUnder20    HumidexBand = iota // Under 20: little discomfort.
	HumidexFrom20To29                    // 20 to under 30: some discomfort.
	HumidexFrom30To39                    // 30 to under 40: great discomfort.
	HumidexFrom40To45                    // 40 to 45: intense discomfort.
	HumidexOver45                        // Over 45: dangerous.
)

func comfortFinite(a, b namedInput) error { return checkFinite(a, b) }

func cToF(tC float64) float64 { return float64(tC*1.8) + 32.0 }

func hiArgs(t, rh float64, tName string) error {
	if err := comfortFinite(namedInput{tName, t}, namedInput{"rel_hum", rh}); err != nil {
		return err
	}
	return checkRelHum(rh)
}

func hiInRange(tF, rh float64) bool { return tF >= hiMinTF && rh >= hiMinRH }

func hiRangeErr(inRange bool, tName string, tOK bool) error {
	switch {
	case inRange:
		return nil
	case tOK:
		return &Error{Kind: OutOfRange, Input: "rel_hum"}
	default:
		return &Error{Kind: OutOfRange, Input: tName}
	}
}

func heatIndexFRaw(t, rh float64) float64 {
	r := rh * 100.0
	v := -42.379
	v += float64(2.049_015_23 * t)
	v += float64(10.143_331_27 * r)
	v -= float64(float64(0.224_755_41*t) * r)
	v -= float64(float64(0.006_837_83*t) * t)
	v -= float64(float64(0.054_817_17*r) * r)
	v += float64(float64(float64(0.001_228_74*t)*t) * r)
	v += float64(float64(float64(0.000_852_82*t)*r) * r)
	v -= float64(float64(float64(float64(0.000_001_99*t)*t)*r) * r)
	return v
}

func heatIndexCRaw(t, rh float64) float64 {
	const (
		c1 = -8.784_694_755_56
		c2 = 1.611_394_11
		c3 = 2.338_548_838_89
		c4 = -0.146_116_05
		c5 = -0.012_308_094
		c6 = -0.016_424_827_777_8
		c7 = 2.211_732e-3
		c8 = 7.2546e-4
		c9 = -3.582e-6
	)
	r := rh * 100.0
	v := c1
	v += float64(c2 * t)
	v += float64(c3 * r)
	v += float64(float64(c4*t) * r)
	v += float64(float64(c5*t) * t)
	v += float64(float64(c6*r) * r)
	v += float64(float64(float64(c7*t)*t) * r)
	v += float64(float64(float64(c8*t)*r) * r)
	v += float64(float64(float64(float64(c9*t)*t)*r) * r)
	return v
}

// HeatIndexF gives the heat index in degF. Inputs: air temperature in degF (80 or more) and
// relative humidity as a fraction (0.4 to 1). Errors: NonFinite, OutOfRange (the input names the argument).
func HeatIndexF(tF, relHum float64) (float64, error) {
	if err := hiArgs(tF, relHum, "t_f"); err != nil {
		return 0, err
	}
	if err := hiRangeErr(hiInRange(tF, relHum), "t_f", tF >= hiMinTF); err != nil {
		return 0, err
	}
	return finiteResult(heatIndexFRaw(tF, relHum), "t_f")
}

// finiteResult turns an overflow to infinity or NaN into a NonFinite error.
func finiteResult(x float64, name string) (float64, error) {
	if math.IsNaN(x) || math.IsInf(x, 0) {
		return 0, &Error{Kind: NonFinite, Input: name}
	}
	return x, nil
}

// HeatIndexC gives the heat index in degC with the Celsius coefficients. Inputs: air temperature
// in degC (26.67 or more, that is 80 degF) and relative humidity (0.4 to 1). Errors: NonFinite, OutOfRange.
func HeatIndexC(tC, relHum float64) (float64, error) {
	if err := hiArgs(tC, relHum, "t_c"); err != nil {
		return 0, err
	}
	tF := cToF(tC)
	if err := hiRangeErr(hiInRange(tF, relHum), "t_c", tF >= hiMinTF); err != nil {
		return 0, err
	}
	return finiteResult(heatIndexCRaw(tC, relHum), "t_c")
}

// HeatIndexFOrAir gives the heat index in degF, or the air temperature when the inputs lie outside the fit.
// Inputs: any finite degF, relative humidity 0 to 1. Errors: NonFinite, OutOfRange for relative humidity.
func HeatIndexFOrAir(tF, relHum float64) (float64, error) {
	if err := hiArgs(tF, relHum, "t_f"); err != nil {
		return 0, err
	}
	if hiInRange(tF, relHum) {
		return finiteResult(heatIndexFRaw(tF, relHum), "t_f")
	}
	return tF, nil
}

// HeatIndexCOrAir is HeatIndexFOrAir in degC. Errors: NonFinite, OutOfRange for relative humidity.
func HeatIndexCOrAir(tC, relHum float64) (float64, error) {
	if err := hiArgs(tC, relHum, "t_c"); err != nil {
		return 0, err
	}
	if hiInRange(cToF(tC), relHum) {
		return finiteResult(heatIndexCRaw(tC, relHum), "t_c")
	}
	return tC, nil
}

// HeatIndexInFittedRange reports whether the degF heat-index fit holds. NaN gives false.
func HeatIndexInFittedRange(tF, relHum float64) bool { return hiInRange(tF, relHum) }

func windChillRaw(t, v float64) float64 {
	p := libm.Pow(v, 0.16)
	r := 35.74
	r += float64(0.6215 * t)
	r -= float64(35.75 * p)
	r += float64(float64(0.4275*t) * p)
	return r
}

func wcRangeErr(tF, vMph float64, tName, vName string) error {
	if tF > wcMaxTF {
		return &Error{Kind: OutOfRange, Input: tName}
	}
	if vMph <= wcMinVMph {
		return &Error{Kind: OutOfRange, Input: vName}
	}
	return nil
}

func wcInRange(tF, vMph float64) bool { return tF <= wcMaxTF && vMph > wcMinVMph }

// WindChillF gives the wind chill in degF. Inputs: air temperature in degF (50 or less) and wind
// speed in mph (above 3). Errors: NonFinite, OutOfRange.
func WindChillF(tF, vMph float64) (float64, error) {
	if err := checkFinite(namedInput{"t_f", tF}, namedInput{"v_mph", vMph}); err != nil {
		return 0, err
	}
	if err := wcRangeErr(tF, vMph, "t_f", "v_mph"); err != nil {
		return 0, err
	}
	return windChillRaw(tF, vMph), nil
}

// WindChillFOrAir gives the wind chill in degF, or the air temperature outside the range. Errors: NonFinite.
func WindChillFOrAir(tF, vMph float64) (float64, error) {
	if err := checkFinite(namedInput{"t_f", tF}, namedInput{"v_mph", vMph}); err != nil {
		return 0, err
	}
	if wcInRange(tF, vMph) {
		return windChillRaw(tF, vMph), nil
	}
	return tF, nil
}

// WindChillC gives the wind chill in degC. Inputs: air temperature in degC and wind speed in km/h;
// the range is that of WindChillF after exact conversion (1 mph = 1.609344 km/h). Errors: NonFinite, OutOfRange.
func WindChillC(tC, vKmh float64) (float64, error) {
	if err := checkFinite(namedInput{"t_c", tC}, namedInput{"v_kmh", vKmh}); err != nil {
		return 0, err
	}
	tF, v := cToF(tC), vKmh/mphInKmh
	if err := wcRangeErr(tF, v, "t_c", "v_kmh"); err != nil {
		return 0, err
	}
	return (windChillRaw(tF, v) - 32.0) / 1.8, nil
}

// WindChillCOrAir gives the wind chill in degC, or the air temperature outside the range. Errors: NonFinite.
func WindChillCOrAir(tC, vKmh float64) (float64, error) {
	if err := checkFinite(namedInput{"t_c", tC}, namedInput{"v_kmh", vKmh}); err != nil {
		return 0, err
	}
	tF, v := cToF(tC), vKmh/mphInKmh
	if wcInRange(tF, v) {
		return (windChillRaw(tF, v) - 32.0) / 1.8, nil
	}
	return tC, nil
}

func humidexVapour(dewC float64) float64 {
	td := dewC + kelvinZero
	return 6.11 * libm.Exp(float64(5417.7530*(1.0/273.16-1.0/td)))
}

// Humidex gives the humidex in degC. Inputs: air temperature and dew point in degC.
// Errors: NonFinite; OutOfRange if the dew point is at or below -273.15; InconsistentInputs if it is above the air temperature.
func Humidex(tC, dewPointC float64) (float64, error) {
	if err := checkFinite(namedInput{"t_c", tC}, namedInput{"dew_point_c", dewPointC}); err != nil {
		return 0, err
	}
	if dewPointC <= -kelvinZero {
		return 0, &Error{Kind: OutOfRange, Input: "dew_point_c"}
	}
	if dewPointC > tC {
		return 0, &Error{Kind: InconsistentInputs, Input: "dew_point_c"}
	}
	return tC + float64(0.5555*(humidexVapour(dewPointC)-10.0)), nil
}

// HumidexFromRH gives the humidex from air temperature in degC and relative humidity (fraction),
// through the dew point of SI.TDewPointFromRelHum. Errors: those of that function and of Humidex.
func HumidexFromRH(tC, relHum float64) (float64, error) {
	dew, err := SI.TDewPointFromRelHum(tC, relHum)
	if err != nil {
		return 0, err
	}
	// The dew point can exceed the air temperature by rounding at a relative humidity of 1.
	return Humidex(tC, math.Min(dew, tC))
}

// HumidexBandOf gives the band of a humidex value. NaN gives HumidexUnder20.
func HumidexBandOf(h float64) HumidexBand {
	switch {
	case !(h >= 20.0):
		return HumidexUnder20
	case h < 30.0:
		return HumidexFrom20To29
	case h < 40.0:
		return HumidexFrom30To39
	case h <= 45.0:
		return HumidexFrom40To45
	default:
		return HumidexOver45
	}
}

// Single-precision forms. Each computes in float64 and rounds the result once to float32.
// The result is 32-bit for: HeatIndexF32, HeatIndexC32, HeatIndexFOrAir32, HeatIndexCOrAir32,
// HeatIndexInFittedRange32, WindChillF32, WindChillC32, WindChillFOrAir32, WindChillCOrAir32,
// Humidex32, HumidexFromRH32 and HumidexBand32.

func to32(v float64, err error) (float32, error) {
	if err != nil {
		return 0, err
	}
	return float32(v), nil
}

// HeatIndexF32 is HeatIndexF in single precision.
func HeatIndexF32(tF, relHum float32) (float32, error) {
	return to32(HeatIndexF(float64(tF), float64(relHum)))
}

// HeatIndexC32 is HeatIndexC in single precision.
func HeatIndexC32(tC, relHum float32) (float32, error) {
	return to32(HeatIndexC(float64(tC), float64(relHum)))
}

// HeatIndexFOrAir32 is HeatIndexFOrAir in single precision.
func HeatIndexFOrAir32(tF, relHum float32) (float32, error) {
	return to32(HeatIndexFOrAir(float64(tF), float64(relHum)))
}

// HeatIndexCOrAir32 is HeatIndexCOrAir in single precision.
func HeatIndexCOrAir32(tC, relHum float32) (float32, error) {
	return to32(HeatIndexCOrAir(float64(tC), float64(relHum)))
}

// HeatIndexInFittedRange32 is HeatIndexInFittedRange in single precision.
func HeatIndexInFittedRange32(tF, relHum float32) bool {
	return HeatIndexInFittedRange(float64(tF), float64(relHum))
}

// WindChillF32 is WindChillF in single precision.
func WindChillF32(tF, vMph float32) (float32, error) {
	return to32(WindChillF(float64(tF), float64(vMph)))
}

// WindChillC32 is WindChillC in single precision.
func WindChillC32(tC, vKmh float32) (float32, error) {
	return to32(WindChillC(float64(tC), float64(vKmh)))
}

// WindChillFOrAir32 is WindChillFOrAir in single precision.
func WindChillFOrAir32(tF, vMph float32) (float32, error) {
	return to32(WindChillFOrAir(float64(tF), float64(vMph)))
}

// WindChillCOrAir32 is WindChillCOrAir in single precision.
func WindChillCOrAir32(tC, vKmh float32) (float32, error) {
	return to32(WindChillCOrAir(float64(tC), float64(vKmh)))
}

// Humidex32 is Humidex in single precision.
func Humidex32(tC, dewPointC float32) (float32, error) {
	return to32(Humidex(float64(tC), float64(dewPointC)))
}

// HumidexFromRH32 is HumidexFromRH in single precision.
func HumidexFromRH32(tC, relHum float32) (float32, error) {
	return to32(HumidexFromRH(float64(tC), float64(relHum)))
}

// HumidexBand32 is HumidexBandOf in single precision.
func HumidexBand32(h float32) HumidexBand { return HumidexBandOf(float64(h)) }
