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
	method := regexp.MustCompile(`(^|_)[a-z]`).ReplaceAllStringFunc(name, func(s string) string { return strings.ToUpper(strings.TrimPrefix(s, "_")) })
	return reflect.ValueOf(s).MethodByName(method)
}

func checkSingle(t *testing.T, label, name string, s *System32, in []float64) {
	t.Helper()
	args := make([]reflect.Value, len(in))
	for i, v := range in {
		args[i] = reflect.ValueOf(float32(v))
		in[i] = float64(float32(v))
	}
	f := singleFunction(name, s)
	got := f.Call(args)
	want, err := calls[name].call(s.s, in)
	if !reflect.DeepEqual(got[1].Interface(), err) {
		t.Fatalf("%s: error %v, want %v", label, got[1].Interface(), err)
	}
	if err != nil {
		return
	}
	for i := range want {
		value := got[0]
		if value.Kind() == reflect.Struct {
			value = value.Field(i)
		}
		a, b := math.Float32bits(float32(value.Float())), math.Float32bits(float32(want[i]))
		if a != b {
			t.Fatalf("%s output %d: bits %08x, want %08x", label, i, a, b)
		}
	}
}

func TestSingleIsWidenedAndRoundedOnce(t *testing.T) {
	table := make(map[string]entry, len(calls))
	for name, fn := range calls {
		table[name] = entry{fn.inputs, fn.outputs, func(s *System, in []float64) ([]float64, error) {
			s32 := map[*System]*System32{SI: SI32, IP: IP32}[s]
			checkSingle(t, name, name, s32, append([]float64(nil), in...))
			return fn.call(s, in)
		}}
	}
	r := replay(t, table) // Reads every route through internal/fixture, including related calls.
	if len(r.failures) != 0 {
		t.Fatal(r.failures)
	}
	for _, v := range []float64{math.Copysign(0, -1), math.SmallestNonzeroFloat32, math.MaxFloat32, math.NaN(), math.Inf(1), math.Inf(-1), 1.5} {
		for _, s := range []*System32{SI32, IP32} {
			checkSingle(t, "enthalpy edge", "dry_air_enthalpy", s, []float64{v})
		}
	}
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	source, err := os.ReadFile("example_test.go")
	requireSystemSuccess(t, err)
	doc, err := os.ReadFile("../docs/go.md")
	requireSystemSuccess(t, err)
	marked := regexp.MustCompile(`(?s)// docs:start\n(.*?)\t// docs:end.*?// Output:\n(.*?)\n}`).FindAllStringSubmatch(string(source), -1)
	if len(marked) != 2 {
		t.Fatalf("marked examples: %d, want 2", len(marked))
	}
	outputs := make([]string, 0, len(marked))
	for _, example := range marked {
		code := strings.TrimPrefix(strings.ReplaceAll(strings.TrimRight(example[1], "\t\n "), "\n\t", "\n"), "\t")
		if !strings.Contains(string(doc), "```go\n"+code+"\n```") {
			t.Errorf("docs/go.md: marked code missing: %s", code)
		}
		outputs = append(outputs, strings.Split(strings.ReplaceAll(example[2], "\t// ", ""), "\n")...)
	}
	_, after, found := strings.Cut(string(doc), "<!-- expected output of go/example_test.go -->\n```text\n")
	if !found || strings.Contains(after, "<!-- expected output of go/example_test.go -->") {
		t.Fatal("docs/go.md: expected output block missing or repeated")
	}
	actual := strings.Split(strings.Split(after, "\n```")[0], "\n")
	if len(actual) != len(outputs) {
		t.Fatalf("docs/go.md: output line count %d, want %d", len(actual), len(outputs))
	}
	for i, line := range outputs {
		if actual[i] != line {
			t.Errorf("docs/go.md output line %d: %q, want %q", i+1, actual[i], line)
		}
	}
}
