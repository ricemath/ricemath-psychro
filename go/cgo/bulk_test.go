//go:build cgo && ricemath_capi

package psychrocgo

import (
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func summaryFields(s Summary) []float64 {
	return []float64{float64(s.Count), float64(s.Failed), s.Mean, s.StdDev, s.Min, float64(s.MinRow), s.Max, float64(s.MaxRow)}
}

func checkStatistics(t *testing.T, s *Statistics, want []string) {
	t.Helper()
	r := s.Result()
	got := summaryFields(r.Summary)
	got = append(got, float64(r.Below[0]), float64(r.AtOrAbove[0]))
	for _, c := range r.Counts {
		got = append(got, float64(c))
	}
	got = append(got, float64(r.HistBelow), float64(r.HistAbove))
	for _, g := range r.Groups {
		got = append(got, summaryFields(g)...)
	}
	if len(got) != len(want) {
		t.Fatal("field count", len(got), len(want))
	}
	for i, v := range got {
		w, err := strconv.ParseFloat(want[i], 64)
		if err != nil {
			t.Fatal(err)
		}
		if !(math.IsNaN(v) && math.IsNaN(w)) && math.Abs(v-w) > 1e-9*math.Max(1, math.Abs(w)) || math.IsNaN(v) != math.IsNaN(w) {
			t.Fatalf("field %d: %v != %v", i, v, w)
		}
	}
}

// Given BULK-4 reference rows, when bulk/statistics/merge run, then every named field agrees with Rust.
func TestBulkStatistics(t *testing.T) {
	data, err := os.ReadFile("../../target/gate/bulk-reference.tsv")
	if err != nil {
		t.Fatal("run cargo test --test bulk_statistics_compiled first:", err)
	}
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		f := strings.Split(line, "\t")
		n, err := strconv.Atoi(f[2])
		if err != nil {
			t.Fatal(err)
		}
		t.Run(f[0]+f[1]+f[2]+f[3], func(t *testing.T) { replayBulk(t, f, n) })
	}
}

func replayBulk(t *testing.T, f []string, n int) {
	t.Helper()
	cols, ids := bulkInputs(f[0], n, f[3] == "true")
	options := StatisticsOptions{Summary: true, Limits: []float64{50000}, Low: 0, High: 100000, Bins: 10, GroupIDs: ids, GroupCount: 3}
	all, code := NewStatistics(options)
	if code != 0 {
		t.Fatal(code)
	}
	got := BulkWithStatistics(f[0], f[1], cols, all, 0, true)
	plain := Bulk(f[0], f[1], cols)
	if got.Code != 0 || plain.Code != 0 {
		t.Fatal(got.Code, plain.Code)
	}
	for i, v := range got.Values {
		if math.Float64bits(v) != math.Float64bits(plain.Values[i]) || got.Status[i] != plain.Status[i] {
			t.Fatal("plain call changed", i)
		}
	}
	checkStatistics(t, all, f[4:])
	for _, cut := range []int{0, n / 2, n} {
		left, _ := NewStatistics(options)
		right, _ := NewStatistics(options)
		part := make([][]float64, len(cols))
		for j := range cols {
			part[j] = cols[j][:cut]
		}
		a := BulkWithStatistics(f[0], f[1], part, left, 0, false)
		for j := range cols {
			part[j] = cols[j][cut:]
		}
		row, err := strconv.ParseUint(strconv.Itoa(cut), 10, 64)
		if err != nil {
			t.Fatal(err)
		}
		b := BulkWithStatistics(f[0], f[1], part, right, row, false)
		if a.Code != 0 || b.Code != 0 || left.Merge(right) != 0 || len(a.Values) != 0 {
			t.Fatal("split failed")
		}
		checkStatistics(t, left, f[4:])
	}
}

// Given invalid C options, when called, then the numeric C status survives.
func TestBulkStatus(t *testing.T) {
	bad, _ := NewStatistics(StatisticsOptions{Summary: true, Low: 1, High: 0, Bins: 2})
	in := [][]float64{{20}, {0.01}}
	if BulkWithStatistics("moist_air_enthalpy", "si", in, bad, 0, true).Code != 11 {
		t.Fatal("histogram status")
	}
	good, _ := NewStatistics(StatisticsOptions{Summary: true})
	if good.Merge(bad) != 11 || good.Merge(good) != 11 {
		t.Fatal("merge status")
	}
	if BulkWithStatistics("moist_air_enthalpy", "si", in, good, math.MaxUint64, true).Code != 11 {
		t.Fatal("row overflow status")
	}
	grouped, _ := NewStatistics(StatisticsOptions{GroupIDs: []uint32{3}, GroupCount: 3})
	if BulkWithStatistics("moist_air_enthalpy", "si", in, grouped, 0, true).Code != 11 {
		t.Fatal("group status")
	}
}

func bulkInputs(name string, n int, failed bool) ([][]float64, []uint32) {
	cols := [][]float64{make([]float64, n), make([]float64, n)}
	ids := make([]uint32, n)
	if name == "moist_air_volume" || name == "moist_air_density" {
		cols = append(cols, make([]float64, n))
	}
	for i := range n {
		cols[0][i] = float64(i % 45)
		if failed || i%7 == 3 {
			cols[0][i] = math.NaN()
		}
		cols[1][i] = float64(0.00001*float64(i%100)) + 0.002
		if name == "dry_air_density" || name == "hum_ratio_from_vap_pres" {
			cols[1][i] = 101325
		}
		if len(cols) == 3 {
			cols[2][i] = 101325
		}
		ids[i] = uint32(i % 3)
	}
	return cols, ids
}
