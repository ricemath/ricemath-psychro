//go:build cgo && ricemath_capi

package psychrocgo

/*
#include "ricemath_psychro.h"
typedef struct { RmBatchStats s; uint64_t counts[256]; RmSummary groups[64]; } rm_go_stats;
static void attach(rm_go_stats *s) { s->s.counts=s->counts; s->s.groups=s->groups; }
static void detach(rm_go_stats *s) { s->s.counts=NULL; s->s.groups=NULL; s->s.group_ids=NULL; }
static int32_t init_stats(rm_go_stats *s) {
    int32_t c=rm_psychro_stats_init(&s->s,sizeof s->s);
    for (int i=0;i<64;i++) s->groups[i]=s->s.summary;
    return c;
}
static int32_t merge_stats(rm_go_stats *d, rm_go_stats *s) {
    attach(d); attach(s); int32_t c=rm_psychro_stats_merge(&d->s,&s->s); detach(d); detach(s); return c;
}
#define BULK_CASE(i,n,u) case i: c=rm_psychro_##n##_##u##_batch_stats(nrows,a,b,out,status,first,s); break
#define BULK3_CASE(i,n,u) case i: c=rm_psychro_##n##_##u##_batch_stats(nrows,a,b,p,out,status,first,s); break
static int32_t run_bulk(int fn, size_t nrows, const double *a, const double *b, const double *p,
    double *out, int32_t *status, uint64_t first, rm_go_stats *st, const uint32_t *ids) {
    RmBatchStats *s=st ? &st->s : NULL; int32_t c=11;
    if(st) { attach(st); s->group_ids=ids; }
    switch(fn) {
    BULK_CASE(0,moist_air_enthalpy,si); BULK_CASE(1,t_dry_bulb_from_enthalpy_and_hum_ratio,si);
    BULK3_CASE(2,moist_air_volume,si); BULK3_CASE(3,moist_air_density,si);
    BULK_CASE(4,dry_air_density,si); BULK_CASE(5,hum_ratio_from_vap_pres,si);
    BULK_CASE(6,moist_air_enthalpy,ip); BULK_CASE(7,t_dry_bulb_from_enthalpy_and_hum_ratio,ip);
    BULK3_CASE(8,moist_air_volume,ip); BULK3_CASE(9,moist_air_density,ip);
    BULK_CASE(10,dry_air_density,ip); BULK_CASE(11,hum_ratio_from_vap_pres,ip);
    }
    if(st) detach(st); return c;
}
*/
import "C"

// StatisticsOptions selects the parts of a bulk statistics result. Group IDs index the whole file.
type StatisticsOptions struct {
	Summary    bool
	Limits     []float64
	Low, High  float64
	Bins       int
	GroupIDs   []uint32
	GroupCount int
}

// Summary holds the C library summary, including absolute row numbers for extremes.
type Summary struct {
	Count, Failed          uint64
	Mean, StdDev, Min, Max float64
	MinRow, MaxRow         uint64
}

// Statistics retains the C running state. Use one per goroutine, then Merge.
type Statistics struct {
	raw *C.rm_go_stats
	ids []C.uint32_t
}

// NewStatistics makes empty statistics. Code 11 means invalid options.
func NewStatistics(o StatisticsOptions) (*Statistics, int32) {
	if len(o.Limits) > 8 || o.Bins < 0 || o.Bins > 256 || o.GroupCount < 0 || o.GroupCount > 64 {
		return nil, 11
	}
	s := &Statistics{raw: new(C.rm_go_stats)}
	raw := s.raw
	C.init_stats(raw)
	if o.Summary {
		s.raw.s.flags |= 1
	}
	if len(o.Limits) > 0 {
		s.raw.s.flags |= 2
	}
	s.raw.s.n_limits = C.uint32_t(len(o.Limits))
	for i, v := range o.Limits {
		s.raw.s.limit[i] = C.double(v)
	}
	if o.Bins > 0 {
		s.raw.s.flags |= 4
	}
	s.raw.s.bins = C.size_t(o.Bins)
	s.raw.s.low = C.double(o.Low)
	s.raw.s.high = C.double(o.High)
	if o.GroupIDs != nil {
		s.raw.s.flags |= 8
	}
	s.raw.s.n_groups = C.size_t(o.GroupCount)
	s.raw.s.n_group_ids = C.size_t(len(o.GroupIDs))
	s.ids = make([]C.uint32_t, len(o.GroupIDs))
	for i, v := range o.GroupIDs {
		s.ids[i] = C.uint32_t(v)
	}
	return s, 0
}

