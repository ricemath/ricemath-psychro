// The Go port of tools/wasm-replay/replay.js. Tolerances come from wasm/replay-config.json
// or from the row; the numbers here are the scales and conversion factors of tests/common/mod.rs.
package psychro

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"maps"
	"math"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-psychro-rust/go/internal/fixture"
)

type replayConfig struct {
	Exceptions map[string]float64
	Functions  map[string]struct {
		Solver bool
		Tol    map[string]float64
	}
}

type replayRow struct {
	ID, Route, Variant string
	Inputs, Expected   map[string]any
	Error              *struct{ Kind, Input string }
	Tolerance          struct{ Rel, Abs *float64 }
	IP                 struct{ Inputs map[string]any }
	RoundTrip          struct {
		Via, Relation, Output string
		Args, Recovers        map[string]any
	} `json:"round_trip"`
}

type replayer struct {
	t               *testing.T
	table           map[string]entry
	config          replayConfig
	routes, checked map[string]int
	files, rows     int
	failures        []string
}

// The scales and dimensions of tests/common/mod.rs; a quantity not listed has neither.
var scales = map[string]float64{
	"hum_ratio": 1e-7, "specific_hum": 1e-7, "sat_hum_ratio": 1e-7, "vapor_pressure_deficit": 1e-9,
	"t_dry_bulb": 1, "t_dew_point": 1, "t_wet_bulb": 1, "t_celsius": 1, "t_kelvin": 1, "t_fahrenheit": 1,
	"t_rankine": 1, "rel_hum": 1, "degree_of_saturation": 1, "sat_air_enthalpy": 1, "dry_air_enthalpy": 1,
	"moist_air_enthalpy": 1, "enthalpy": 1, "standard_atm_temperature": 1,
}

var dims = map[string]byte{
	"t_dry_bulb": 'T', "t_dew_point": 'T', "t_wet_bulb": 'T', "standard_atm_temperature": 'T',
	"vap_pres": 'P', "sat_vap_pres": 'P', "pressure": 'P', "vapor_pressure_deficit": 'P',
	"station_pressure": 'P', "sea_level_pressure": 'P', "standard_atm_pressure": 'P',
	"dry_air_volume": 'V', "moist_air_volume": 'V', "volume": 'V',
	"dry_air_density": 'D', "moist_air_density": 'D',
}

func siToIP(q string, v float64) float64 {
	// Variables, not constants: each step must round to binary64 as in Rust and JavaScript.
	pound, foot, inch, g0 := 0.45359237, 0.3048, 0.0254, 9.80665
	switch dims[q] {
	case 'T':
		return v*9/5 + 32
	case 'P':
		return v / (pound * g0 / (inch * inch))
	case 'V':
		return v * pound / (foot * foot * foot)
	case 'D':
		return v * (foot * foot * foot) / pound
	}
	return v
}

func measure(solver bool, variant, q string, got, want float64) float64 {
	d := math.Abs(got - want)
	switch {
	case math.IsNaN(d):
		return math.Inf(1)
	case solver && (q == "t_dew_point" || q == "t_wet_bulb"):
		if variant == "ip" {
			return d * 5 / 9
		}
		return d
	}
	if den := math.Abs(want) + scales[q]; den > 0 {
		return d / den
	}
	return d
}

func (r *replayer) num(v any) float64 {
	n, err := fixture.Num(v)
	requireSystemSuccess(r.t, err)
	return n
}

func (r *replayer) numbers(values map[string]any) map[string]float64 {
	out := make(map[string]float64, len(values))
	for name, v := range values {
		out[name] = r.num(v)
	}
	return out
}

func (r *replayer) call(variant, name string, inputs map[string]float64) (map[string]float64, error) {
	fn, found := r.table[name]
	s := map[string]*System{"si": SI, "ip": IP}[variant]
	if !found || s == nil {
		return nil, fmt.Errorf("no function %s for variant %q", name, variant)
	}
	in := make([]float64, len(fn.inputs))
	for i, key := range fn.inputs {
		if in[i], found = inputs[key]; !found {
			return nil, fmt.Errorf("%s: row has no input `%s`", name, key)
		}
	}
	values, err := fn.call(s, in)
	if err != nil {
		return nil, err
	}
	out := make(map[string]float64, len(fn.outputs))
	for i, key := range fn.outputs {
		out[key] = values[i]
	}
	return out, nil
}

