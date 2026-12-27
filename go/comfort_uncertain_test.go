package psychro

import (
	"errors"
	"math"
	"testing"
)

// Replay of the reference file of the Rust crate, read in place, at the tolerance of
// tests/comfort.rs (1e-8). Row: value, value, sd, sd, fit, expected standard deviation.
func TestComfortUncertainMatchesReferenceFile(t *testing.T) {
	table := map[string]func(a, b Measured, fit float64) (Result, error){
		"heat_index_f_u": HeatIndexFU, "wind_chill_f_u": WindChillFU,
		"wind_chill_c_u": WindChillCU, "humidex_u": HumidexU,
	}
	for name, f := range table {
		rows := comfortRows(t, name)
		if len(rows) < 20 {
			t.Fatalf("%s: %d rows", name, len(rows))
		}
		for _, r := range rows {
			got, err := f(Measured{r[0], r[2]}, Measured{r[1], r[3]}, r[4])
			if err != nil || !closeRel(got.StdDev, r[5], 1e-8) {
				t.Fatalf("%s%v: %v, %v", name, r, got.StdDev, err)
			}
		}
	}
}

func TestHeatIndexCUAddsFitInQuadrature(t *testing.T) {
	a, err := HeatIndexCU(Measured{35, 0.5}, Measured{0.6, 0.02}, 0)
	failIf(t, err)
	b, err := HeatIndexCU(Measured{35, 0.5}, Measured{0.6, 0.02}, 1.3)
	failIf(t, err)
	if !closeRel(b.StdDev, math.Hypot(a.StdDev, 1.3), 1e-12) {
		t.Fatalf("quadrature: %v %v", a.StdDev, b.StdDev)
	}
	plain, err := HeatIndexC(35, 0.6)
	failIf(t, err)
	if a.Value != plain {
		t.Fatalf("value %v want %v", a.Value, plain)
	}
}

func TestHumidexFromRHUMatchesFiniteDifferences(t *testing.T) {
	tc, h := 28.0, 0.55
	r, err := HumidexFromRHU(Measured{tc, 0.7}, Measured{h, 0.04}, 0)
	failIf(t, err)
	f := func(a, b float64) float64 {
		v, err := HumidexFromRH(a, b)
		failIf(t, err)
		return v
	}
	gt := (f(tc+1e-4, h) - f(tc-1e-4, h)) / 2e-4
	gh := (f(tc, h+1e-6) - f(tc, h-1e-6)) / 2e-6
	want := math.Hypot(gt*0.7, gh*0.04)
	if !closeRel(r.StdDev, want, 1e-5) || r.Value != f(tc, h) {
		t.Fatalf("%v want %v", r.StdDev, want)
	}
}

func TestComfortUncertainInvalidInputs(t *testing.T) {
	var sdErr *StdDevError
	if _, err := HeatIndexFU(Measured{90, 1}, Measured{0.85, 0.03}, -1); !errors.As(err, &sdErr) {
		t.Fatalf("negative fit: %v", err)
	}
	if _, err := HeatIndexCU(Measured{35, 1}, Measured{0.6, 0.03}, math.NaN()); !errors.As(err, &sdErr) {
		t.Fatalf("NaN fit: %v", err)
	}
	if _, err := HeatIndexFU(Measured{70, 1}, Measured{0.5, 0.03}, 0); !errors.Is(err, ErrOutOfRange) {
		t.Fatalf("below the fit: %v", err)
	}
	if _, err := WindChillFU(Measured{60, 1}, Measured{10, 1}, 0); !errors.Is(err, ErrOutOfRange) {
		t.Fatalf("wind chill: %v", err)
	}
	if _, err := WindChillCU(Measured{math.NaN(), 1}, Measured{10, 1}, 0); !errors.Is(err, ErrNonFinite) {
		t.Fatalf("NaN: %v", err)
	}
	if _, err := HumidexU(Measured{20, 1}, Measured{25, 1}, 0); !errors.Is(err, ErrInconsistentInputs) {
		t.Fatalf("dew point: %v", err)
	}
	if _, err := HumidexFromRHU(Measured{30, 1}, Measured{2, 0.1}, 0); !errors.Is(err, ErrOutOfRange) {
		t.Fatalf("rh 2: %v", err)
	}
}

func TestProcessUncertainForms(t *testing.T) {
	const p = 101_325.0
	m := func(v, s float64) Measured { return Measured{v, s} }
	plain, err := SI.MixStreams(1, 5, 0.004, 2, 25, 0.010, p)
	failIf(t, err)
	u, err := SI.MixStreamsU(m(1, 0.01), m(5, 0.2), m(0.004, 0.0002), m(2, 0.01), m(25, 0.2), m(0.010, 0.0002), p)
	failIf(t, err)
	if u.TDryBulb.Value != plain.TDryBulb || u.TDryBulb.StdDev <= 0 || u.HumRatio.StdDev <= 0 || u.Enthalpy.StdDev <= 0 {
		t.Fatalf("mix: %+v", u)
	}
	if !closeRel(u.DryAirFlow.StdDev, math.Hypot(0.01, 0.01), 1e-6) {
		t.Fatalf("flow sd %v", u.DryAirFlow.StdDev)
	}
	ex := Exact
	e, err := SI.MixStreamsU(ex(1), ex(5), ex(0.004), ex(2), ex(25), ex(0.010), p)
	failIf(t, err)
	if e.TDryBulb.StdDev != 0 {
		t.Fatalf("exact sd %v", e.TDryBulb.StdDev)
	}
	c, err := SI.CoilLoadsU(m(1, 0.01), m(30, 0.2), m(0.014, 0.0002), m(12, 0.2), m(0.0085, 0.0002), m(12, 0.5))
	failIf(t, err)
	if c.Total.StdDev <= 0 || c.CondensateFlow.StdDev <= 0 {
		t.Fatalf("coil: %+v", c)
	}
	if _, err := SI.CoilLoadsU(m(0, 0), m(30, 0.2), m(0.014, 0.0002), m(12, 0.2), m(0.0085, 0.0002), m(12, 0.5)); err == nil {
		t.Fatal("zero flow must fail")
	}
	var sdErr *StdDevError
	if _, err := SI.MixStreamsU(m(1, -1), m(5, 0.2), m(0.004, 0.0002), m(2, 0.01), m(25, 0.2), m(0.010, 0.0002), p); !errors.As(err, &sdErr) {
		t.Fatalf("negative sd: %v", err)
	}
}
