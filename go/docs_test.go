package psychro

import (
	"math"
	"os"
	"reflect"
	"regexp"
	"strings"
	"testing"
)

func singleFunction(name string, s *System32) reflect.Value {
	conversions := map[string]any{
		"t_celsius_from_t_kelvin":     TCelsiusFromTKelvin32,
		"t_kelvin_from_t_celsius":     TKelvinFromTCelsius32,
		"t_fahrenheit_from_t_rankine": TFahrenheitFromTRankine32,
		"t_rankine_from_t_fahrenheit": TRankineFromTFahrenheit32,
	}
	if f, ok := conversions[name]; ok {
		return reflect.ValueOf(f)
	}
	var method strings.Builder
	for _, part := range strings.Split(name, "_") {
		method.WriteString(strings.ToUpper(part[:1]) + part[1:])
	}
	return reflect.ValueOf(s).MethodByName(method.String())
}

func checkSingle(t *testing.T, label, name string, s *System32, in []float64) bool {
	t.Helper()
	args := make([]reflect.Value, len(in))
	for i, v := range in {
		args[i] = reflect.ValueOf(float32(v))
		in[i] = float64(float32(v))
	}
	f := singleFunction(name, s)
	if !f.IsValid() {
		t.Fatalf("%s: missing System32 method", name)
	}
	got := f.Call(args)
	want, err := calls[name].call(s.s, in)
	if !reflect.DeepEqual(got[1].Interface(), err) {
		t.Fatalf("%s: error %v, want %v", label, got[1].Interface(), err)
	}
	if err != nil {
		return false
	}
	value := got[0]
	for i := range want {
		a, b := math.Float32bits(singleOutput(value, i)), math.Float32bits(float32(want[i]))
		if a != b {
			t.Fatalf("%s output %d: bits %08x, want %08x", label, i, a, b)
		}
	}
	return true
}

func TestSingleIsWidenedAndRoundedOnce(t *testing.T) {
	table := make(map[string]entry, len(calls))
	successful := map[struct {
		s    *System
		name string
	}]bool{}
	for name, fn := range calls {
		wrapped := fn
		wrapped.call = func(s *System, in []float64) ([]float64, error) {
			s32 := map[*System]*System32{SI: SI32, IP: IP32}[s]
			if checkSingle(t, name, name, s32, append([]float64(nil), in...)) {
				successful[struct {
					s    *System
					name string
				}{s, name}] = true
			}
			return fn.call(s, in)
		}
		table[name] = wrapped
	}
	r := replay(t, table) // Reads every route through internal/fixture, including related calls.
	if len(r.failures) != 0 || len(successful) != 86 {
		t.Fatalf("successful variants %d, replay failures %v", len(successful), r.failures)
	}
	for _, v := range []float64{math.Copysign(0, -1), math.SmallestNonzeroFloat32, math.MaxFloat32, math.NaN(), math.Inf(1), math.Inf(-1), 1.5} {
		for _, s := range []*System32{SI32, IP32} {
			checkSingle(t, "enthalpy edge", "dry_air_enthalpy", s, []float64{v})
		}
	}
	t.Logf("checked %d fixture rows and all 86 variants", r.rows)
}

func singleOutput(value reflect.Value, i int) float32 {
	if value.Kind() == reflect.Struct {
		return float32(value.Field(i).Float())
	}
	return float32(value.Float())
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	source, err := os.ReadFile("example_test.go")
	requireSystemSuccess(t, err)
	doc, err := os.ReadFile("../docs/go.md")
	requireSystemSuccess(t, err)
	marked := regexp.MustCompile(`(?s)// docs:start
(.*?)	// docs:end.*?// Output:
(.*?)
}`).FindAllStringSubmatch(string(source), -1)
	if len(marked) != 2 {
		t.Fatalf("marked examples: %d, want 2", len(marked))
	}
	var outputs []string
	for _, example := range marked {
		code := strings.TrimPrefix(strings.ReplaceAll(strings.TrimRight(example[1], "\t\n "), "\n\t", "\n"), "\t")
		if !strings.Contains(string(doc), "```go\n"+code+"\n```") {
			t.Errorf("docs/go.md: marked code missing: %s", code)
		}
		outputs = append(outputs, strings.Split(strings.ReplaceAll(strings.TrimSpace(example[2]), "\n\t// ", "\n"), "\n")...)
	}
	expected := strings.TrimPrefix(strings.Join(outputs, "\n"), "// ")
	expected = strings.ReplaceAll(expected, "\n// ", "\n")
	after := strings.Split(string(doc), "<!-- expected output of go/example_test.go -->\n```text\n")
	if len(after) != 2 {
		t.Fatal("docs/go.md: expected output block missing or repeated")
	}
	actual := strings.Split(strings.Split(after[1], "\n```")[0], "\n")
	want := strings.Split(expected, "\n")
	if len(actual) != len(want) {
		t.Fatalf("docs/go.md: output line count %d, want %d", len(actual), len(want))
	}
	for i, line := range want {
		if actual[i] != line {
			t.Errorf("docs/go.md output line %d: %q, want %q", i+1, actual[i], line)
		}
	}
}