func (r *replayer) tolOf(name, route string) (float64, error) {
	tol, found := r.config.Functions[name].Tol[route]
	if !found {
		return 0, fmt.Errorf("no tolerance for route %s of %s", route, name)
	}
	return tol, nil
}

// checkValues applies routes O, X, L, M (the configured tolerance) and T (that of the row).
func (r *replayer) checkValues(name string, row replayRow, got map[string]float64) (err error) {
	tol, excepted := r.config.Exceptions[strings.TrimPrefix(row.ID, "thermo.psychro.")]
	if !excepted && row.Route != "T" {
		if tol, err = r.tolOf(name, row.Route); err != nil {
			return err
		}
	}
	if len(row.Expected) == 0 {
		return errors.New("no expected values")
	}
	for output, want := range r.numbers(row.Expected) {
		have, found := got[output]
		e := measure(r.config.Functions[name].Solver, row.Variant, output, have, want)
		if row.Route == "T" {
			e = math.Abs(have - want)
			switch {
			case row.Tolerance.Rel != nil:
				tol = *row.Tolerance.Rel * math.Abs(want)
			case row.Tolerance.Abs != nil:
				tol = *row.Tolerance.Abs
			default:
				return errors.New("table row without a tolerance")
			}
		}
		if !found || !(e <= tol) {
			return fmt.Errorf("`%s` is %.17g, expected %.17g, error %g above %g", output, have, want, e, tol)
		}
	}
	return nil
}

func (r *replayer) checkRoundTrip(name string, row replayRow) error {
	rt := row.RoundTrip
	first, err := r.call(row.Variant, name, r.numbers(row.Inputs))
	if err != nil {
		return err
	}
	args := make(map[string]float64, len(rt.Args))
	for key, v := range rt.Args {
		if text, ok := v.(string); ok && strings.HasPrefix(text, "@") {
			value, found := first[text[1:]]
			if !found {
				return fmt.Errorf("no output `%s` to pass on", text[1:])
			}
			args[key] = value
		} else {
			args[key] = r.num(v)
		}
	}
	second, err := r.call(row.Variant, rt.Via, args)
	if err != nil {
		return err
	}
	tol, err := r.tolOf(name, "I")
	if err != nil {
		return err
	}
	if rt.Relation == "reciprocal" {
		a, b := first[r.table[name].outputs[0]], second[r.table[rt.Via].outputs[0]]
		if e := math.Abs(float64(a*b) - 1); !(e <= tol) {
			return fmt.Errorf("product %g * %g differs from 1 by %g, tolerance %g", a, b, e, tol)
		}
		return nil
	}
	got, found := second[rt.Output]
	if !found || len(rt.Recovers) != 1 {
		return fmt.Errorf("no output `%s` or no value to recover", rt.Output)
	}
	want := r.num(slices.Collect(maps.Values(rt.Recovers))[0])
	// The spec of the function that has the solver decides how the value is measured.
	solver := r.config.Functions[name].Solver || r.config.Functions[rt.Via].Solver
	if e := measure(solver, row.Variant, rt.Output, got, want); !(e <= tol) {
		return fmt.Errorf("round trip through `%s` gives %.17g, start value %.17g, error %g above %g", rt.Via, got, want, e, tol)
	}
	return nil
}

func (r *replayer) checkUnits(name string, row replayRow) error {
	si, err := r.call("si", name, r.numbers(row.Inputs))
	if err != nil {
		return err
	}
	ip, err := r.call("ip", name, r.numbers(row.IP.Inputs))
	if err != nil {
		return err
	}
	tol, err := r.tolOf(name, "U")
	if err != nil {
		return err
	}
	for output, ipValue := range ip {
		converted := siToIP(output, si[output])
		e := math.Abs(converted - ipValue)
		if dims[output] == 'T' {
			e = e * 5 / 9
		} else if converted != 0 {
			e /= math.Abs(converted)
		}
		if !(e <= tol) {
			return fmt.Errorf("`%s`: SI gives %.17g in IP units, IP gives %.17g, difference %g above %g", output, converted, ipValue, e, tol)
		}
	}
	return nil
}

