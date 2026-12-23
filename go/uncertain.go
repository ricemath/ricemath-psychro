package psychro

import (
	"math"
	"strconv"
)

// This file is the public side of the numbers with an uncertainty: a plain function F has the
// function FU (one Measured for each input, in the order of F) and the function FPropagate (slices
// and a correlation matrix). The plain functions do not change. The derivatives are in
// uncertain_engine.go, a port of src/uncertain.rs.

// Measured is a measured number: a value and its standard deviation (same unit as the value; for a
// temperature the standard deviation is a difference). A StdDev of 0 is an exact input.
type Measured struct {
	Value  float64
	StdDev float64
}

// NewMeasured returns a measured number. The standard deviation must be finite and not negative.
func NewMeasured(value, stdDev float64) (Measured, error) {
	if err := checkStdDev("", stdDev); err != nil {
		return Measured{}, err
	}
	return Measured{Value: value, StdDev: stdDev}, nil
}

// Exact returns a number without uncertainty (standard deviation 0).
func Exact(value float64) Measured { return Measured{Value: value} }

// WarningKind says what a warning is about.
type WarningKind int

// NearLimit means that nominal +/- 2 standard deviations of an input leaves its range, or that the
// nominal point is within 2 standard deviations of a seam (a corner).
const NearLimit WarningKind = iota

// Warning names the input, or the seam, that is near its limit. It is not an error.
type Warning struct {
	Kind  WarningKind
	Input string
}

func (w Warning) String() string { return "near_limit: " + w.Input }

// Result is a number with an uncertainty. An output that is not available has NaN in Value and
// StdDev and the reason in Err (an *UnavailableError).
type Result struct {
	Value   float64   // The value; its bits are those of the plain function.
	StdDev  float64   // In the unit of the value.
	Grad    []float64 // Partial derivatives of the value for each input, in the order of the plain function.
	Warning *Warning  // The near_limit warning, nil when there is none. It is never silent.
	Err     error     // Not nil when the output is not available.
}

// Gradient returns the partial derivatives. At a corner they are multiplied by (u + s) / u so that
// the gradient and StdDev agree.
func (r Result) Gradient() []float64 { return r.Grad }

// String shows value, standard deviation and the warning, or the reason for an unavailable output.
func (r Result) String() string {
	if r.Err != nil {
		return r.Err.Error()
	}
	text := strconv.FormatFloat(r.Value, 'g', -1, 64) + " +/- " + strconv.FormatFloat(r.StdDev, 'g', -1, 64)
	if r.Warning != nil {
		text += " (warning: " + r.Warning.String() + ")"
	}
	return text
}

// MoistAirU is the state of moist air with an uncertainty for each field (see MoistAir).
type MoistAirU struct {
	HumRatio, TWetBulb, TDewPoint, RelHum                         Result
	VapPres, MoistAirEnthalpy, MoistAirVolume, DegreeOfSaturation Result
}

// StdDevError means a standard deviation is negative, infinite or NaN.
type StdDevError struct {
	Input string // The input, or an empty text for NewMeasured.
}

