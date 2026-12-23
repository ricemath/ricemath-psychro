package psychro

import (
	"bytes"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

const refTol = 1e-9

func mustMeasured(t *testing.T, v, sd float64) Measured {
	t.Helper()
	m, err := NewMeasured(v, sd)
	if err != nil {
		t.Fatal(err)
	}
	return m
}

func floats(t *testing.T, text string) []float64 {
	t.Helper()
	parts := strings.Split(text, ",")
	out := make([]float64, 0, len(parts))
	for _, f := range parts {
		v, err := strconv.ParseFloat(f, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, v)
	}
	return out
}

func fieldOf(st *MoistAirU, name string) Result {
	fields := map[string]Result{
		"hum_ratio": st.HumRatio, "t_wet_bulb": st.TWetBulb, "t_dew_point": st.TDewPoint, "rel_hum": st.RelHum,
		"vap_pres": st.VapPres, "moist_air_enthalpy": st.MoistAirEnthalpy, "moist_air_volume": st.MoistAirVolume,
		"degree_of_saturation": st.DegreeOfSaturation,
	}
	return fields[name]
}

func uncertainRow(t *testing.T, cols []string, x, sd []float64) (value float64, grad []float64) {
	t.Helper()
	sys := SI
	if cols[0] == "ip" {
		sys = IP
	}
	var r Result
	var err error
	switch {
	case strings.HasPrefix(cols[1], "calc_from_"):
		var st MoistAirU
		st, err = sys.calcP(cols[1], x, sd, nil)
		r = fieldOf(&st, cols[2])
	case strings.HasPrefix(cols[1], "t_") && uncertainSpecs[cols[1]].plain == nil:
		conversions := map[string]func(Measured) (Result, error){
			"t_celsius_from_t_kelvin":     TCelsiusFromTKelvinU,
			"t_kelvin_from_t_celsius":     TKelvinFromTCelsiusU,
			"t_fahrenheit_from_t_rankine": TFahrenheitFromTRankineU,
			"t_rankine_from_t_fahrenheit": TRankineFromTFahrenheitU,
		}
		r, err = conversions[cols[1]](Measured{Value: x[0], StdDev: sd[0]})
	default:
		r, err = sys.scalarP(cols[1], x, sd, nil)
	}
	if err != nil || r.Err != nil {
		t.Fatalf("%v: %v %v", cols, err, r.Err)
	}
	plain, plainErr := calls[cols[1]].call(sys, x)
	if plainErr != nil {
		t.Fatal(plainErr)
	}
	for i, name := range calls[cols[1]].outputs {
		if name == cols[2] && math.Float64bits(r.Value) != math.Float64bits(plain[i]) {
			t.Fatalf("%s/%s: value bits differ from plain call", cols[1], name)
		}
	}
	return r.StdDev, r.Grad
}

func TestUncertainReplayMatchesTheReference(t *testing.T) {
	data, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	rows := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		cols := strings.Split(line, "\t")
		x, g := floats(t, cols[3]), floats(t, cols[4])
		sd := make([]float64, len(x))
		wantVar := 0.0
		for i, v := range x {
			sd[i] = 1e-4 * math.Abs(v)
			if v == 0 {
				sd[i] = 1e-4
			}
			wantVar += (g[i] * sd[i]) * (g[i] * sd[i])
		}
		want := math.Sqrt(wantVar)
		std, grad := uncertainRow(t, cols, x, sd)
		for i := range g {
			share := math.Abs(g[i]*sd[i]) / math.Max(want, 1e-300)
			e := math.Abs(grad[i]-g[i]) * sd[i] / math.Max(want, 1e-300)
			if share >= 1e-6 {
				e = math.Abs(grad[i]-g[i]) / math.Abs(g[i])
			}
			if e > refTol {
				t.Errorf("%s: d[%d] = %v, reference %v", line, i, grad[i], g[i])
			}
		}
		if e := math.Abs(std-want) / math.Max(want, 1e-300); e > refTol && want != 0 {
			t.Errorf("%s: std_dev %v, reference %v", line, std, want)
		}
		rows++
	}
	if rows < 300 {
		t.Fatalf("rows: %d", rows)
	}
}

func TestUncertainReferenceCopyEqualsRepositoryTable(t *testing.T) {
	a, errA := os.ReadFile("testdata/uncertain_reference.tsv")
	if errA != nil {
		t.Fatal(errA)
	}
	b := repoFile(t, "tests/data/uncertain_reference.tsv")
	if !bytes.Equal(a, b) {
		t.Fatal("go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv")
	}
}

