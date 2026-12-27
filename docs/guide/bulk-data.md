# Calculate a whole column of air states, with statistics

Use the bulk calls when you have thousands of rows, for example the hours of a year from a weather file. Six functions have a bulk call: `moist_air_enthalpy`, `t_dry_bulb_from_enthalpy_and_hum_ratio`, `moist_air_volume`, `moist_air_density`, `dry_air_density` and `hum_ratio_from_vap_pres`. Rust, C, Python, R, MATLAB, Fortran, C#, Go, Java and JavaScript (wasm) have the statistics. Measured times are in [bulk-facts.json](../bulk-facts.json).

## One column

Give one slice for each input and one slice for the results. Row `k` of the results uses row `k` of each input. The results have the same bits as the scalar function gives for that row. Rust names: `batch::moist_air_enthalpy_values` and the other five. C names end in `_batch`. Python: `call_array` for arrays and `call_batch` for buffers.

## Failed rows

A row with an input that the scalar function refuses (for example NaN) does not stop the call. Its result is NaN and its status code is not zero. The other rows stay correct. A failed row is counted and left out of every statistic. The count of failed rows is in the summary.

## Chunks

A file that does not fit in memory is read in chunks. Call the bulk function once for each chunk with `first_row`, the row number of the first row of the chunk in the whole file, and give the same statistics object to each call. The statistics then continue over the chunks. The row of the largest value is the row in the whole file, not in the chunk.

## Threads

Give each thread its own statistics object and its own part of the rows. When the threads are done, join the objects with the `merge` method (Rust `bulk` types, C `rm_psychro_stats_merge`, Python `BulkStatistics.merge`). The counts, the smallest and the largest values and their rows are the same as for one call. The mean and the standard deviation can differ in the last bits, because the sums are added in another order.

## Statistics

The call can give, in the same pass over the rows:

- a summary: count, failed rows, mean, standard deviation, smallest and largest value with their rows;
- counts below and at or above each limit;
- a histogram with equal bins between a low and a high value;
- a summary for each group, when you give a group number for each row.

The result column is optional. With no column (Rust `Store::default()`, Python `values=False`) the call stores nothing and the Rust call allocates nothing. Python parameters: `summary=True`, `limits=[...]`, `histogram=(low, high, bins)`, `groups=...`, `first_row=`, `values=False`.

Three things to know:

- The statistics describe the results of the formula, not the uncertainty of the inputs. For the uncertainty of an input, see [numbers with an uncertainty](numbers-with-an-uncertainty.md).
- A failed row is counted and left out.
- A percentile from a histogram is a range between two bin edges, not one number.

Sources of the methods: the update of the mean and of the sum of squares is the method of Welford (1962); the merge of two parts is the method of Chan, Golub and LeVeque (1983). Neither text was read for this repository; see the Sources line in [the function pages](../pages/functions.md).

## R, MATLAB and Fortran

These languages have optional arguments, so the statistics are options of the bulk call. The six functions are the same, in SI units. The statistics are calculated in the C library, not in the language. The names and the behavior are those of the C and Rust calls. A call with no option gives the columns only.

- R: `psychro_bulk("moist_air_enthalpy", t_dry_bulb, hum_ratio, summary = TRUE, limits = 50000, histogram = c(0, 100000, 10), groups = ids, first_row = 0, values = FALSE)`. The result has the named fields `values`, `status` and `stats`. Join two parts with `psychro_bulk_merge(a, b)`.
- MATLAB and Octave: `ricemath_psychro_bulk('moist_air_enthalpy', t, w, 'Summary', true, 'Limits', 50000, 'Histogram', [0 100000 10], 'Groups', ids, 'FirstRow', 0, 'Values', false)`. The result is a struct with the fields `code`, `values`, `status` and `stats`. Join two parts with `ricemath_psychro_bulk_merge(a, b)`.
- Fortran: `code = psychro_bulk_moist_air_enthalpy_si(t, w, out, status, stats, first_row)`. Make `stats` with `psychro_stats_init(stats, summary=.true., limits=..., low=..., high=..., bins=..., group_ids=..., n_groups=...)`. Join two parts with `psychro_stats_merge(dst, src)`. The named fields are `stats%raw%summary`, `stats%counts` and `stats%groups`.

