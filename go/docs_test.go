package psychro

import (
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-psychro-rust/go/internal/fixture"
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
	if value.Kind() != reflect.Struct {
		value = reflect.ValueOf([1]float32{float32(value.Float())})
	}
	for i := range want {
		a, b := math.Float32bits(singleOutput(value, i)), math.Float32bits(float32(want[i]))
		if a != b {
			t.Fatalf("%s output %d: bits %08x, want %08x", label, i, a, b)
		}
	}
	return true
}

func TestSingleIsWidenedAndRoundedOnce(t *testing.T) {
	files, err := fixture.Files("../tests/fixtures")
	requireSystemSuccess(t, err)
	successful := map[string]bool{}
	count := 0
	for _, path := range files {
		name := strings.TrimSuffix(filepath.Base(path), ".jsonl")
		_, rows, err := fixture.ReadJSONL(path)
		requireSystemSuccess(t, err)
		for _, raw := range rows {
			row := decodeRow(t, raw)
			in := make([]float64, len(calls[name].inputs))
			for i, input := range calls[name].inputs {
				in[i], err = fixture.Num(row.Inputs[input])
				requireSystemSuccess(t, err)
			}
			s := map[string]*System32{"si": SI32, "ip": IP32}[row.Variant]
			if checkSingle(t, row.ID, name, s, in) {
				successful[row.Variant+"/"+name] = true
			}
			count++
		}
	}
	if len(successful) != 86 {
		t.Fatalf("successful variants: %d, want 86", len(successful))
	}
	for name, fn := range calls {
		for _, s := range []*System32{SI32, IP32} {
			if strings.Contains(name, "celsius") && s == IP32 || strings.Contains(name, "fahrenheit") && s == SI32 {
				continue
			}
			for _, v := range []float64{math.Copysign(0, -1), math.SmallestNonzeroFloat32, math.MaxFloat32, math.NaN(), math.Inf(1), math.Inf(-1), 1.5} {
				in := make([]float64, len(fn.inputs))
				for i := range in {
					in[i] = v
				}
				checkSingle(t, name+" edge", name, s, in)
			}
		}
	}
	t.Logf("checked %d fixture rows, all 86 variants, and floating-point edges", count)
}

func singleOutput(value reflect.Value, i int) float32 {
	if value.Kind() == reflect.Struct {
		return float32(value.Field(i).Float())
	}
	return float32(value.Index(i).Float())
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	source, err := os.ReadFile("example_test.go")
	requireSystemSuccess(t, err)
	doc, err := os.ReadFile("../docs/go.md")
	requireSystemSuccess(t, err)
	var outputs []string
	marked := 0
	for _, example := range strings.Split(string(source), "func ")[1:] {
		if !strings.Contains(example, "// docs:start") {
			continue
		}
		marked++
		code := strings.Split(strings.Split(example, "// docs:start\n")[1], "// docs:end")[0]
		lines := strings.Split(strings.TrimRight(code, "\t\n "), "\n")
		for i := range lines {
			lines[i] = strings.TrimPrefix(lines[i], "\t")
		}
		if !strings.Contains(string(doc), "```go\n"+strings.Join(lines, "\n")+"\n```") {
			t.Errorf("%s: marked code missing from docs/go.md", strings.Split(example, "()")[0])
		}
		output := strings.Split(strings.Split(example, "// Output:\n")[1], "\n}")[0]
		for _, line := range strings.Split(strings.TrimSpace(output), "\n") {
			outputs = append(outputs, strings.TrimPrefix(strings.TrimSpace(line), "// "))
		}
	}
	if marked != 2 {
		t.Fatalf("marked examples: %d, want 2", marked)
	}
	after := strings.Split(string(doc), "<!-- expected output of go/example_test.go -->\n```text\n")
	if len(after) != 2 {
		t.Fatal("docs/go.md: expected output block missing or repeated")
	}
	actual := strings.Split(strings.Split(after[1], "\n```")[0], "\n")
	if len(actual) != len(outputs) {
		t.Fatalf("docs/go.md: output line count %d, want %d", len(actual), len(outputs))
	}
	for i, want := range outputs {
		if actual[i] != want {
			t.Errorf("docs/go.md output line %d: %q, want %q", i+1, actual[i], want)
		}
	}
}