func TestUncertainValueHasThePlainBitsAndExactInputsGiveZero(t *testing.T) {
	plain, err := SI.VapPresFromRelHum(25.0, 0.5)
	if err != nil {
		t.Fatal(err)
	}
	u, err := SI.VapPresFromRelHumU(mustMeasured(t, 25.0, 0.2), mustMeasured(t, 0.5, 0.02))
	if err != nil {
		t.Fatal(err)
	}
	if math.Float64bits(u.Value) != math.Float64bits(plain) || u.StdDev <= 0 || u.Warning != nil || len(u.Gradient()) != 2 {
		t.Fatalf("%v", u)
	}
	e, err := SI.VapPresFromRelHumU(Exact(25.0), Exact(0.5))
	if err != nil || e.StdDev != 0 {
		t.Fatalf("%v %v", e, err)
	}
}

func TestUncertainBadStdDevNamesStdDev(t *testing.T) {
	for _, bad := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1, bad)
		var e *StdDevError
		if !errors.As(err, &e) || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("%v", err)
		}
	}
	_, err := SI.SatVapPresPropagate([]float64{25}, []float64{math.NaN()}, nil)
	var e *StdDevError
	if !errors.As(err, &e) || e.Input != "t_dry_bulb" || !strings.Contains(err.Error(), "std_dev") {
		t.Fatalf("%v", err)
	}
}

func TestUncertainBadCorrelationIsRefusedAndCorrelationIsUsed(t *testing.T) {
	v, s := []float64{25, 0.5}, []float64{0.2, 0.02}
	if _, err := SI.VapPresFromRelHumPropagate(v, s, [][]float64{{1, 0.5}, {0.5, 1}}); err != nil {
		t.Fatal(err)
	}
	for _, bad := range [][][]float64{
		{{1, 0.5}, {0.4, 1}}, {{1, 0}, {0, 2}}, {{1, 1.5}, {1.5, 1}}, {{1, math.NaN()}, {0.5, 1}}, {{1, 0.5}},
	} {
		_, err := SI.VapPresFromRelHumPropagate(v, s, bad)
		var e *CorrelationError
		if !errors.As(err, &e) {
			t.Fatalf("%v: %v", bad, err)
		}
	}
	a, err := SI.VapPresFromRelHumPropagate(v, s, nil)
	if err != nil {
		t.Fatal(err)
	}
	b, err := SI.VapPresFromRelHumPropagate(v, s, [][]float64{{1, 1}, {1, 1}})
	if err != nil {
		t.Fatal(err)
	}
	g := a.Grad
	want := math.Abs(g[0]*s[0] + g[1]*s[1])
	if math.Abs(b.StdDev-want) > 1e-12*want {
		t.Fatalf("%v %v", b.StdDev, want)
	}
}

func TestUncertainCornerAtTheTriplePointWarns(t *testing.T) {
	u, err := SI.SatVapPresU(mustMeasured(t, 0.01, 0.05))
	if err != nil || u.Warning == nil || u.Warning.Kind != NearLimit || u.StdDev <= 0 {
		t.Fatalf("%v %v", u, err)
	}
	far, err := SI.SatVapPresU(mustMeasured(t, 20.0, 0.05))
	if err != nil {
		t.Fatal(err)
	}
	if far.Warning != nil {
		t.Fatal("warning far from the seam")
	}
}

func TestUncertainWetBulbAtFreezingIsAJumpAndTheBandLosesOnlyTheWetBulb(t *testing.T) {
	_, err := SI.HumRatioFromTWetBulbU(mustMeasured(t, 2, 0.1), mustMeasured(t, 0.05, 0.1), Exact(101325))
	var un *UnavailableError
	if !errors.As(err, &un) {
		t.Fatalf("%v", err)
	}
	if _, err = SI.HumRatioFromTWetBulbU(mustMeasured(t, 20, 0.1), mustMeasured(t, 10, 0.1), Exact(101325)); err != nil {
		t.Fatal(err)
	}
	st, err := SI.CalcFromRelHumU(mustMeasured(t, 2, 0.05), mustMeasured(t, 0.69, 0.01), Exact(101325))
	if err != nil {
		t.Fatal(err)
	}
	if !errors.As(st.TWetBulb.Err, &un) || !math.IsNaN(st.TWetBulb.Value) || st.HumRatio.Err != nil || st.RelHum.Err != nil {
		t.Fatalf("%v", st)
	}
	plain, err := SI.CalcFromRelHum(2, 0.69, 101325)
	if err != nil {
		t.Fatal(err)
	}
	if math.Float64bits(st.HumRatio.Value) != math.Float64bits(plain.HumRatio) {
		t.Fatal("bits")
	}
	_, err = SI.TWetBulbFromRelHumU(mustMeasured(t, 2, 0.05), mustMeasured(t, 0.69, 0.01), Exact(101325))
	if !errors.As(err, &un) {
		t.Fatalf("%v", err)
	}
}

