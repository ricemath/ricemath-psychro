package fixture

import (
	"encoding/json"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"
)

func TestReadJSONLParsesValues(t *testing.T) {
	t.Parallel()
	dir := t.TempDir()
	path := filepath.Join(dir, "sample.jsonl")
	content := strings.Join([]string{
		`{"header":{"generator":"test","date":"2026-01-01"}}`,
		`{"str":"a\"b\\c\/d\b\f\n\r\t\u0041\uD83D\uDE00","num":-12.34e+5,"int":9007199254740993,"zero":0,"bools":[true,false,null],"nested":{"empty":[],"obj":{}}}`,
	}, "\n") + "\n"
	if err := os.WriteFile(path, []byte(content), 0o600); err != nil {
		t.Fatal(err)
	}
	header, rows, err := ReadJSONL(path)
	if err != nil {
		t.Fatalf("ReadJSONL failed: %v", err)
	}
	if header["generator"] != "test" || header["date"] != "2026-01-01" {
		t.Fatalf("unexpected header: %#v", header)
	}
	if len(rows) != 1 {
		t.Fatalf("got %d rows, want 1", len(rows))
	}
	row := rows[0]
	wantStr := "a\"b\\c/d\b\f\n\r\tA\U0001F600"
	if row["str"] != wantStr {
		t.Fatalf("str: got %q, want %q", row["str"], wantStr)
	}
	if row["num"] != json.Number("-12.34e+5") || row["int"] != json.Number("9007199254740993") || row["zero"] != json.Number("0") {
		t.Fatalf("numbers: %#v", row)
	}
	wantBools := []any{true, false, nil}
	if !reflect.DeepEqual(row["bools"], wantBools) {
		t.Fatalf("bools: got %#v, want %#v", row["bools"], wantBools)
	}
}

func TestReadJSONLErrors(t *testing.T) {
	t.Parallel()
	cases := []struct {
		name    string
		content string
	}{
		{"empty", ""},
		{"no_header", `{"other":{}}`},
		{"header_not_object", `{"header":123}`},
		{"first_not_object", `[]`},
		{"null_row", "{\"header\":{}}\nnull\n"},
		{"array_row", "{\"header\":{}}\n[]\n"},
		{"bad_literal", "{\"header\":{}}\n{\"a\":tru}\n"},
		{"bad_escape", "{\"header\":{}}\n{\"a\":\"\\x\"}\n"},
		{"bad_unicode", "{\"header\":{}}\n{\"a\":\"\\u123Z\"}\n"},
		{"bad_number", "{\"header\":{}}\n{\"a\":1.}\n"},
		{"unterminated_string", "{\"header\":{}}\n{\"a\":\"abc}\n"},
		{"control_char", "{\"header\":{}}\n{\"a\":\"\x01\"}\n"},
		{"deep_nesting", "{\"header\":{}}\n" + strings.Repeat("[", maxJSONDepth+2) + strings.Repeat("]", maxJSONDepth+2)},
	}
	dir := t.TempDir()
	for _, tc := range cases {
		path := filepath.Join(dir, tc.name+".jsonl")
		if err := os.WriteFile(path, []byte(tc.content), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, _, err := ReadJSONL(path); err == nil {
			t.Errorf("%s: expected error, got nil", tc.name)
		}
	}
}
