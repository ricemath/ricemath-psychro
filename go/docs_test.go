package psychro

import (
	"fmt"
	"io/fs"
	"math"
	"os"
	"os/exec"
	"path/filepath"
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

func checkSingle(t *testing.T, name string, s *System32, in []float64) {
	t.Helper()
	args := make([]reflect.Value, len(in))
	for i, v := range in {
		args[i] = reflect.ValueOf(float32(v))
		in[i] = float64(float32(v))
	}
	got := singleFunction(name, s).Call(args)
	// The inverse domain is rounded in the caller type, before widening endpoints.
	reference := make([]float64, 0, len(in))
	for index, value := range in {
		if name == "t_dew_point_from_vap_pres" && index == 1 {
			for _, end := range []float64{s.s.pwsMin, s.s.pwsMax} {
				if value == float64(float32(end)) {
					value = end
				}
			}
		}
		reference = append(reference, value)
	}
	want, err := calls[name].call(s.s, reference)
	if !reflect.DeepEqual(got[1].Interface(), err) {
		t.Fatalf("%s: error %v, want %v", name, got[1].Interface(), err)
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
			t.Fatalf("%s output %d: bits %08x, want %08x", name, i, a, b)
		}
	}
}

func TestSingleIsWidenedAndRoundedOnce(t *testing.T) {
	table := make(map[string]entry, len(calls))
	for name, fn := range calls {
		table[name] = entry{fn.inputs, fn.outputs, func(s *System, in []float64) ([]float64, error) {
			s32 := map[*System]*System32{SI: SI32, IP: IP32}[s]
			checkSingle(t, name, s32, append([]float64(nil), in...))
			return fn.call(s, in)
		}}
	}
	r := replay(t, table) // Reads every route through internal/fixture, including related calls.
	if len(r.failures) != 0 {
		t.Fatal(r.failures)
	}
	for _, v := range []float64{math.Copysign(0, -1), math.SmallestNonzeroFloat32, math.MaxFloat32, math.NaN(), math.Inf(1), math.Inf(-1), 1.5} {
		for _, s := range []*System32{SI32, IP32} {
			checkSingle(t, "dry_air_enthalpy", s, []float64{v})
		}
	}
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	source, err := os.ReadFile("example_test.go")
	requireSystemSuccess(t, err)
	doc := repoFile(t, "docs/go.md")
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

func goFile(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestReadmeHasSectionsInOrder(t *testing.T) {
	readme := goFile(t, "README.md")
	if !strings.HasPrefix(readme, "# psychro, for Go\n") {
		t.Fatal("README.md: title missing")
	}
	last := 0
	for _, h := range []string{"## Install", "## Quick start", "## Functions", "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes"} {
		i := strings.Index(readme, "\n"+h+"\n")
		if i < 0 || i <= last {
			t.Fatalf("README.md: section %q missing or out of order", h)
		}
		last = i
	}
	if !strings.Contains(readme, "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/psychro.svg)](https://pkg.go.dev/ricemath.com/psychro)") {
		t.Fatal("README.md: badge missing")
	}
}

func TestReadmeHoldsTheFirstExample(t *testing.T) {
	source := goFile(t, "example_test.go")
	m := regexp.MustCompile(`(?s)// docs:start\n(.*?)\t// docs:end.*?// Output:\n(.*?)\n}`).FindStringSubmatch(source)
	if m == nil {
		t.Fatal("example_test.go: no marked example")
	}
	code := strings.TrimPrefix(strings.ReplaceAll(strings.TrimRight(m[1], "\t\n "), "\n\t", "\n"), "\t")
	readme := goFile(t, "README.md")
	_, after, _ := strings.Cut(readme, "```go\npackage main\n")
	block, _, _ := strings.Cut(after, "\n```")
	_, body, ok := strings.Cut(block, "func main() {\n")
	if !ok {
		t.Fatal("README.md: func main missing")
	}
	got := strings.TrimPrefix(strings.ReplaceAll(strings.TrimSuffix(body, "\n}"), "\n\t", "\n"), "\t")
	if got != code {
		t.Errorf("README.md go block differs from the example:\n%s\nwant:\n%s", got, code)
	}
	_, after, _ = strings.Cut(readme, "```text\n")
	text, _, _ := strings.Cut(after, "\n```")
	want := strings.Split(strings.ReplaceAll(m[2], "\t// ", ""), "\n")
	have := strings.Split(text, "\n")
	if len(have) != len(want) {
		t.Fatalf("README.md output: %d lines, want %d", len(have), len(want))
	}
	for i := range want {
		if have[i] != want[i] {
			t.Errorf("README.md output line %d: %q, want %q", i+1, have[i], want[i])
		}
	}
}

func TestDocLinksAreRelativeOrHTTPS(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]*)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(goFile(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, target)
				continue
			}
			if _, err := os.Stat(strings.SplitN(target, "#", 2)[0]); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestChangelogTopVersionIsVersion(t *testing.T) {
	log := goFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(log)
	if len(m) < 2 || m[1] != Version {
		t.Fatalf("CHANGELOG.md top version %v, want %s", m, Version)
	}
	if !strings.Contains(log, "go/v<version>") {
		t.Error("CHANGELOG.md: tag form go/v<version> missing")
	}
}

func TestNoReplaceLineInGoFiles(t *testing.T) {
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	bad := regexp.MustCompile(`replace\s+ricemath\.com/psychro|github\.com/ricemath/ricemath-psychro-rust/go`)
	for _, e := range entries {
		if e.IsDir() || e.Name() == "docs_test.go" {
			continue
		}
		if bad.MatchString(goFile(t, e.Name())) {
			t.Errorf("%s: names a replace line or the old repository path", e.Name())
		}
	}
}

// TestReadmeExamplesRun runs each example block of README.md and compares its output with the
// block after it. A block with "package main" is a program. Other blocks are function bodies.
func TestReadmeExamplesRun(t *testing.T) {
	blocks := regexp.MustCompile("(?s)```go\n(.*?)```\n\nOutput:\n\n```text\n(.*?)```").FindAllStringSubmatch(goFile(t, "README.md"), -1)
	if len(blocks) < 47 {
		t.Fatalf("README.md: %d example blocks, want at least 47", len(blocks))
	}
	module, err := filepath.Abs(".")
	requireSystemSuccess(t, err)
	dir := t.TempDir()
	gomod := "module example\n\ngo 1.24\n\nrequire ricemath.com/psychro v0.0.0\n\nreplace ricemath.com/psychro => " + module + "\n"
	requireSystemSuccess(t, os.WriteFile(filepath.Join(dir, "go.mod"), []byte(gomod), 0o600))
	run := func(source string) string {
		t.Helper()
		requireSystemSuccess(t, os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600))
		cmd := exec.Command("go", "run", ".")
		cmd.Dir = dir
		cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOWORK=off")
		out, err := cmd.CombinedOutput()
		if err != nil {
			t.Fatalf("go run: %v\n%s", err, out)
		}
		return string(out)
	}
	var bodies, wants []string
	for _, b := range blocks {
		if strings.HasPrefix(b[1], "package main") {
			if got := run(b[1]); got != b[2] {
				t.Errorf("program output %q, want %q", got, b[2])
			}
			continue
		}
		bodies = append(bodies, b[1])
		wants = append(wants, b[2])
	}
	var program strings.Builder
	program.WriteString("package main\n\nimport (\n\t\"fmt\"\n\n\tpsychro \"ricemath.com/psychro\"\n)\n\n")
	for i, body := range bodies {
		fmt.Fprintf(&program, "func example%d() {\n%s}\n\n", i, body)
	}
	program.WriteString("func main() {\n")
	for i := range bodies {
		fmt.Fprintf(&program, "\tfmt.Println(\"=== %d\")\n\texample%d()\n", i, i)
	}
	program.WriteString("}\n")
	parts := regexp.MustCompile(`(?m)^=== \d+\n`).Split(run(program.String()), -1)[1:]
	if len(parts) != len(wants) {
		t.Fatalf("%d outputs, want %d", len(parts), len(wants))
	}
	for i := range wants {
		if parts[i] != wants[i] {
			t.Errorf("example %d output %q, want %q", i, parts[i], wants[i])
		}
	}
}
