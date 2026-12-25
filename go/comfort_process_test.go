package psychro

import (
	"bufio"
	"bytes"
	"encoding/json"
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

// Reference files of the Rust crate, read in place.
const (
	comfortFixture = "tests/fixtures/comfort/comfort.tsv"
	processFixture = "tests/fixtures/process/si_process.jsonl"
)

func closeRel(got, want, rel float64) bool {
	return math.Abs(got-want) <= rel*math.Max(math.Abs(want), 1e-3)
}

func comfortRows(t *testing.T, name string) [][]float64 {
	t.Helper()
	f := bytes.NewReader(repoFile(t, comfortFixture))
	var rows [][]float64
	sc := bufio.NewScanner(f)
	sc.Buffer(make([]byte, 1<<20), 1<<20)
	for sc.Scan() {
		line := sc.Text()
		if strings.HasPrefix(line, "#") {
			continue
		}
		parts := strings.Split(line, "\t")
		if parts[0] != name {
			continue
		}
		row := make([]float64, 0, len(parts)-1)
		for _, p := range parts[1:] {
			v, err := strconv.ParseFloat(p, 64)
			if err != nil {
				t.Fatal(err)
			}
			row = append(row, v)
		}
		rows = append(rows, row)
	}
	return rows
}

func TestComfortMatchesReferenceFile(t *testing.T) {
	table := map[string]func(a, b float64) (float64, error){
		"heat_index_f": HeatIndexF, "heat_index_c": HeatIndexC,
		"wind_chill_f": WindChillF, "wind_chill_c": WindChillC, "humidex": Humidex,
	}
	for name, f := range table {
		rows := comfortRows(t, name)
		if len(rows) < 200 {
			t.Fatalf("%s: %d rows", name, len(rows))
		}
		for _, r := range rows {
			got, err := f(r[0], r[1])
			if err != nil || !closeRel(got, r[2], 1e-9) {
				t.Fatalf("%s%v: %v, %v", name, r, got, err)
			}
		}
	}
}

func TestComfortInvalidInputs(t *testing.T) {
	if _, err := HeatIndexF(70, 0.5); !errors.Is(err, ErrOutOfRange) {
		t.Fatalf("heat index below the fit: %v", err)
	}
	if _, err := HeatIndexF(math.NaN(), 0.5); !errors.Is(err, ErrNonFinite) {
		t.Fatalf("NaN: %v", err)
	}
	if _, err := WindChillF(60, 10); !errors.Is(err, ErrOutOfRange) {
		t.Fatalf("wind chill above 50 degF: %v", err)
	}
	if _, err := Humidex(20, 25); !errors.Is(err, ErrInconsistentInputs) {
		t.Fatalf("dew point above air: %v", err)
	}
}

func TestComfortOrAirBandAndSingle(t *testing.T) {
	if v, err := HeatIndexFOrAir(70, 0.5); err != nil || v != 70 {
		t.Fatalf("or_air: %v %v", v, err)
	}
	if v, err := WindChillCOrAir(30, 20); err != nil || v != 30 {
		t.Fatalf("or_air: %v %v", v, err)
	}
	if HeatIndexInFittedRange(math.NaN(), 0.5) || !HeatIndexInFittedRange(90, 0.5) {
		t.Fatal("fitted range")
	}
	bands := map[float64]HumidexBand{
		math.NaN(): HumidexUnder20, 19.9: HumidexUnder20, 20: HumidexFrom20To29,
		30: HumidexFrom30To39, 40: HumidexFrom40To45, 45: HumidexFrom40To45, 45.1: HumidexOver45,
	}
	for h, want := range bands {
		if got := HumidexBandOf(h); got != want {
			t.Fatalf("band(%v) = %v", h, got)
		}
	}
	hi, err := HeatIndexF32(90, 0.85)
	if err != nil || math.Abs(float64(hi)-117.4700859) > 1e-4 {
		t.Fatalf("f32: %v %v", hi, err)
	}
	if _, err := HumidexFromRH(30, 0.5); err != nil {
		t.Fatal(err)
	}
	if _, err := HumidexFromRH32(30, 2); !errors.Is(err, ErrOutOfRange) {
		t.Fatalf("rh 2: %v", err)
	}
}

func TestComfortDoesNotAllocate(t *testing.T) {
	n := testing.AllocsPerRun(100, func() {
		failIf(t, errOf(HeatIndexF(90, 0.85)))
		failIf(t, errOf(HeatIndexC(32, 0.85)))
		failIf(t, errOf(WindChillF(20, 15)))
		failIf(t, errOf(WindChillC(-10, 25)))
		failIf(t, errOf(Humidex(30, 20)))
		failIf(t, errOf(HeatIndexF32(90, 0.85)))
		_ = HumidexBandOf(33)
	})
	if n != 0 {
		t.Fatalf("%v allocations", n)
	}
}

func errOf[T any](_ T, err error) error { return err }

func failIf(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

func num(m map[string]any, k string) float64 {
	if v, ok := m[k].(float64); ok {
		return v
	}
	return 0
}

func runProcessCase(t *testing.T, fn, id string, i, e map[string]any, chk func(string, float64, float64)) error {
	t.Helper()
	var err error
	switch fn {
	case "mix_streams":
		var g MixResult
		g, err = SI.MixStreams(num(i, "m1"), num(i, "t1"), num(i, "w1"), num(i, "m2"), num(i, "t2"), num(i, "w2"), num(i, "pressure"))
		chk(id, g.DryAirFlow, num(e, "dry_air_flow"))
		chk(id, g.TDryBulb, num(e, "t_dry_bulb"))
		chk(id, g.HumRatio, num(e, "hum_ratio"))
		chk(id, g.Enthalpy, num(e, "enthalpy"))
		chk(id, g.RelHum, num(e, "rel_hum"))
		want := false
		if b, ok := e["fog"].(bool); ok {
			want = b
		}
		if g.Fog != want {
			t.Errorf("%s: fog", id)
		}
	case "mix_fraction_for_humidity":
		var g float64
		g, err = MixFractionForHumidity(num(i, "w1"), num(i, "w2"), num(i, "w_target"))
		chk(id, g, num(e, "fraction"))
	case "mix_fraction_for_temperature":
		var g float64
		g, err = SI.MixFractionForTemperature(num(i, "t1"), num(i, "w1"), num(i, "t2"), num(i, "w2"), num(i, "t_target"), num(i, "pressure"))
		chk(id, g, num(e, "fraction"))
	case "sensible_heat":
		var g float64
		g, err = SI.SensibleHeat(num(i, "m"), num(i, "t_in"), num(i, "t_out"), num(i, "w"), num(i, "pressure"))
		chk(id, g, num(e, "q"))
	case "coil_loads":
		var g CoilLoads
		g, err = SI.CoilLoads(num(i, "m"), num(i, "t_in"), num(i, "w_in"), num(i, "t_out"), num(i, "w_out"), num(i, "t_condensate"))
		chk(id, g.CondensateFlow, num(e, "condensate_flow"))
		chk(id, g.Total, num(e, "total"))
		chk(id, g.Sensible, num(e, "sensible"))
		chk(id, g.Latent, num(e, "latent"))
		chk(id, g.SensibleHeatRatio, num(e, "sensible_heat_ratio"))
	default:
		return runProcessCase2(t, fn, id, i, e, chk)
	}
	return err
}

func runProcessCase2(t *testing.T, fn, id string, i, e map[string]any, chk func(string, float64, float64)) error {
	t.Helper()
	var err error
	switch fn {
	case "humidify_steam", "humidify_adiabatic", "coil_bypass":
		var g ProcessState
		switch fn {
		case "humidify_steam":
			g, err = SI.HumidifySteam(num(i, "m"), num(i, "t_in"), num(i, "w_in"), num(i, "steam_flow"), num(i, "steam_enthalpy"), num(i, "pressure"))
		case "humidify_adiabatic":
			g, err = SI.HumidifyAdiabatic(num(i, "t_in"), num(i, "w_in"), num(i, "effectiveness"), num(i, "pressure"))
		default:
			g, err = SI.CoilBypass(num(i, "t_in"), num(i, "w_in"), num(i, "t_apparatus_dew_point"), num(i, "bypass_factor"), num(i, "pressure"))
		}
		chk(id, g.TDryBulb, num(e, "t_dry_bulb"))
		chk(id, g.HumRatio, num(e, "hum_ratio"))
		chk(id, g.Enthalpy, num(e, "enthalpy"))
		chk(id, g.RelHum, num(e, "rel_hum"))
	case "bypass_factor_of":
		var g float64
		g, err = BypassFactorOf(num(i, "h_in"), num(i, "h_out"), num(i, "h_adp"))
		chk(id, g, num(e, "factor"))
	case "dry_air_mass_flow":
		var g float64
		g, err = SI.DryAirMassFlow(num(i, "volume_flow"), num(i, "t"), num(i, "w"), num(i, "pressure"))
		chk(id, g, num(e, "mass_flow"))
	default:
		t.Fatalf("unknown function %s", fn)
	}
	return err
}

func TestProcessMatchesReferenceFile(t *testing.T) {
	f := bytes.NewReader(repoFile(t, processFixture))
	sc := bufio.NewScanner(f)
	sc.Buffer(make([]byte, 1<<20), 1<<20)
	sc.Scan() // header
	chk := func(id string, got, want float64) {
		t.Helper()
		if math.Abs(got-want) > 1e-9*math.Max(math.Max(math.Abs(got), math.Abs(want)), 1) {
			t.Errorf("%s: %v vs %v", id, got, want)
		}
	}
	n := 0
	for sc.Scan() {
		var r struct {
			Function string         `json:"function"`
			ID       string         `json:"id"`
			In       map[string]any `json:"inputs"`
			Exp      map[string]any `json:"expected"`
		}
		if err := json.Unmarshal(sc.Bytes(), &r); err != nil {
			t.Fatal(err)
		}
		i, e, id := r.In, r.Exp, r.ID
		n++
		err := runProcessCase(t, r.Function, id, i, e, chk)
		if err != nil {
			t.Errorf("%s: %v", id, err)
		}
	}
	if n < 60 {
		t.Fatalf("only %d cases", n)
	}
}

func TestProcessInvalidInputsAndIP(t *testing.T) {
	if _, err := SI.MixStreams(0, 20, 0.01, 1, 20, 0.01, 101325); !errors.Is(err, ErrOutOfRange) {
		t.Fatalf("zero flow: %v", err)
	}
	if _, err := SI.CoilLoads(1, 30, 0.01, 12, 0.02, 10); !errors.Is(err, ErrInconsistentInputs) {
		t.Fatalf("w_out above w_in: %v", err)
	}
	if _, err := MixFractionForHumidity(0.01, 0.01, 0.01); !errors.Is(err, ErrInconsistentInputs) {
		t.Fatalf("equal w: %v", err)
	}
	if _, err := SI.HumidifyAdiabatic(25, 0.01, 1.5, 101325); !errors.Is(err, ErrOutOfRange) {
		t.Fatalf("effectiveness: %v", err)
	}
	m, err := IP.MixStreams(1, 50, 0.004, 1, 80, 0.012, 14.696)
	if err != nil || m.TDryBulb < 50 || m.TDryBulb > 80 {
		t.Fatalf("IP mix: %+v %v", m, err)
	}
}