A call that the C library rejects (for example more than 8 limits, or a histogram whose low value is not below its high value) reports the status code of the C library: R and MATLAB raise an error with the kind name and the code, and Fortran returns the code. A failed row has a status that is not zero. Ada, Perl, COBOL and Excel do not have the bulk call with statistics yet; their lists of missing functions name `rm_psychro_<function>_si_batch_stats` for the six functions.

## C#, Go and Java

The six bulk functions also work in SI and IP through the C library. C# and Java require a
64-bit process. Each result has a call code, optional values, row status codes, and statistics.
Code 0 means that the call ran; a failed row has NaN and its own nonzero status. Invalid
statistics options give the C status code 11. Invalid capacities are rejected before allocation:
Go returns code 11; C# and Java throw an argument exception whose message names code 11.

- C#: `using var stats = new BulkStatistics(summary: true, limits: [50000]);`
  then `BulkStatistics.Bulk("moist_air_enthalpy", "si", [t, w], stats: stats, values: false)`.
  The existing scalar methods do not change. Read `Summary`, `Limits`, `Low`, `High`, `Below`, `AtOrAbove`, `Counts`,
  `HistBelow`, `HistAbove` and `Groups`; join parts with `stats.Merge(other)`.
- Go: the `ricemath.com/psychro/cgo` package (build tag `ricemath_capi`) has
  `Bulk(name, unit, inputs)` and `BulkWithStatistics(name, unit, inputs, stats, firstRow, values)`.
  Make `stats` with `NewStatistics(StatisticsOptions{Summary: true})`; read `stats.Result()`
  and join parts with `stats.Merge(other)`. The pure Go scalar package stays unchanged.
- Java: use `BulkStatistics.bulk(name, unit, inputs)` or
  `BulkStatistics.bulkWithStatistics(name, unit, inputs, stats, firstRow, values)`.
  Make `stats` with `new BulkStatistics(true, new double[]{50000}, 0, 100000, 10, ids, 3)`
  in a try-with-resources block. Read `stats.result()`; join parts with `stats.merge(other)`.

For all three, input columns follow the C declaration order. Statistics options select a
summary, limits, histogram edges and bins, and whole-file group IDs with a group count.
Give the absolute first row for each chunk. Use one statistics object per thread, then
merge after joining the threads. Pass finished objects between threads only after joining them; do not call or close an object
while another thread uses it. Failed rows are counted and left
out of other statistics. False `values` omits both output columns. Keep group IDs for the
whole file even when passing only a chunk of its values. Merge rejects different options
with code 11 and leaves the destination unchanged. C# statistics objects need `Dispose`;
Java objects need `close`. Snapshot arrays are copies.

## JavaScript (wasm)

`psy.bulk(name, unit, inputs, options)` gives the six functions in SI and IP. Input names
match `psy.call`; columns are arrays or typed arrays of equal length. With no options it
returns `code`, `values`, `status` and empty `stats`. Existing scalar calls stay unchanged.

```javascript
const stats = psy.statistics({ summary: true, limits: [50000],
  histogram: [0, 100000, 10], groups: [0, 1], nGroups: 2 });
try {
  const result = psy.bulk("moist_air_enthalpy", "si",
    { t_dry_bulb: [20, 25], hum_ratio: [0.01, 0.01] }, { stats, values: false });
  console.log(result.stats.summary.mean);
} finally { stats.close(); }
```