// StatisticsResult exposes named fields without exposing the private running state.
type StatisticsResult struct {
	Low, High                float64
	Summary                  Summary
	Limits                   []float64
	Below, AtOrAbove, Counts []uint64
	HistBelow, HistAbove     uint64
	Groups                   []Summary
}

func summary(s C.RmSummary) Summary {
	return Summary{uint64(s.count), uint64(s.failed), float64(s.mean), float64(s.std_dev), float64(s.min), float64(s.max), uint64(s.min_row), uint64(s.max_row)}
}

// Result copies the named fields of the current statistics.
func (s *Statistics) Result() StatisticsResult {
	r := StatisticsResult{Low: float64(s.raw.s.low), High: float64(s.raw.s.high), Summary: summary(s.raw.s.summary), HistBelow: uint64(s.raw.s.hist_below), HistAbove: uint64(s.raw.s.hist_above)}
	for i := 0; i < int(s.raw.s.n_limits); i++ {
		r.Limits = append(r.Limits, float64(s.raw.s.limit[i]))
		r.Below = append(r.Below, uint64(s.raw.s.below[i]))
		r.AtOrAbove = append(r.AtOrAbove, uint64(s.raw.s.at_or_above[i]))
	}
	for i := 0; i < int(s.raw.s.bins); i++ {
		r.Counts = append(r.Counts, uint64(s.raw.counts[i]))
	}
	for i := 0; i < int(s.raw.s.n_groups); i++ {
		r.Groups = append(r.Groups, summary(s.raw.groups[i]))
	}
	return r
}

// Merge adds another part through the C library. Different options return code 11.
func (s *Statistics) Merge(other *Statistics) int32 {
	if s == nil || other == nil {
		return 5
	}
	if s == other {
		return 11
	}
	dest, source := s.raw, other.raw
	return int32(C.merge_stats(dest, source))
}

// BulkResult holds the call code, optional values, and per-row C status codes.
type BulkResult struct {
	Code   int32
	Values []float64
	Status []int32
	Stats  *Statistics
}

// Bulk calculates a column without statistics, in SI or IP units.
func Bulk(name, unit string, inputs [][]float64) BulkResult {
	return BulkWithStatistics(name, unit, inputs, nil, 0, true)
}

// BulkWithStatistics calculates a column and updates stats. False values omits result storage.
func BulkWithStatistics(name, unit string, inputs [][]float64, stats *Statistics, firstRow uint64, values bool) BulkResult {
	fn := bulkFunction(name, unit, inputs)
	if fn < 0 {
		return BulkResult{Code: 11}
	}
	cols, valid := bulkColumns(inputs)
	if !valid {
		return BulkResult{Code: 11}
	}
	n := len(inputs[0])
	var raw *C.rm_go_stats
	var ids *C.uint32_t
	if stats != nil {
		raw = stats.raw
		if len(stats.ids) > 0 {
			ids = &stats.ids[0]
		}
	}
	var out *C.double
	var status *C.int32_t
	outbuf := make([]C.double, 1)
	stbuf := make([]C.int32_t, 1)
	if values {
		outbuf = make([]C.double, n+1)
		stbuf = make([]C.int32_t, n+1)
		out = &outbuf[0]
		status = &stbuf[0]
	}
	code := C.run_bulk(C.int(fn), C.size_t(n), &cols[0][0], &cols[1][0], &cols[2][0], out, status, C.uint64_t(firstRow), raw, ids)
	r := BulkResult{Code: int32(code), Stats: stats}
	if values {
		r.Values = make([]float64, n)
		r.Status = make([]int32, n)
		for i := 0; i < n; i++ {
			r.Values[i] = float64(outbuf[i])
			r.Status[i] = int32(stbuf[i])
		}
	}
	return r
}

func bulkFunction(name, unit string, inputs [][]float64) int {
	names := []string{"moist_air_enthalpy", "t_dry_bulb_from_enthalpy_and_hum_ratio", "moist_air_volume", "moist_air_density", "dry_air_density", "hum_ratio_from_vap_pres"}
	fn := -1
	for i, n := range names {
		if name == n {
			fn = i
		}
	}
	if fn < 0 || (unit != "si" && unit != "ip") {
		return -1
	}
	arity := 2
	if fn == 2 || fn == 3 {
		arity = 3
	}
	if len(inputs) != arity {
		return -1
	}
	if unit == "ip" {
		fn += 6
	}
	return fn
}

func bulkColumns(inputs [][]float64) ([3][]C.double, bool) {
	n := len(inputs[0])
	cols := [3][]C.double{}
	for i, col := range inputs {
		if len(col) != n {
			return cols, false
		}
		cols[i] = make([]C.double, n+1)
		for j, v := range col {
			cols[i][j] = C.double(v)
		}
	}
	cols[2] = append(cols[2], 0)
	return cols, true
}
