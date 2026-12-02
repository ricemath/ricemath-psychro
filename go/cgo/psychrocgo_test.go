//go:build cgo

package psychrocgo

import (
	"errors"
	"fmt"
	"math"
	"os"
	"reflect"
	"regexp"
	"strings"
	"sync"
	"testing"

	psychro "github.com/ricemath/ricemath-psychro-rust/go"
	"github.com/ricemath/ricemath-psychro-rust/go/internal/fixture"
)

// decl holds the parameter names of one C declaration of the header.
type decl struct{ inputs, outputs []string }

var declPattern = regexp.MustCompile(`(?m)^int32_t rm_psychro_(\w+?)_(si|ip)(_f32)?\(([^)]*)\);`)

func readDecls(t *testing.T) map[string]decl {
	t.Helper()
	text, err := os.ReadFile("../../capi/generated/ricemath_psychro.h")
	if err != nil {
		t.Fatal(err)
	}
	decls := map[string]decl{}
	for _, m := range declPattern.FindAllStringSubmatch(string(text), -1) {
		precision := "f64"
		if m[3] != "" {
			precision = "f32"
		}
		var d decl
		for _, param := range strings.Split(m[4], ",") {
			fields := strings.Fields(param)
			last := fields[len(fields)-1]
			if strings.HasPrefix(last, "*out_") {
				d.outputs = append(d.outputs, strings.TrimPrefix(last, "*out_"))
			} else {
				d.inputs = append(d.inputs, last)
			}
		}
		decls[m[1]+"/"+m[2]+"/"+precision] = d
	}
	if len(decls) < 100 {
		t.Fatalf("read only %d declarations from the header", len(decls))
	}
	return decls
}

func camel(name string) string {
	var b strings.Builder
	for _, part := range strings.Split(name, "_") {
		b.WriteString(strings.ToUpper(part[:1]) + part[1:])
	}
	return b.String()
}

// conversions are the package functions of psychro for temperature conversions.
var conversions = map[string]any{
	"t_celsius_from_t_kelvin/64":     psychro.TCelsiusFromTKelvin,
	"t_kelvin_from_t_celsius/64":     psychro.TKelvinFromTCelsius,
	"t_fahrenheit_from_t_rankine/64": psychro.TFahrenheitFromTRankine,
	"t_rankine_from_t_fahrenheit/64": psychro.TRankineFromTFahrenheit,
	"t_celsius_from_t_kelvin/32":     psychro.TCelsiusFromTKelvin32,
	"t_kelvin_from_t_celsius/32":     psychro.TKelvinFromTCelsius32,
	"t_fahrenheit_from_t_rankine/32": psychro.TFahrenheitFromTRankine32,
	"t_rankine_from_t_fahrenheit/32": psychro.TRankineFromTFahrenheit32,
}

func goFunction(name, unit string, single bool) (reflect.Value, bool) {
	var receiver any
	switch {
	case unit == "si" && single:
		receiver = psychro.SI32
	case unit == "si":
		receiver = psychro.SI
	case single:
		receiver = psychro.IP32
	default:
		receiver = psychro.IP
	}
	if m := reflect.ValueOf(receiver).MethodByName(camel(name)); m.IsValid() {
		return m, true
	}
	suffix := "/64"
	if single {
		suffix = "/32"
	}
	if f, found := conversions[name+suffix]; found {
		return reflect.ValueOf(f), true
	}
	return reflect.Value{}, false
}

// goBits calls the pure Go function. It returns a function from the C output name to the result bits.
func goBits(fn reflect.Value, single bool, in []float64) (func(output string) uint64, error) {
	args := make([]reflect.Value, len(in))
	for i, v := range in {
		if single {
			args[i] = reflect.ValueOf(float32(v))
		} else {
			args[i] = reflect.ValueOf(v)
		}
	}
	res := fn.Call(args)
	if err, _ := res[1].Interface().(error); err != nil {
		return nil, err
	}
	return func(output string) uint64 {
		v := res[0]
		if v.Kind() == reflect.Struct {
			v = v.FieldByName(camel(output))
		}
		if v.Kind() == reflect.Float32 {
			return uint64(math.Float32bits(float32(v.Float())))
		}
		return math.Float64bits(v.Float())
	}, nil
}

func cBits(name, unit string, single bool, in []float64) ([]uint64, error) {
	if !single {
		out, err := Call(name, unit, in)
		bits := make([]uint64, len(out))
		for i, v := range out {
			bits[i] = math.Float64bits(v)
		}
		return bits, err
	}
	in32 := make([]float32, len(in))
	for i, v := range in {
		in32[i] = float32(v)
	}
	out, err := Call32(name, unit, in32)
	bits := make([]uint64, len(out))
	for i, v := range out {
		bits[i] = uint64(math.Float32bits(v))
	}
	return bits, err
}

// compare checks one call of both implementations and returns a description of a difference.
func compare(name, unit string, single bool, d decl, in []float64) string {
	fn, found := goFunction(name, unit, single)
	if !found {
		return "no Go function"
	}
	goGet, goErr := goBits(fn, single, in)
	want, cErr := cBits(name, unit, single, in)
	if goErr != nil || cErr != nil {
		return compareErrors(d, goErr, cErr)
	}
	for i, output := range d.outputs {
		if got := goGet(output); got != want[i] {
			return "output " + output + " has bits " + fmt.Sprintf("%#x", got) + " in Go and " + fmt.Sprintf("%#x", want[i]) + " in C"
		}
	}
	return ""
}

