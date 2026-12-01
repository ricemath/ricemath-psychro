// Package fixture reads the shared reference fixtures without losing decimal precision.
package fixture

import (
	"encoding/json"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"sort"
	"strconv"
)

// ReadJSONL returns header metadata and data rows from a fixture file.
func ReadJSONL(path string) (header map[string]any, rows []map[string]any, err error) {
	f, err := os.Open(path) //nolint:gosec // The caller selects repository fixtures or temporary test files.
	if err != nil {
		return nil, nil, err
	}
	defer func() {
		if closeErr := f.Close(); err == nil {
			err = closeErr
		}
	}()
	decoder := json.NewDecoder(f)
	decoder.UseNumber()
	var first struct{ Header map[string]any }
	if err := decoder.Decode(&first); err != nil {
		return nil, nil, err
	}
	if first.Header == nil {
		return nil, nil, fmt.Errorf("%s: missing header object", path)
	}
	for {
		var row map[string]any
		if err := decoder.Decode(&row); err != nil {
			if err == io.EOF {
				return first.Header, rows, nil
			}
			return nil, nil, err
		}
		if row == nil {
			return nil, nil, fmt.Errorf("%s: expected row object", path)
		}
		rows = append(rows, row)
	}
}

// Num parses a JSON number or decimal string with binary64 rounding.
func Num(v any) (float64, error) {
	switch n := v.(type) {
	case json.Number:
		return strconv.ParseFloat(string(n), 64)
	case string:
		return strconv.ParseFloat(n, 64)
	default:
		return 0, fmt.Errorf("expected number or decimal string, got %T", v)
	}
}
	defer func() { err = errorsOnClose(err, f.Close()) }()
	decoder := json.NewDecoder(f)
	decoder.UseNumber()
	var first map[string]any
	if err := decoder.Decode(&first); err != nil {
		return nil, nil, err
	}
	header, ok := first["header"].(map[string]any)
	if !ok {
		return nil, nil, fmt.Errorf("%s: missing header object", path)
	}
	for {
		var row map[string]any
		if err := decoder.Decode(&row); err != nil {
			if err == io.EOF {
				return header, rows, nil
			}
			return nil, nil, err
		}
		if row == nil {
			return nil, nil, fmt.Errorf("%s: expected row object", path)
		}
		rows = append(rows, row)
	}
}

func errorsOnClose(readErr, closeErr error) error {
	if readErr != nil {
		return readErr
	}
	return closeErr
}

// Num parses a JSON number or a decimal string with binary64 rounding.
func Num(v any) (float64, error) {
	switch n := v.(type) {
	case json.Number:
		return strconv.ParseFloat(string(n), 64)
	case string:
		return strconv.ParseFloat(n, 64)
	default:
		return 0, fmt.Errorf("expected decimal string or JSON number, got %T", v)
	}
}

// Files returns sorted JSONL paths from the four reference routes.
func Files(dir string) ([]string, error) {
	var paths []string
	for _, route := range []string{"oracle", "psychrolib", "coolprop", "table"} {
		matches, err := filepath.Glob(filepath.Join(dir, route, "*.jsonl"))
		if err != nil {
			return nil, err
		}
		paths = append(paths, matches...)
	}
	sort.Strings(paths)
	return paths, nil
}
