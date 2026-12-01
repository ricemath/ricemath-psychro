// The Go port of tools/wasm-replay/replay.js. Tolerances come from wasm/replay-config.json
// or from the row; the numbers here are the scales and conversion factors of tests/common/mod.rs.
package psychro

import (
	"encoding/json"
	"errors"
	"fmt"
	"maps"
	"math"
	"os"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-psychro-rust/go/internal/fixture"
)

type replaySpec struct {
	Solver bool
	Tol    map[string]float64
}

type replayConfig struct {
	Exceptions map[string]float64
	Functions  map[string]replaySpec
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
	table           map[string]entry
	config          replayConfig
	routes, skipped map[string]int
	checked         map[string]int
	failures        []string
}

// --- the measures of tests/common/mod.rs ---

func scaleOf(q string) float64 {
	switch q {
	case "hum_ratio", "specific_hum", "sat_hum_ratio":
		return 1e-7
	case "vapor_pressure_deficit":
		return 1e-9
	case "t_dry_bulb", "t_dew_point", "t_wet_bulb", "t_celsius", "t_kelvin", "t_fahrenheit", "t_rankine",
		"rel_hum", "degree_of_saturation", "sat_air_enthalpy", "dry_air_enthalpy", "moist_air_enthalpy",
		"enthalpy", "standard_atm_temperature":
		return 1
	}
	return 0
}

func dimOf(q string) string {
	switch q {
	case "t_dry_bulb", "t_dew_point", "t_wet_bulb", "standard_atm_temperature":
		return "T"
	case "vap_pres", "sat_vap_pres", "pressure", "vapor_pressure_deficit", "station_pressure",
		"sea_level_pressure", "standard_atm_pressure":
		return "P"
	case "dry_air_volume", "moist_air_volume", "volume":
		return "V"
	case "dry_air_density", "moist_air_density":
		return "D"
	}
	return "S"
}

func siToIp(q string, v float64) float64 {
	const pound, foot, inch, g0 = 0.45359237, 0.3048, 0.0254, 9.80665
	const paPerPsi = pound * g0 / (inch * inch)
	switch dimOf(q) {
	case "T":
		return v*9/5 + 32
	case "P":
		return v / paPerPsi
	case "V":
		return v * pound / (foot * foot * foot)
	case "D":
		return v * (foot * foot * foot) / pound
	}
	return v
}

func measure(solver bool, variant, q string, got, want float64) float64 {
	d := math.Abs(got - want)
	if math.IsNaN(d) {
		return math.Inf(1)
	}
	if solver && (q == "t_dew_point" || q == "t_wet_bulb") {
		if variant == "ip" {
			return d * 5 / 9
		}
		return d
	}
	if den := math.Abs(want) + scaleOf(q); den > 0 {
		return d / den
	}
	return d
}

// --- calling a function by name ---

func numbers(values map[string]any) (map[string]float64, error) {
	out := make(map[string]float64, len(values))
	for name, v := range values {
		n, err := fixture.Num(v)
		if err != nil {
			return nil, fmt.Errorf("`%s`: %w", name, err)
		}
		out[name] = n
	}
	return out, nil
}

func (r *replayer) call(variant, name string, inputs map[string]float64) (map[string]float64, error) {
	fn, ok := r.table[name]
	s := map[string]*System{"si": SI, "ip": IP}[variant]
	if !ok || s == nil {
		return nil, fmt.Errorf("no function %s for variant %q", name, variant)
	}
	in := make([]float64, len(fn.inputs))
	for i, key := range fn.inputs {
		if in[i], ok = inputs[key]; !ok {
			return nil, fmt.Errorf("%s: row has no input `%s`", name, key)
		}
	}
	values, err := fn.call(s, in)
	if err != nil {
		return nil, err
	}
	if len(values) != len(fn.outputs) {
		return nil, fmt.Errorf("%s: %d outputs, want %d", name, len(values), len(fn.outputs))
	}
	out := make(map[string]float64, len(values))
	for i, key := range fn.outputs {
		out[key] = values[i]
	}
	return out, nil
}