func compareErrors(d decl, goErr, cErr error) string {
	var goDetail *psychro.Error
	var cDetail *CallError
	if !errors.As(goErr, &goDetail) || !errors.As(cErr, &cDetail) {
		return "one side has no error or a foreign error: Go " + errText(goErr) + ", C " + errText(cErr)
	}
	input := ""
	if cDetail.InputIndex >= 0 && cDetail.InputIndex < len(d.inputs) {
		input = d.inputs[cDetail.InputIndex]
	}
	if goDetail.Kind != cDetail.Kind || goDetail.Input != input {
		return "Go error " + goDetail.Error() + ", C error " + cDetail.Error() + " (input " + input + ")"
	}
	return ""
}

func errText(err error) string {
	if err == nil {
		return "none"
	}
	return err.Error()
}

func TestPureGoHasTheRustBits(t *testing.T) {
	decls := readDecls(t)
	files, err := fixture.Files("../../tests/fixtures")
	if err != nil || len(files) == 0 {
		t.Fatalf("no fixture files: %v", err)
	}
	compared, skipped, failures := 0, 0, 0
	for _, path := range files {
		_, rows, err := fixture.ReadJSONL(path)
		if err != nil {
			t.Fatal(err)
		}
		for _, row := range rows {
			c, s, f := checkRow(t, decls, row)
			compared, skipped, failures = compared+c, skipped+s, failures+f
		}
	}
	t.Logf("compared %d calls of %d files, skipped %d rows without a C function or inputs", compared, len(files), skipped)
	if compared == 0 || failures > 0 {
		t.Fatalf("%d calls compared, %d differ", compared, failures)
	}
}

// checkRow compares both precisions of one row. It returns the counts of calls compared, rows skipped and differences.
func checkRow(t *testing.T, decls map[string]decl, row map[string]any) (compared, skipped, failures int) {
	id, _ := row["id"].(string)
	unit, _ := row["variant"].(string)
	name, _, _ := strings.Cut(strings.TrimPrefix(id, "thermo.psychro."), "/")
	values, _ := row["inputs"].(map[string]any)
	for _, precision := range []string{"f64", "f32"} {
		d, found := decls[name+"/"+unit+"/"+precision]
		if !found {
			skipped++
			continue
		}
		in := make([]float64, len(d.inputs))
		complete := true
		for i, key := range d.inputs {
			v, present := values[key]
			if !present {
				complete = false
				break
			}
			n, err := fixture.Num(v)
			if err != nil {
				t.Fatalf("%s: %v", id, err)
			}
			in[i] = n
		}
		if !complete {
			skipped++
			continue
		}
		compared++
		if diff := compare(name, unit, precision == "f32", d, in); diff != "" {
			failures++
			t.Errorf("%s (%s) inputs %v: %s", id, precision, in, diff)
		}
	}
	return compared, skipped, failures
}

func TestConcurrentCallsAgree(t *testing.T) {
	const count = 64
	inputs := make([][]float64, count)
	want := make([]float64, count)
	for i := range inputs {
		inputs[i] = []float64{float64(i) - 10, 0.5, 101325}
		out, err := Call("t_wet_bulb_from_rel_hum", "si", inputs[i])
		if err != nil {
			t.Fatal(err)
		}
		want[i] = out[0]
	}
	var wg sync.WaitGroup
	for g := 0; g < 8; g++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for n := 0; n < 4*count; n++ {
				i := (n + g*7) % count
				out, err := Call("t_wet_bulb_from_rel_hum", "si", inputs[i])
				if err != nil || math.Float64bits(out[0]) != math.Float64bits(want[i]) {
					t.Errorf("goroutine %d, input %d: got %v, %v, want %v", g, i, out, err, want[i])
					return
				}
			}
		}()
	}
	wg.Wait()
}

func TestCallErrors(t *testing.T) {
	if _, err := Call("sat_vap_pres", "si", []float64{1, 2}); err == nil {
		t.Error("a wrong input count must be an error")
	}
	if _, err := Call("no_such_function", "si", []float64{1}); err == nil {
		t.Error("an unknown name must be an error")
	}
	_, err := Call("rel_hum_from_t_dew_point", "si", []float64{25, 30})
	var detail *CallError
	if !errors.As(err, &detail) || detail.InputIndex < 0 {
		t.Fatalf("expected a CallError that names an input, got %v", err)
	}
	if !errors.Is(err, psychro.ErrInconsistentInputs) && !errors.Is(err, psychro.ErrOutOfRange) {
		t.Errorf("error %v matches no psychro sentinel", err)
	}
}

var sink float64

func BenchmarkSatVapPresGo(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sink, _ = psychro.SI.SatVapPres(25)
	}
}

func BenchmarkSatVapPresCgo(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sink, _ = SatVapPresSI(25)
	}
}

func BenchmarkTWetBulbFromRelHumGo(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sink, _ = psychro.SI.TWetBulbFromRelHum(25, 0.5, 101325)
	}
}

func BenchmarkTWetBulbFromRelHumCgo(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sink, _ = TWetBulbFromRelHumSI(25, 0.5, 101325)
	}
}
