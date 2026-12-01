package psychro

import (
	"encoding/json"
	"errors"
	"math"
	"os"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-psychro-rust/go/internal/fixture"
)

func assertSystemError(t *testing.T, err error, kind *Error, input string) {
	t.Helper()
	var got *Error
	if !errors.Is(err, kind) || !errors.As(err, &got) || got.Input != input {
		t.Fatalf("error = %v, want %v on %s", err, kind.Kind, input)
	}
}

func TestBisectEndsWithNoConvergenceWhenTheCapIsTooSmall(t *testing.T) {
	_, err := bisect(0, 100, 3, "x", func(x float64) (bool, error) { return x >= 10, nil })
	assertSystemError(t, err, ErrNoConvergence, "x")
}

func TestBisectFindsAStep(t *testing.T) {
	root, err := bisect(0, 100, maxIterations, "x", func(x float64) (bool, error) { return x >= 33.3, nil })
	if err != nil || math.Abs(root-33.3) >= 1e-13 {
		t.Fatalf("root = %g, error = %v", root, err)
	}
}

func TestBisectOverflowFallbackReturnsHalfwayPoint(t *testing.T) {
	root, err := bisect(0.5*math.MaxFloat64, math.MaxFloat64, maxIterations, "x", func(x float64) (bool, error) { return x >= 0.75*math.MaxFloat64, nil })
	if err != nil || math.Float64bits(root) != math.Float64bits(0.75*math.MaxFloat64)-1 {
		t.Fatalf("root = %g, error = %v", root, err)
	}
}

func TestBisectPassesAnErrorOfTheFunctionOn(t *testing.T) {
	want := &Error{Kind: OutOfRange, Input: "x"}
	_, err := bisect(0, 100, maxIterations, "y", func(float64) (bool, error) { return false, want })
	if !errors.Is(err, want) {
		t.Fatalf("error = %v, want original %v", err, want)
	}
}

func TestExampleDewPointAndErrors(t *testing.T) {
	dew, err := SI.TDewPointFromRelHum(25, 0.5)
	if err != nil || math.Abs(dew-13.86) >= 0.01 {
		t.Fatalf("dew = %g, error = %v", dew, err)
	}
	_, err = SI.TDewPointFromRelHum(25, 1.5)
	assertSystemError(t, err, ErrOutOfRange, "rel_hum")
	_, err = SI.VapPresFromRelHum(20, 1.5)
	assertSystemError(t, err, ErrOutOfRange, "rel_hum")
	if err.Error() != "input `rel_hum` is out of range" {
		t.Fatal(err)
	}
	_, err = SI.SatVapPres(math.NaN())
	assertSystemError(t, err, ErrNonFinite, "t_dry_bulb")
	_, err = IP.TDewPointFromRelHum(77, 1.5)
	assertSystemError(t, err, ErrOutOfRange, "rel_hum")
}

type oracleFunction struct {
	args []string
	call func(*System, []float64) (float64, error)
}

func TestOracleSystemAndVapour(t *testing.T) {
	functions := map[string]oracleFunction{
		"sat_vap_pres":                {[]string{"t_dry_bulb"}, func(s *System, a []float64) (float64, error) { return s.SatVapPres(a[0]) }},
		"vap_pres_from_rel_hum":       {[]string{"t_dry_bulb", "rel_hum"}, func(s *System, a []float64) (float64, error) { return s.VapPresFromRelHum(a[0], a[1]) }},
		"rel_hum_from_vap_pres":       {[]string{"t_dry_bulb", "vap_pres"}, func(s *System, a []float64) (float64, error) { return s.RelHumFromVapPres(a[0], a[1]) }},
		"vap_pres_from_t_dew_point":   {[]string{"t_dew_point"}, func(s *System, a []float64) (float64, error) { return s.VapPresFromTDewPoint(a[0]) }},
		"t_dew_point_from_vap_pres":   {[]string{"t_dry_bulb", "vap_pres"}, func(s *System, a []float64) (float64, error) { return s.TDewPointFromVapPres(a[0], a[1]) }},
		"rel_hum_from_t_dew_point":    {[]string{"t_dry_bulb", "t_dew_point"}, func(s *System, a []float64) (float64, error) { return s.RelHumFromTDewPoint(a[0], a[1]) }},
		"t_dew_point_from_rel_hum":    {[]string{"t_dry_bulb", "rel_hum"}, func(s *System, a []float64) (float64, error) { return s.TDewPointFromRelHum(a[0], a[1]) }},
		"t_celsius_from_t_kelvin":     {[]string{"t_kelvin"}, func(_ *System, a []float64) (float64, error) { return TCelsiusFromTKelvin(a[0]) }},
		"t_kelvin_from_t_celsius":     {[]string{"t_celsius"}, func(_ *System, a []float64) (float64, error) { return TKelvinFromTCelsius(a[0]) }},
		"t_fahrenheit_from_t_rankine": {[]string{"t_rankine"}, func(_ *System, a []float64) (float64, error) { return TFahrenheitFromTRankine(a[0]) }},
		"t_rankine_from_t_fahrenheit": {[]string{"t_fahrenheit"}, func(_ *System, a []float64) (float64, error) { return TRankineFromTFahrenheit(a[0]) }},
	}
	data, err := os.ReadFile("../wasm/replay-config.json")
	if err != nil {
		t.Fatal(err)
	}
	var config oracleConfig
	if err := json.Unmarshal(data, &config); err != nil {
		t.Fatal(err)
	}
	for name, fn := range functions {
		t.Run(name, func(t *testing.T) {
			_, rows, err := fixture.ReadJSONL("../tests/fixtures/oracle/" + name + ".jsonl")
			if err != nil {
				t.Fatal(err)
			}
			for _, row := range rows {
				if row["route"] != "O" && row["error"] == nil {
					continue
				}
				t.Run(row["id"].(string), func(t *testing.T) { checkOracleRow(t, name, fn, row, config) })
			}
		})
	}
}