// --- one rule for each route ---

func (r *replayer) tolOf(name, route string) (float64, error) {
	tol, ok := r.config.Functions[name].Tol[route]
	if !ok {
		return 0, fmt.Errorf("no tolerance for route %s of %s", route, name)
	}
	return tol, nil
}

func checkError(row replayRow, got error) error {
	var e *Error
	if errors.As(got, &e) && e.Kind.String() == row.Error.Kind && e.Input == row.Error.Input {
		return nil
	}
	return fmt.Errorf("expected error %s on `%s`, got %v", row.Error.Kind, row.Error.Input, got)
}

func (r *replayer) checkValues(name string, row replayRow, got map[string]float64) error {
	tol, ok := r.config.Exceptions[strings.TrimPrefix(row.ID, "thermo.psychro.")]
	if !ok {
		var err error
		if tol, err = r.tolOf(name, row.Route); err != nil {
			return err
		}
	}
	expected, err := numbers(row.Expected)
	if err != nil || len(expected) == 0 {
		return fmt.Errorf("no usable expected values: %v", err)
	}
	for output, want := range expected {
		have, ok := got[output]
		if !ok {
			return fmt.Errorf("no output `%s`", output)
		}
		if e := measure(r.config.Functions[name].Solver, row.Variant, output, have, want); !(e <= tol) {
			return fmt.Errorf("`%s` is %.17g, expected %.17g, error %g above %g", output, have, want, e, tol)
		}
	}
	return nil
}

func checkTable(row replayRow, got map[string]float64) error {
	expected, err := numbers(row.Expected)
	if err != nil || len(expected) == 0 {
		return fmt.Errorf("no usable expected values: %v", err)
	}
	for output, want := range expected {
		have, ok := got[output]
		if !ok {
			return fmt.Errorf("no output `%s`", output)
		}
		d, t := math.Abs(have-want), row.Tolerance
		var within bool
		switch {
		case t.Rel != nil:
			within = d <= *t.Rel*math.Abs(want)
		case t.Abs != nil:
			within = d <= *t.Abs
		default:
			return errors.New("table row without a tolerance")
		}
		if !within {
			return fmt.Errorf("`%s` is %.17g, table value %.17g, difference %g", output, have, want, d)
		}
	}
	return nil
}

func roundTripArgs(row replayRow, first map[string]float64) (map[string]float64, error) {
	args := make(map[string]float64, len(row.RoundTrip.Args))
	for key, v := range row.RoundTrip.Args {
		if text, ok := v.(string); ok && strings.HasPrefix(text, "@") {
			value, found := first[text[1:]]
			if !found {
				return nil, fmt.Errorf("no output `%s` to pass on", text[1:])
			}
			args[key] = value
			continue
		}
		value, err := fixture.Num(v)
		if err != nil {
			return nil, err
		}
		args[key] = value
	}
	return args, nil
}

func (r *replayer) checkRoundTrip(name string, row replayRow, inputs map[string]float64) error {
	rt := row.RoundTrip
	first, err := r.call(row.Variant, name, inputs)
	if err != nil {
		return err
	}
	args, err := roundTripArgs(row, first)
	if err != nil {
		return err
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
		if e := math.Abs(a*b - 1); !(e <= tol) {
			return fmt.Errorf("product %g * %g differs from 1 by %g, tolerance %g", a, b, e, tol)
		}
		return nil
	}
	got, ok := second[rt.Output]
	recovers, err := numbers(rt.Recovers)
	if !ok || err != nil || len(recovers) != 1 {
		return fmt.Errorf("no output `%s` or no value to recover: %v", rt.Output, err)
	}
	want := recovers[slices.Collect(maps.Keys(recovers))[0]]
	// The spec of the function that has the solver decides how the value is measured.
	solver := r.config.Functions[name].Solver || r.config.Functions[rt.Via].Solver
	if e := measure(solver, row.Variant, rt.Output, got, want); !(e <= tol) {
		return fmt.Errorf("round trip through `%s` gives %.17g, start value %.17g, error %g above %g", rt.Via, got, want, e, tol)
	}
	return nil
}