func (r *replayer) checkRow(name string, row replayRow) error {
	switch {
	case !slices.Contains([]string{"O", "X", "L", "M", "T", "I", "U"}, row.Route):
		return fmt.Errorf("unknown route %q", row.Route)
	case row.Error == nil && row.Route == "I":
		return r.checkRoundTrip(name, row)
	case row.Error == nil && row.Route == "U":
		return r.checkUnits(name, row)
	}
	got, err := r.call(row.Variant, name, r.numbers(row.Inputs))
	if want := row.Error; want != nil {
		var e *Error
		if errors.As(err, &e) && e.Kind.String() == want.Kind && e.Input == want.Input {
			return nil
		}
		return fmt.Errorf("expected error %s on `%s`, got %s", want.Kind, want.Input, fmt.Sprint(err))
	}
	if err != nil {
		return err
	}
	return r.checkValues(name, row, got)
}

// decodeRow types a fixture row; UseNumber keeps the decimal text of the values.
func decodeRow(t *testing.T, raw map[string]any) (row replayRow) {
	t.Helper()
	data, err := json.Marshal(raw)
	requireSystemSuccess(t, err)
	decoder := json.NewDecoder(bytes.NewReader(data))
	decoder.UseNumber()
	requireSystemSuccess(t, decoder.Decode(&row))
	return row
}

// replay checks every fixture row whose function is in the table.
func replay(t *testing.T, table map[string]entry) *replayer {
	t.Helper()
	r := &replayer{t: t, table: table, routes: map[string]int{}, checked: map[string]int{}}
	data, err := os.ReadFile("../wasm/replay-config.json")
	requireSystemSuccess(t, err)
	requireSystemSuccess(t, json.Unmarshal(data, &r.config))
	files, err := fixture.Files("../tests/fixtures")
	requireSystemSuccess(t, err)
	for _, path := range files {
		name := strings.TrimSuffix(filepath.Base(path), ".jsonl")
		_, rows, err := fixture.ReadJSONL(path)
		requireSystemSuccess(t, err)
		if _, found := table[name]; !found {
			r.failures = append(r.failures, fmt.Sprintf("%s: function not in calls", path))
			continue
		}
		r.files++
		r.rows += len(rows)
		for _, raw := range rows {
			row := decodeRow(t, raw)
			r.routes[row.Route]++
			r.checked[name]++
			if err := r.checkRow(name, row); err != nil {
				r.failures = append(r.failures, fmt.Sprintf("%s [%s] %v", row.ID, row.Route, err))
			}
		}
	}
	return r
}

func TestReplayEveryRow(t *testing.T) {
	r := replay(t, calls)
	t.Logf("rows checked per route: %v", r.routes)
	data, err := os.ReadFile("../tests/fixtures/measurements.json")
	requireSystemSuccess(t, err)
	var measurements struct{ Totals struct{ Files, Rows int } }
	requireSystemSuccess(t, json.Unmarshal(data, &measurements))
	if r.files != measurements.Totals.Files || r.rows != measurements.Totals.Rows {
		t.Errorf("replayed %d files and %d rows; want %+v", r.files, r.rows, measurements.Totals)
	}
	t.Logf("replayed %d files and %d rows", r.files, r.rows)
	for name := range calls {
		if r.checked[name] == 0 {
			t.Errorf("%s: no fixture row was checked", name)
		}
	}
	if len(r.failures) > 0 {
		t.Errorf("%d rows failed:\n%s", len(r.failures), strings.Join(r.failures, "\n"))
	}
}

func TestReplayNamesTheWrongRow(t *testing.T) {
	const name = "sat_vap_pres"
	_, rows, err := fixture.ReadJSONL("../tests/fixtures/oracle/" + name + ".jsonl")
	requireSystemSuccess(t, err)
	row := decodeRow(t, rows[0])
	input := (&replayer{t: t}).num(row.Inputs["t_dry_bulb"])
	table := maps.Clone(calls)
	wrong := table[name]
	wrong.call = func(s *System, in []float64) ([]float64, error) {
		out, err := calls[name].call(s, in)
		if s == SI && in[0] == input {
			out[0] = -out[0]
		}
		return out, err
	}
	table[name] = wrong
	got := strings.Join(replay(t, table).failures, "\n")
	if !strings.Contains(got, row.ID+" ["+row.Route+"] ") {
		t.Fatalf("failures do not name %s [%s]:\n%s", row.ID, row.Route, got)
	}
}
