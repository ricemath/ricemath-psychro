package psychro

import (
	"encoding/json"
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-psychro-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
}

func TestErrors(t *testing.T) {
	cases := []struct {
		kind       ErrorKind
		sentinel   error
		name, text string
	}{
		{OutOfRange, ErrOutOfRange, "out_of_range", "is out of range"},
		{InconsistentInputs, ErrInconsistentInputs, "inconsistent_inputs", "is inconsistent with the other inputs"},
		{NoConvergence, ErrNoConvergence, "no_convergence", "did not give a converged solution"},
		{NonFinite, ErrNonFinite, "non_finite", "is not a finite number"},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			err := fmt.Errorf("%w", &Error{Kind: tc.kind, Input: "rel_hum"})
			if err.Error() != "input `rel_hum` "+tc.text || tc.kind.String() != tc.name {
				t.Fatal(err)
			}
			for _, other := range cases {
				if errors.Is(err, other.sentinel) != (tc.kind == other.kind) {
					t.Fatal("sentinel mismatch", other.name)
				}
			}
			if errors.Is(err, errors.New(tc.name)) {
				t.Fatal("unrelated error matched")
			}
			var got *Error
			if !errors.As(err, &got) || got.Kind != tc.kind || got.Input != "rel_hum" {
				t.Fatal("lost error fields")
			}
		})
	}
}

func TestTo32(t *testing.T) {
	values := []float64{
		1.0000000596046448, -1.0000000596046448, math.MaxFloat64,
		math.SmallestNonzeroFloat64, math.Copysign(0, -1), math.Inf(1), math.Inf(-1), math.NaN(),
	}
	state := reflect.ValueOf(&MoistAir{}).Elem()
	for i, v := range values {
		state.Field(i).SetFloat(v)
	}
	m, ok := state.Interface().(MoistAir)
	if !ok {
		t.Fatal("invalid state type")
	}
	got := reflect.ValueOf(m.To32())
	if got.NumField() != len(values) {
		t.Fatal("field count changed")
	}
	for i, v := range values {
		want, actual := float32(v), float32(got.Field(i).Float())
		if math.IsNaN(v) {
			if !math.IsNaN(float64(actual)) {
				t.Fatal("NaN lost")
			}
		} else if math.Float32bits(actual) != math.Float32bits(want) {
			t.Fatalf("field %d: incorrect rounding", i)
		}
	}
}

func TestFixtures(t *testing.T) {
	data, err := os.ReadFile("../tests/fixtures/measurements.json")
	if err != nil {
		t.Fatal(err)
	}
	var measurements struct{ Totals struct{ Files, Rows int } }
	if err := json.Unmarshal(data, &measurements); err != nil {
		t.Fatal(err)
	}
	files, err := fixture.Files("../tests/fixtures")
	if err != nil {
		t.Fatal(err)
	}
	if !slices.IsSorted(files) || len(files) != measurements.Totals.Files {
		t.Fatal("file count or ordering")
	}
	count := 0
	for _, path := range files {
		header, rows, err := fixture.ReadJSONL(path)
		if err != nil {
			t.Fatal(err)
		}
		if header["generator"] == nil || header["date"] == nil {
			t.Fatal("missing metadata", path)
		}
		count += len(rows)
	}
	if count != measurements.Totals.Rows {
		t.Fatalf("rows: got %d, want %d", count, measurements.Totals.Rows)
	}
}

func TestFixtureEdges(t *testing.T) {
	for _, v := range []any{json.Number("0.1"), "0.1"} {
		n, err := fixture.Num(v)
		if err != nil || n != 0.1 {
			t.Fatalf("number: %v, %v", n, err)
		}
	}
	for _, v := range []any{nil, 1.0, "invalid", json.Number("invalid")} {
		if _, err := fixture.Num(v); err == nil {
			t.Fatal("accepted invalid number", v)
		}
	}
	dir := t.TempDir()
	if _, _, err := fixture.ReadJSONL(filepath.Join(dir, "missing")); err == nil {
		t.Fatal("missing file accepted")
	}
	for _, text := range []string{"", "null", "[]", "{", "{\"header\":{}}\n{"} {
		path := filepath.Join(dir, "bad.jsonl")
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, _, err := fixture.ReadJSONL(path); err == nil {
			t.Fatal("invalid fixture accepted", text)
		}
	}
	path := filepath.Join(dir, "numbers.jsonl")
	if err := os.WriteFile(path, []byte("{\"header\":{\"generator\":\"test\",\"date\":\"test\"}}\n{\"n\":9007199254740993}\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	_, rows, err := fixture.ReadJSONL(path)
	if err != nil {
		t.Fatal(err)
	}
	if rows[0]["n"] != json.Number("9007199254740993") {
		t.Fatal("number precision lost")
	}
}