func (r *replayer) checkUnits(name string, row replayRow, inputs map[string]float64) error {
	ipInputs, err := numbers(row.IP.Inputs)
	if err != nil {
		return err
	}
	si, err := r.call("si", name, inputs)
	if err != nil {
		return err
	}
	ip, err := r.call("ip", name, ipInputs)
	if err != nil {
		return err
	}
	tol, err := r.tolOf(name, "U")
	if err != nil {
		return err
	}
	for output, ipValue := range ip {
		converted := siToIp(output, si[output])
		e := math.Abs(converted - ipValue)
		if dimOf(output) == "T" {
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
	inputs, err := numbers(row.Inputs)
	if err != nil {
		return err
	}
	switch {
	case !slices.Contains([]string{"O", "X", "L", "M", "T", "I", "U"}, row.Route):
		return fmt.Errorf("unknown route %q", row.Route)
	case row.Error != nil:
		_, err = r.call(row.Variant, name, inputs)
		return checkError(row, err)
	case row.Route == "I":
		return r.checkRoundTrip(name, row, inputs)
	case row.Route == "U":
		return r.checkUnits(name, row, inputs)
	}
	got, err := r.call(row.Variant, name, inputs)
	if err != nil {
		return err
	}
	if row.Route == "T" {
		return checkTable(row, got)
	}
	return r.checkValues(name, row, got)
}

// --- reading the files ---

func decodeRow(raw map[string]any) (row replayRow, err error) {
	data, err := json.Marshal(raw)
	if err != nil {
		return row, err
	}
	// UseNumber is not needed: the any-typed maps are taken from raw to keep the decimals.
	err = json.Unmarshal(data, &row)
	row.Inputs, _ = raw["inputs"].(map[string]any)
	row.Expected, _ = raw["expected"].(map[string]any)
	if ip, ok := raw["ip"].(map[string]any); ok {
		row.IP.Inputs, _ = ip["inputs"].(map[string]any)
	}
	if rt, ok := raw["round_trip"].(map[string]any); ok {
		row.RoundTrip.Args, _ = rt["args"].(map[string]any)
		row.RoundTrip.Recovers, _ = rt["recovers"].(map[string]any)
	}
	return row, err
}

// replay checks every fixture row whose function is in the table.
func replay(t *testing.T, table map[string]entry) *replayer {
	t.Helper()
	r := &replayer{table: table, routes: map[string]int{}, skipped: map[string]int{}, checked: map[string]int{}}
	data, err := os.ReadFile("../wasm/replay-config.json")
	requireSystemSuccess(t, err)
	requireSystemSuccess(t, json.Unmarshal(data, &r.config))
	files, err := fixture.Files("../tests/fixtures")
	requireSystemSuccess(t, err)
	for _, path := range files {
		name := strings.TrimSuffix(path[strings.LastIndexAny(path, `/\`)+1:], ".jsonl")
		_, rows, err := fixture.ReadJSONL(path)
		requireSystemSuccess(t, err)
		if _, ok := table[name]; !ok {
			r.skipped[name] += len(rows)
			continue
		}
		for _, raw := range rows {
			row, err := decodeRow(raw)
			requireSystemSuccess(t, err)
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
	skipped := 0
	for _, n := range r.skipped {
		skipped += n
	}
	t.Logf("rows skipped, function not in calls yet: %d in %v", skipped, r.skipped)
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
	row, err := decodeRow(rows[0])
	requireSystemSuccess(t, err)
	inputs, err := numbers(row.Inputs)
	requireSystemSuccess(t, err)
	table := maps.Clone(calls)
	wrong := table[name]
	wrong.call = func(s *System, in []float64) ([]float64, error) {
		out, err := calls[name].call(s, in)
		if s == SI && in[0] == inputs["t_dry_bulb"] {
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
