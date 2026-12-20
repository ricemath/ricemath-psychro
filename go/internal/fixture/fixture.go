// Package fixture reads the shared reference fixtures without losing decimal precision.
package fixture

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"sort"
	"strconv"
	"strings"
)

// ReadJSONL returns header metadata and data rows from a fixture file.
func ReadJSONL(path string) (header map[string]any, rows []map[string]any, err error) {
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		return nil, nil, err
	}
	p := jsonParser{src: data}
	firstVal, err := p.parseValue()
	if err != nil {
		return nil, nil, err
	}
	firstObj, ok := firstVal.(map[string]any)
	if !ok {
		return nil, nil, fmt.Errorf("%s: missing header object", path)
	}
	header = findHeader(firstObj)
	if header == nil {
		return nil, nil, fmt.Errorf("%s: missing header object", path)
	}
	for !p.eof() {
		val, err := p.parseValue()
		if err != nil {
			return nil, nil, err
		}
		row, ok := val.(map[string]any)
		if !ok || row == nil {
			return nil, nil, fmt.Errorf("%s: expected row object", path)
		}
		rows = append(rows, row)
	}
	return header, rows, nil
}

func findHeader(obj map[string]any) map[string]any {
	if h, ok := obj["header"].(map[string]any); ok {
		return h
	}
	for k, v := range obj {
		if strings.EqualFold(k, "header") {
			if h, ok := v.(map[string]any); ok {
				return h
			}
		}
	}
	return nil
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