func TestUncertainNearLimitNamesTheInput(t *testing.T) {
	cases := []struct {
		want string
		got  func() (Result, error)
	}{
		{"t_dry_bulb", func() (Result, error) { return SI.SatVapPresU(mustMeasured(t, 199, 0.6)) }},
		{"rel_hum", func() (Result, error) {
			return SI.VapPresFromRelHumU(mustMeasured(t, 20, 0.1), mustMeasured(t, 0.99, 0.01))
		}},
		{"pressure", func() (Result, error) {
			return SI.DryAirDensityU(mustMeasured(t, 20, 0.1), mustMeasured(t, 101325, 60000))
		}},
		{"hum_ratio", func() (Result, error) {
			return SI.MoistAirEnthalpyU(mustMeasured(t, 20, 0.1), mustMeasured(t, 0.001, 0.0006))
		}},
		{"t_dew_point", func() (Result, error) { return SI.VapPresFromTDewPointU(mustMeasured(t, -99, 0.6)) }},
	}
	for _, c := range cases {
		r, err := c.got()
		if err != nil || r.Warning == nil || r.Warning.Input != c.want || !strings.Contains(r.String(), "near_limit") {
			t.Errorf("%s: %v %v", c.want, r, err)
		}
	}
	// A nominal value outside the range is the error of the plain call.
	_, err := SI.VapPresFromRelHumU(mustMeasured(t, 20, 0.1), mustMeasured(t, 1.5, 0.1))
	_, plainErr := SI.VapPresFromRelHum(20, 1.5)
	var e *Error
	if !errors.As(err, &e) || err.Error() != plainErr.Error() {
		t.Fatalf("%v vs %v", err, plainErr)
	}
}

func TestUncertainEveryScalarSpecHasAWorkingForm(t *testing.T) {
	inputs := map[string]float64{
		"t_dry_bulb": 25, "t_dew_point": 12, "t_wet_bulb": 18, "rel_hum": 0.5, "hum_ratio": 0.01, "pressure": 101325,
		"vap_pres": 1500, "specific_hum": 0.01, "enthalpy": 50000, "altitude": 100, "station_pressure": 100000,
		"sea_level_pressure": 101325, "volume": 0.85,
	}
	for name, spec := range uncertainSpecs {
		x := make([]float64, len(spec.args))
		sd := make([]float64, len(spec.args))
		for i, a := range spec.args {
			x[i], sd[i] = inputs[a], 1e-6*math.Abs(inputs[a])
		}
		if strings.HasPrefix(name, "calc_from_") {
			if _, err := SI.calcP(name, x, sd, nil); err != nil {
				t.Errorf("%s: %v", name, err)
			}
			continue
		}
		if _, err := SI.scalarP(name, x, sd, nil); err != nil {
			t.Errorf("%s: %v", name, err)
		}
	}
}

// Given Rust's boundary cases, when evaluated in Go, then warning names and output availability agree.
func TestUncertainRustFloorAndDewLimitParity(t *testing.T) {
	for _, w := range []float64{minHumRatio, 0} {
		r, err := SI.SpecificHumFromHumRatioU(Measured{Value: w, StdDev: 2e-8})
		if err != nil || r.StdDev <= 0 || r.Warning == nil {
			t.Fatalf("humidity floor: %v %v", r, err)
		}
	}
	d, err := SI.TDewPointFromRelHumU(Measured{Value: 20, StdDev: 0.1}, Measured{Value: 1, StdDev: 0.01})
	if err != nil || d.Warning == nil || d.StdDev <= 0 {
		t.Fatalf("dew limit: %v %v", d, err)
	}
}