func (e *StdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// CorrelationError means the correlation matrix is not square, not symmetric, has a diagonal other
// than 1, or is not positive semidefinite.
type CorrelationError struct {
	Reason string
}

func (e *CorrelationError) Error() string { return "correlation matrix " + e.Reason }

// UnavailableError means an output is not available (a jump at a seam). A function with one output,
// or with no output left, returns it as its error.
type UnavailableError struct {
	Reason string
}

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

func checkStdDev(input string, sd float64) error {
	if math.IsNaN(sd) || math.IsInf(sd, 0) || sd < 0.0 {
		return &StdDevError{Input: input}
	}
	return nil
}

// plainFn calls the plain function with the values of the inputs.
type plainFn func(s *System, x []float64) (float64, error)

type funcSpec struct {
	args  []string
	plain plainFn
}

func (s *System) propagate(name string, values, stdDevs []float64, corr [][]float64) (analysis, float64, error) {
	spec, ok := uncertainSpecs[name]
	if !ok || len(values) != len(spec.args) || len(stdDevs) != len(spec.args) {
		return analysis{}, 0, &Error{Kind: InconsistentInputs, Input: "values"}
	}
	value, err := spec.plain(s, values)
	if err != nil {
		return analysis{}, 0, err
	}
	a, err := s.analyze(name, spec.args, values, stdDevs, corr)
	return a, value, err
}

func (s *System) scalarP(name string, values, stdDevs []float64, corr [][]float64) (Result, error) {
	a, value, err := s.propagate(name, values, stdDevs, corr)
	if err != nil {
		return Result{}, err
	}
	r := a.result(0, value, len(values))
	if r.Err != nil {
		return Result{}, r.Err
	}
	return r, nil
}

func (s *System) scalarU(name string, in ...Measured) (Result, error) {
	values, sds := split(in)
	return s.scalarP(name, values, sds, nil)
}

func split(in []Measured) (values, stdDevs []float64) {
	for _, m := range in {
		values = append(values, m.Value)
		stdDevs = append(stdDevs, m.StdDev)
	}
	return values, stdDevs
}

func (a *analysis) result(k int, value float64, n int) Result {
	o := a[k]
	if o.reason != "" {
		return Result{Value: math.NaN(), StdDev: math.NaN(), Err: &UnavailableError{Reason: o.reason}}
	}
	return Result{Value: value, StdDev: o.stdDev, Grad: append([]float64(nil), o.gradient[:n]...), Warning: o.warning}
}

func (s *System) calcP(name string, values, stdDevs []float64, corr [][]float64) (MoistAirU, error) {
	a, _, err := s.propagate(name, values, stdDevs, corr)
	if err != nil {
		return MoistAirU{}, err
	}
	var plain MoistAir
	switch name {
	case "calc_from_rel_hum":
		plain, err = s.CalcFromRelHum(values[0], values[1], values[2])
	case "calc_from_t_dew_point":
		plain, err = s.CalcFromTDewPoint(values[0], values[1], values[2])
	default:
		plain, err = s.CalcFromTWetBulb(values[0], values[1], values[2])
	}
	if err != nil {
		return MoistAirU{}, err
	}
	return MoistAirU{
		HumRatio: a.result(0, plain.HumRatio, 3), TWetBulb: a.result(1, plain.TWetBulb, 3),
		TDewPoint: a.result(2, plain.TDewPoint, 3), RelHum: a.result(3, plain.RelHum, 3),
		VapPres: a.result(4, plain.VapPres, 3), MoistAirEnthalpy: a.result(5, plain.MoistAirEnthalpy, 3),
		MoistAirVolume: a.result(6, plain.MoistAirVolume, 3), DegreeOfSaturation: a.result(7, plain.DegreeOfSaturation, 3),
	}, nil
}

func (s *System) calcU(name string, in ...Measured) (MoistAirU, error) {
	values, sds := split(in)
	return s.calcP(name, values, sds, nil)
}

// CalcFromRelHumU is CalcFromRelHum with an uncertainty for each field. A field that is not
// available (the wet bulb near freezing) has Err set; the other fields are normal.
func (s *System) CalcFromRelHumU(tDryBulb, relHum, pressure Measured) (MoistAirU, error) {
	return s.calcU("calc_from_rel_hum", tDryBulb, relHum, pressure)
}

// CalcFromTDewPointU is CalcFromTDewPoint with an uncertainty for each field.
func (s *System) CalcFromTDewPointU(tDryBulb, tDewPoint, pressure Measured) (MoistAirU, error) {
	return s.calcU("calc_from_t_dew_point", tDryBulb, tDewPoint, pressure)
}

// CalcFromTWetBulbU is CalcFromTWetBulb with an uncertainty for each field.
func (s *System) CalcFromTWetBulbU(tDryBulb, tWetBulb, pressure Measured) (MoistAirU, error) {
	return s.calcU("calc_from_t_wet_bulb", tDryBulb, tWetBulb, pressure)
}

// CalcFromRelHumPropagate takes slices of values and standard deviations and a correlation matrix
// (nil is the identity).
func (s *System) CalcFromRelHumPropagate(values, stdDevs []float64, corr [][]float64) (MoistAirU, error) {
	return s.calcP("calc_from_rel_hum", values, stdDevs, corr)
}

// CalcFromTDewPointPropagate takes slices and a correlation matrix (nil is the identity).
func (s *System) CalcFromTDewPointPropagate(values, stdDevs []float64, corr [][]float64) (MoistAirU, error) {
	return s.calcP("calc_from_t_dew_point", values, stdDevs, corr)
}

// CalcFromTWetBulbPropagate takes slices and a correlation matrix (nil is the identity).
func (s *System) CalcFromTWetBulbPropagate(values, stdDevs []float64, corr [][]float64) (MoistAirU, error) {
	return s.calcP("calc_from_t_wet_bulb", values, stdDevs, corr)
}

// The temperature conversions have no System: each shifts by a fixed offset, so the standard
// deviation does not change.

func shiftU(input string, plain func(float64) (float64, error), m Measured) (Result, error) {
	v, err := plain(m.Value)
	if err != nil {
		return Result{}, err
	}
	if err := checkStdDev(input, m.StdDev); err != nil {
		return Result{}, err
	}
	return Result{Value: v, StdDev: m.StdDev, Grad: []float64{1}}, nil
}

// TKelvinFromTCelsiusU is TKelvinFromTCelsius with an uncertainty.
func TKelvinFromTCelsiusU(t Measured) (Result, error) {
	return shiftU("t_celsius", TKelvinFromTCelsius, t)
}

// TCelsiusFromTKelvinU is TCelsiusFromTKelvin with an uncertainty.
func TCelsiusFromTKelvinU(t Measured) (Result, error) {
	return shiftU("t_kelvin", TCelsiusFromTKelvin, t)
}

// TRankineFromTFahrenheitU is TRankineFromTFahrenheit with an uncertainty.
func TRankineFromTFahrenheitU(t Measured) (Result, error) {
	return shiftU("t_fahrenheit", TRankineFromTFahrenheit, t)
}

// TFahrenheitFromTRankineU is TFahrenheitFromTRankine with an uncertainty.
func TFahrenheitFromTRankineU(t Measured) (Result, error) {
	return shiftU("t_rankine", TFahrenheitFromTRankine, t)
}

func shiftPropagate(input string, plain func(float64) (float64, error), values, stdDevs []float64, corr [][]float64) (Result, error) {
	if len(values) != 1 || len(stdDevs) != 1 {
		return Result{}, &Error{Kind: InconsistentInputs, Input: "values"}
	}
	r, err := shiftU(input, plain, Measured{Value: values[0], StdDev: stdDevs[0]})
	if err != nil {
		return Result{}, err
	}
	if corr != nil {
		if err := checkCorrelation(corr, 1); err != nil {
			return Result{}, err
		}
	}
	return r, nil
}

// TKelvinFromTCelsiusPropagate is the slice form of TKelvinFromTCelsiusU.
func TKelvinFromTCelsiusPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return shiftPropagate("t_celsius", TKelvinFromTCelsius, values, stdDevs, corr)
}

// TCelsiusFromTKelvinPropagate is the slice form of TCelsiusFromTKelvinU.
func TCelsiusFromTKelvinPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return shiftPropagate("t_kelvin", TCelsiusFromTKelvin, values, stdDevs, corr)
}

// TRankineFromTFahrenheitPropagate is the slice form of TRankineFromTFahrenheitU.
func TRankineFromTFahrenheitPropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return shiftPropagate("t_fahrenheit", TRankineFromTFahrenheit, values, stdDevs, corr)
}

// TFahrenheitFromTRankinePropagate is the slice form of TFahrenheitFromTRankineU.
func TFahrenheitFromTRankinePropagate(values, stdDevs []float64, corr [][]float64) (Result, error) {
	return shiftPropagate("t_rankine", TFahrenheitFromTRankine, values, stdDevs, corr)
}