You can also pass `summary`, `limits`, `histogram`, `groups` and `nGroups` directly in
`options` for one call. `values: false` omits both output columns. Reuse a statistics object
for chunks and set `firstRow` to the absolute first row. Group IDs cover the whole file.
`stats.result()` copies named fields: `summary`, `limits`, `below`, `at_or_above`, `low`,
`high`, `counts`, `hist_below`, `hist_above` and `groups`. Summary fields are `count`,
`failed`, `mean`, `std_dev`, `min`, `min_row`, `max` and `max_row`; unavailable values are NaN.
The library computes statistics and `left.merge(right)`. Merge needs objects from the same
loaded module with equal options; close each object after use. Use separate module instances
in workers and combine chunks in one instance. Snapshots are copies, not mergeable objects.
Bad options, mismatched columns and incompatible merges throw `PsychroError` with C code 11.
Limits match C: at most 8 limits, 256 histogram bins and 64 groups. Row numbers must be safe
JavaScript integers. A failed row keeps its C status code and is counted and left out.
Ada, Perl, COBOL and Excel still list these statistics as missing.

## Example: hours above an enthalpy limit

One week of hourly air states, with one lost reading. The program counts the hours with an enthalpy at or above 50 000 J/kg dry air and gives the median as a range. The gate runs this program and compares its output with the output below.

```rust run
use core::fmt::Write;
use ricemath_psychro::batch::bulk::{BulkStatistics, Histogram, LimitCount, RunningSummary};
use ricemath_psychro::batch::{Store, Units, moist_air_enthalpy_values_stats};

/// One week of hourly air states; returns the text that the guide shows.
pub(crate) fn guide_output() -> Result<String, String> {
    let hours: Vec<f64> = (0..168).map(f64::from).collect();
    // Dry bulb rises from 10 degC to 30 degC and falls back each day; row 5 is a lost reading.
    let mut t_dry_bulb: Vec<f64> = hours
        .iter()
        .map(|h| 10.0 + (h % 24.0 - 12.0).abs().mul_add(-5.0 / 3.0, 20.0))
        .collect();
    t_dry_bulb[5] = f64::NAN;
    let hum_ratio = vec![0.010; 168];

    let mut summary = RunningSummary::new();
    let mut limits = [LimitCount::new(50_000.0)]; // J/kg dry air
    let mut bins = [0_u64; 8];
    let mut histogram = Histogram::new(20_000.0, 80_000.0, &mut bins).map_err(|e| format!("{e:?}"))?;
    let mut stats = BulkStatistics {
        summary: Some(&mut summary),
        limits: &mut limits,
        histogram: Some(&mut histogram),
        groups: None,
    };
    // No result column is stored: Store::default() asks for the statistics only.
    moist_air_enthalpy_values_stats(
        Units::Si,
        &t_dry_bulb,
        &hum_ratio,
        Store::default(),
        0,
        &mut stats,
    )
    .map_err(|e| format!("{e}"))?;

    let mut text = String::new();
    let _ = writeln!(
        text,
        "good rows: {}, failed rows: {}",
        summary.count(),
        summary.failed()
    );
    let _ = writeln!(
        text,
        "hours at or above the limit: {}",
        limits[0].at_or_above
    );
    if let (Some((row, value)), Some(mean)) = (summary.max(), summary.mean()) {
        let _ = writeln!(
            text,
            "largest: {value:.0} J/kg in row {row}; mean: {mean:.0} J/kg"
        );
    }
    if let Some((low, high)) = histogram.quantile_bounds(0.5) {
        let _ = writeln!(text, "median is between {low:.0} and {high:.0} J/kg");
    }
    Ok(text)
}
```

Output:

```text
good rows: 167, failed rows: 1
hours at or above the limit: 49
largest: 55748 J/kg in row 12; mean: 45512 J/kg
median is between 42500 and 50000 J/kg
```

The median is a range of two bin edges, because the histogram has 8 bins of 7 500 J/kg. Row 5 failed and is not in the 167.