type oracleConfig struct {
	Exceptions map[string]float64
	Functions  map[string]struct {
		Solver bool
		Tol    map[string]float64
	}
}

func checkOracleRow(t *testing.T, name string, fn oracleFunction, row map[string]any, config oracleConfig) {
	t.Helper()
	var err error
	args := make([]float64, len(fn.args))
	for i, key := range fn.args {
		args[i], err = fixture.Num(row["inputs"].(map[string]any)[key])
		if err != nil {
			t.Fatal(err)
		}
	}
	s := SI
	if row["variant"] == "ip" {
		s = IP
	}
	got, err := fn.call(s, args)
	if want, ok := row["error"].(map[string]any); ok {
		var e *Error
		if !errors.As(err, &e) || e.Kind.String() != want["kind"] || e.Input != want["input"] {
			t.Fatalf("error = %v, want %v", err, want)
		}
		return
	}
	if err != nil {
		t.Fatal(err)
	}
	if row["route"] != "O" {
		t.Fatalf("unexpected route %v", row["route"])
	}
	spec, ok := config.Functions[name]
	if !ok {
		t.Fatal("missing replay specification")
	}
	tol, ok := spec.Tol["O"]
	if !ok {
		t.Fatal("missing oracle tolerance")
	}
	if exception, ok := config.Exceptions[strings.TrimPrefix(row["id"].(string), "thermo.psychro.")]; ok {
		tol = exception
	}
	for output, value := range row["expected"].(map[string]any) {
		want, err := fixture.Num(value)
		if err != nil {
			t.Fatal(err)
		}
		delta := oracleMeasure(spec.Solver, s == IP, output, got, want)
		if !(delta <= tol) {
			t.Fatalf("got %.17g, want %.17g: measure %g > %g", got, want, delta, tol)
		}
	}
}

func TestSystemChecks(t *testing.T) {
	assertSystemError(t, checkPressure(0), ErrOutOfRange, "pressure")
	if checkPressure(1) != nil {
		t.Fatal("positive pressure rejected")
	}
	if floorHumRatio(0) != minHumRatio || floorHumRatio(1) != 1 {
		t.Fatal("humidity floor")
	}
	original := &Error{Kind: OutOfRange, Input: "hum_ratio"}
	_, err := nameInput(0, original, "hum_ratio", "rel_hum")
	assertSystemError(t, err, ErrOutOfRange, "rel_hum")
	value, err := nameInput(42, nil, "hum_ratio", "rel_hum")
	if value != 42 || err != nil {
		t.Fatal("successful result changed")
	}
	_, err = nameInput(0, original, "pressure", "rel_hum")
	if !errors.Is(err, original) {
		t.Fatal("unrelated error changed")
	}
}

// oracleMeasure follows tools/wasm-replay/replay.js for these scalar outputs.
func oracleMeasure(solver, ip bool, output string, got, want float64) float64 {
	delta := math.Abs(got - want)
	if solver && output == "t_dew_point" {
		if ip {
			return delta * 5 / 9
		}
		return delta
	}
	scale := 1.0
	if output == "vap_pres" || output == "sat_vap_pres" {
		scale = 0
	}
	if den := math.Abs(want) + scale; den > 0 {
		return delta / den
	}
	return delta
}
