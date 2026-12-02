package psychro

import (
	"math"
	"testing"
)

func TestWetBulbProbeEqualEquationValueIsNotAbove(t *testing.T) {
	const dry, wet = 35.0, 30.0
	pws, err := SI.pws(wet, "t_dry_bulb")
	if err != nil {
		t.Fatal(err)
	}
	target, err := SI.wetBulbEquation(dry, wet, minHumRatio)
	if err != nil {
		t.Fatal(err)
	}
	above, err := SI.wetBulbProbeIsAbove(dry, wet, pws*0.5, target)
	if err != nil || above {
		t.Fatalf("equal equation value: above=%v, err=%v", above, err)
	}
	above, err = SI.wetBulbProbeIsAbove(dry, wet, pws, target)
	if err != nil || !above {
		t.Fatalf("equal pressures: above=%v, err=%v", above, err)
	}
}

func TestWetBulbExampleAndInconsistentInputs(t *testing.T) {
	wet, err := SI.TWetBulbFromRelHum(25, 0.5, 101325)
	if err != nil || math.Abs(wet-17.9) > 0.1 {
		t.Fatalf("doc example: wet=%g, err=%v", wet, err)
	}
	for _, s := range []*System{SI, IP} {
		for _, f := range []func(float64, float64, float64) (float64, error){
			s.HumRatioFromTWetBulb, s.RelHumFromTWetBulb, s.TDewPointFromTWetBulb,
		} {
			_, err := f(25, 26, s.stdPressure0)
			assertSystemError(t, err, ErrInconsistentInputs, "t_wet_bulb")
		}
	}
}

func TestOrderedDewPointWetBulbDryBulb(t *testing.T) {
	// Route P: a deterministic grid spans ice, water, humidity and pressure.
	for _, s := range []*System{SI, IP} {
		for _, celsius := range []float64{-40, -10, 0, 25, 50} {
			for _, rh := range []float64{0.1, 0.3, 0.5, 0.8, 1} {
				for _, pascals := range []float64{80000, 110000} {
					dry, pressure := celsius, pascals
					if s == IP {
						dry, pressure = float64(celsius*1.8)+32, pascals/6894.757293168
					}
					dew, dewErr := s.TDewPointFromRelHum(dry, rh)
					wet, wetErr := s.TWetBulbFromRelHum(dry, rh, pressure)
					if dewErr != nil || wetErr != nil || !(dew <= wet+1e-9 && wet <= dry+1e-9) {
						t.Fatalf("dry=%g rh=%g p=%g: dew=%g (%v), wet=%g (%v)", dry, rh, pressure, dew, dewErr, wet, wetErr)
					}
				}
			}
		}
	}
}