// Given Rust's wet-bulb band cases, when bundled, then only the wet-bulb output is unavailable.
func TestUncertainRustBandParity(t *testing.T) {
	for _, sd := range []float64{0.01, 0.001} {
		st, e := SI.CalcFromRelHumU(Measured{Value: 2, StdDev: 0.05}, Measured{Value: 0.69, StdDev: sd}, Exact(101325))
		var unavailable *UnavailableError
		if e != nil || !errors.As(st.TWetBulb.Err, &unavailable) {
			t.Fatalf("wet-bulb band: %v %v", st, e)
		}
		for _, r := range []Result{st.HumRatio, st.TDewPoint, st.RelHum, st.VapPres, st.MoistAirEnthalpy, st.MoistAirVolume, st.DegreeOfSaturation} {
			if r.Err != nil || math.IsNaN(r.Value) {
				t.Fatalf("other band output: %v", r)
			}
		}
	}
	plainDew, err := SI.TDewPointFromHumRatio(2, 0.003, 101325)
	if err != nil {
		t.Fatal(err)
	}
	st, err := SI.CalcFromTDewPointU(Measured{Value: 2, StdDev: 0.05}, Measured{Value: plainDew, StdDev: 0.1}, Exact(101325))
	if err != nil || st.TWetBulb.Err == nil || st.RelHum.Err != nil {
		t.Fatalf("dew input band: %v %v", st, err)
	}
	st, err = SI.CalcFromRelHumU(Measured{Value: 2, StdDev: 0.05}, Measured{Value: 0.5, StdDev: 0.005}, Exact(101325))
	if err != nil || st.TWetBulb.Err != nil {
		t.Fatalf("outside band: %v %v", st, err)
	}
}

// Given linked inputs near seams, when propagated, then a complete side gradient defines the variance.
func TestUncertainLinkedCornerGradientMatchesStdDev(t *testing.T) {
	v, sd := []float64{0.01, 0.01}, []float64{0.04, 0.04}
	corr := [][]float64{{1, 0.9}, {0.9, 1}}
	r, err := SI.RelHumFromTDewPointPropagate(v, sd, corr)
	if err != nil || r.Warning == nil {
		t.Fatalf("%v %v", r, err)
	}
	cov := covFrom(sd, corr)
	g := [3]float64{r.Grad[0], r.Grad[1], 0}
	if want := sigma(&cov, &g); math.Abs(r.StdDev-want) > 1e-12*want {
		t.Fatalf("std_dev %g differs from full gradient %g", r.StdDev, want)
	}
	bad := [][]float64{{1, 0.9, -0.9}, {0.9, 1, 0.9}, {-0.9, 0.9, 1}}
	_, err = SI.HumRatioFromRelHumPropagate([]float64{25, 0.5, 101325}, []float64{0.2, 0.02, 10}, bad)
	var ce *CorrelationError
	if !errors.As(err, &ce) || ce.Reason != "is not positive semidefinite" {
		t.Fatalf("%v", err)
	}
	_, err = SI.HumRatioFromTWetBulbPropagate([]float64{2, 0, 101325}, []float64{0.1, 0.1, 5},
		[][]float64{{1, 0.5, 0}, {0.5, 1, 0}, {0, 0, 1}})
	var ue *UnavailableError
	if !errors.As(err, &ue) {
		t.Fatalf("linked freezing jump: %v", err)
	}
}

// Given temperature conversions, when either uncertain form runs, then both retain the plain bits and validate inputs.
func TestUncertainConversionForms(t *testing.T) {
	cases := []struct {
		u func(Measured) (Result, error)
		p func([]float64, []float64, [][]float64) (Result, error)
	}{
		{TKelvinFromTCelsiusU, TKelvinFromTCelsiusPropagate},
		{TCelsiusFromTKelvinU, TCelsiusFromTKelvinPropagate},
		{TRankineFromTFahrenheitU, TRankineFromTFahrenheitPropagate},
		{TFahrenheitFromTRankineU, TFahrenheitFromTRankinePropagate},
	}
	for _, c := range cases {
		for _, sd := range []float64{0, 0.2} {
			u, err := c.u(Measured{Value: 25, StdDev: sd})
			p, pe := c.p([]float64{25}, []float64{sd}, [][]float64{{1}})
			if err != nil || pe != nil || math.Float64bits(u.Value) != math.Float64bits(p.Value) || p.StdDev != sd || len(p.Grad) != 1 || p.Grad[0] != 1 {
				t.Fatalf("%v %v %v %v", u, err, p, pe)
			}
		}
		_, err := c.p(nil, []float64{0}, nil)
		var plain *Error
		if !errors.As(err, &plain) || plain.Input != "values" {
			t.Fatalf("dimensions: %v", err)
		}
		_, err = c.p([]float64{25}, []float64{-1}, nil)
		var sdErr *StdDevError
		if !errors.As(err, &sdErr) {
			t.Fatalf("std_dev: %v", err)
		}
		_, err = c.p([]float64{25}, []float64{0}, [][]float64{{2}})
		var corrErr *CorrelationError
		if !errors.As(err, &corrErr) {
			t.Fatalf("correlation: %v", err)
		}
	}
}
