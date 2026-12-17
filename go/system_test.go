package psychro

import (
	"errors"
	"math"
	"testing"
)

func assertSystemError(t *testing.T, err error, kind *Error, input string) {
	t.Helper()
	var got *Error
	if !errors.As(err, &got) || got.Kind != kind.Kind || got.Input != input {
		t.Fatalf("error = %v, want %v on %s", err, kind.Kind, input)
	}
}

func TestBisectErrorsStepsOverflowAndExamples(t *testing.T) {
	_, err := bisect(0, 100, 3, "x", func(x float64) (bool, error) { return x >= 10, nil })
	assertSystemError(t, err, ErrNoConvergence, "x")
	want := &Error{Kind: OutOfRange, Input: "x"}
	_, err = bisect(0, 100, maxIterations, "y", func(float64) (bool, error) { return false, want })
	if !errors.Is(err, want) {
		t.Fatalf("error = %v, want original %v", err, want)
	}
	for _, tc := range []struct{ lo, hi, step, want, tolerance float64 }{
		{0, 100, 33.3, 33.3, 1e-13},
		{0.5 * math.MaxFloat64, math.MaxFloat64, 0.75 * math.MaxFloat64, math.Float64frombits(math.Float64bits(0.75*math.MaxFloat64) - 1), 0},
	} {
		root, stepErr := bisect(tc.lo, tc.hi, maxIterations, "x", func(x float64) (bool, error) { return x >= tc.step, nil })
		if stepErr != nil || math.Abs(root-tc.want) > tc.tolerance {
			t.Fatalf("step %g: root = %g, error = %v", tc.step, root, stepErr)
		}
	}
	dew, err := SI.TDewPointFromRelHum(25, 0.5)
	if err != nil || math.Abs(dew-13.86) >= 0.01 {
		t.Fatalf("dew = %g, error = %v", dew, err)
	}
	_, err = SI.TDewPointFromRelHum(25, 1.5)
	assertSystemError(t, err, ErrOutOfRange, "rel_hum")
	_, err = SI.VapPresFromRelHum(20, 1.5)
	if err.Error() != "input `rel_hum` is out of range" || floorHumRatio(0) != minHumRatio {
		t.Fatal(err)
	}
	_, err = nameInput(0, checkPressure(0), "pressure", "rel_hum")
	assertSystemError(t, err, ErrOutOfRange, "rel_hum")
	_, err = SI.SatVapPres(math.NaN())
	assertSystemError(t, err, ErrNonFinite, "t_dry_bulb")
	_, err = IP.TDewPointFromRelHum(77, 1.5)
	assertSystemError(t, err, ErrOutOfRange, "rel_hum")
}

func requireSystemSuccess(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}
