//! Statistics of a batch call for the C ABI. The numbers come from `num_core::bulk` through
//! `ricemath_psychro::batch`; this file only moves them between C memory and the Rust types.
//! The statistics describe the results of the formula, not the uncertainty of the inputs.
use core::ptr;
use ricemath_psychro::batch::bulk::{
    BulkStatistics, Groups, Histogram, LimitCount, RunningSummary,
};
use ricemath_psychro::batch::{BatchError, Store};

/// Most limits in one structure.
pub(crate) const MAX_LIMITS: usize = 8;
/// Most groups in one structure.
pub(crate) const MAX_GROUPS: usize = 64;
/// Most histogram bins in one structure.
pub(crate) const MAX_BINS: usize = 256;
const BAD_SIZE: i32 = 10;
const BAD_OPTION: i32 = 11;

/// Summary of one column. The first eight fields are for reading; `state` is private and
/// carries the running sums, so that a later call or a merge continues exactly.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RmSummary {
    /// Rows with a good result.
    pub count: u64,
    /// Rows that failed; they are counted and left out of the other fields.
    pub failed: u64,
    /// Mean of the good results, NaN when there is none.
    pub mean: f64,
    /// Sample standard deviation, NaN with fewer than two good results.
    pub std_dev: f64,
    /// Smallest good result, NaN when there is none.
    pub min: f64,
    /// Row number of the smallest result in the whole file.
    pub min_row: u64,
    /// Largest good result, NaN when there is none.
    pub max: f64,
    /// Row number of the largest result in the whole file.
    pub max_row: u64,
    state: RunningSummary,
}

/// Statistics structure. Set `size` to `sizeof(RmBatchStats)` with `rm_psychro_stats_init`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RmBatchStats {
    /// Size of this structure in bytes; first field so that it can grow later.
    pub size: usize,
    /// Parts asked for: 1 summary, 2 limits, 4 histogram, 8 groups.
    pub flags: u32,
    /// Number of limits in use (at most 8).
    pub n_limits: u32,
    /// The summary of all rows.
    pub summary: RmSummary,
    /// The limits.
    pub limit: [f64; MAX_LIMITS],
    /// Good results below each limit.
    pub below: [u64; MAX_LIMITS],
    /// Good results at or above each limit.
    pub at_or_above: [u64; MAX_LIMITS],
    /// Histogram bins (at most 256).
    pub bins: usize,
    /// Lower edge of the histogram.
    pub low: f64,
    /// Upper edge of the histogram.
    pub high: f64,
    /// Caller array of `bins` counts; the call adds to it.
    pub counts: *mut u64,
    /// Good results below `low`.
    pub hist_below: u64,
    /// Good results at or above `high`.
    pub hist_above: u64,
    /// Number of groups (at most 64).
    pub n_groups: usize,
    /// Group number of each row of the whole file.
    pub group_ids: *const u32,
    /// Length of `group_ids`.
    pub n_group_ids: usize,
    /// Caller array of `n_groups` summaries.
    pub groups: *mut RmSummary,
}

// The C header declares `state` as ten 64-bit words; this keeps the two sizes equal.
const _: () = assert!(size_of::<RunningSummary>() == 80 && align_of::<RunningSummary>() == 8);

impl RmSummary {
    const fn blank() -> Self {
        Self {
            count: 0,
            failed: 0,
            mean: f64::NAN,
            std_dev: f64::NAN,
            min: f64::NAN,
            min_row: 0,
            max: f64::NAN,
            max_row: 0,
            state: RunningSummary::new(),
        }
    }
    fn set(&mut self, state: RunningSummary) {
        self.count = state.count();
        self.failed = state.failed();
        self.mean = state.mean().unwrap_or(f64::NAN);
        self.std_dev = state.std_dev().unwrap_or(f64::NAN);
        let (min_row, min) = state.min().unwrap_or((0, f64::NAN));
        let (max_row, max) = state.max().unwrap_or((0, f64::NAN));
        (self.min_row, self.min, self.max_row, self.max) = (min_row, min, max_row, max);
        self.state = state;
    }
}

impl RmBatchStats {
    const fn blank() -> Self {
        Self {
            size: size_of::<Self>(),
            flags: 0,
            n_limits: 0,
            summary: RmSummary::blank(),
            limit: [0.0; MAX_LIMITS],
            below: [0; MAX_LIMITS],
            at_or_above: [0; MAX_LIMITS],
            bins: 0,
            low: 0.0,
            high: 0.0,
            counts: ptr::null_mut(),
            hist_below: 0,
            hist_above: 0,
            n_groups: 0,
            group_ids: ptr::null(),
            n_group_ids: 0,
            groups: ptr::null_mut(),
        }
    }
}

/// Makes an empty statistics structure with its `size` field set.
///
/// # Safety
/// `stats` must be null or valid for writes of `size` bytes, aligned.
/// Returns 5 for a null pointer, 10 when `size` is not a supported size (nothing is written).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_psychro_stats_init(stats: *mut RmBatchStats, size: usize) -> i32 {
    if stats.is_null() {
        return 5;
    }
    if size != size_of::<RmBatchStats>() {
        return BAD_SIZE;
    }
    // SAFETY: non-null, aligned and valid for `size` bytes by the caller; the size is ours.
    unsafe { stats.write(RmBatchStats::blank()) };
    0
}

/// Reads the `size` field only; the rest of the structure may be shorter than ours.
///
/// # Safety
/// `stats` must be non-null and valid for reading one `usize`.
pub(crate) unsafe fn size_field(stats: *const RmBatchStats) -> usize {
    // SAFETY: the first field is a `usize`; the caller guarantees it can be read.
    unsafe { stats.cast::<usize>().read() }
}

/// Adds the first `n` entries of `src` to `dst`, without overflow.
fn add_counts(dst: &mut [u64], src: &[u64], n: usize) {
    for (x, y) in dst.iter_mut().zip(src).take(n) {
        *x = x.saturating_add(*y);
    }
}

fn limits_equal(a: &RmBatchStats, b: &RmBatchStats) -> bool {
    a.n_limits == b.n_limits
        && a.limit
            .iter()
            .zip(&b.limit)
            .take(a.n_limits as usize)
            .all(|(x, y)| x.to_bits() == y.to_bits())
}

/// Adds the statistics of `src` to `dst`, as if both parts were one call.
///
/// # Safety
/// Both pointers must be null or valid, aligned structures; `counts` and `groups` arrays of
/// each structure must be valid for their lengths. Returns 5 for null, 10 for a wrong size and 11 when
/// the two structures ask for different parts, limits, bins or groups. On an error `dst` is not changed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_psychro_stats_merge(
    dst: *mut RmBatchStats,
    src: *const RmBatchStats,
) -> i32 {
    if dst.is_null() || src.is_null() {
        return 5;
    }
    // SAFETY: non-null; the size field is read first.
    let (size_d, size_s) = (unsafe { size_field(dst) }, unsafe { size_field(src) });
    if size_d != size_of::<RmBatchStats>() || size_s != size_of::<RmBatchStats>() {
        return BAD_SIZE;
    }
    // SAFETY: the sizes match, so both are whole structures.
    let d = unsafe { &mut *dst };
    // SAFETY: as above; `src` is only read.
    let s = unsafe { &*src };
    let same = d.flags == s.flags
        && limits_equal(d, s)
        && d.bins == s.bins
        && d.low.to_bits() == s.low.to_bits()
        && d.high.to_bits() == s.high.to_bits()
        && d.n_groups == s.n_groups;
    let hist = d.flags & 4 != 0;
    let grouped = d.flags & 8 != 0;
    if !same
        || d.bins > MAX_BINS
        || d.n_groups > MAX_GROUPS
        || d.n_limits as usize > MAX_LIMITS
        || (hist && (d.counts.is_null() || s.counts.is_null()))
        || (grouped && (d.groups.is_null() || s.groups.is_null()))
        || ptr::eq(dst.cast_const(), src)
    {
        return BAD_OPTION;
    }
    let mut merged = d.summary.state;
    merged.merge(&s.summary.state);
    d.summary.set(merged);
    let n = d.n_limits as usize;
    add_counts(&mut d.below, &s.below, n);
    add_counts(&mut d.at_or_above, &s.at_or_above, n);
    if hist {
        // SAFETY: both arrays hold `bins` counts, checked above and guaranteed by the caller.
        let dc = unsafe { core::slice::from_raw_parts_mut(d.counts, d.bins) };
        // SAFETY: as above.
        let sc = unsafe { core::slice::from_raw_parts(s.counts, d.bins) };
        add_counts(dc, sc, d.bins);
        d.hist_below = d.hist_below.saturating_add(s.hist_below);
        d.hist_above = d.hist_above.saturating_add(s.hist_above);
    }
    if grouped {
        // SAFETY: both arrays hold `n_groups` summaries, guaranteed by the caller.
        let dg = unsafe { core::slice::from_raw_parts_mut(d.groups, d.n_groups) };
        // SAFETY: as above.
        let sg = unsafe { core::slice::from_raw_parts(s.groups, d.n_groups) };
        for (x, y) in dg.iter_mut().zip(sg) {
            let mut m = x.state;
            m.merge(&y.state);
            x.set(m);
        }
    }
    0
}

/// The counts of a histogram, copied to a fixed array.
fn hist_counts(hist: Option<&Histogram<'_>>) -> [u64; MAX_BINS] {
    let mut a = [0; MAX_BINS];
    for (x, y) in a.iter_mut().zip(hist.map_or(&[][..], Histogram::counts)) {
        *x = *y;
    }
    a
}

/// Copies the group states from the caller array.
///
/// # Safety
/// `st.groups` must be valid for `st.n_groups` reads.
unsafe fn load_groups(st: &RmBatchStats, out: &mut [RunningSummary]) {
    // SAFETY: by the caller.
    let given = unsafe { core::slice::from_raw_parts(st.groups, st.n_groups) };
    for (slot, g) in out.iter_mut().zip(given) {
        *slot = g.state;
    }
}

/// Writes the group summaries to the caller array.
///
/// # Safety
/// `st.groups` must be valid for `st.n_groups` writes.
unsafe fn store_groups(st: &RmBatchStats, from: &[RunningSummary]) {
    // SAFETY: by the caller.
    let given = unsafe { core::slice::from_raw_parts_mut(st.groups, st.n_groups) };
    for (g, s) in given.iter_mut().zip(from) {
        g.set(*s);
    }
}

/// Adds the counts of one call to the limits of the structure.
fn store_limits(st: &mut RmBatchStats, limits: &[LimitCount], n: usize) {
    let mut b = [0_u64; MAX_LIMITS];
    let mut a = [0_u64; MAX_LIMITS];
    for ((x, y), l) in b.iter_mut().zip(a.iter_mut()).zip(limits) {
        (*x, *y) = (l.below, l.at_or_above);
    }
    add_counts(&mut st.below, &b, n);
    add_counts(&mut st.at_or_above, &a, n);
}

/// Adds the histogram counts of one call to the caller array.
///
/// # Safety
/// `st.counts` must be valid for `st.bins` writes.
unsafe fn store_hist(st: &mut RmBatchStats, added: &[u64], outside: (u64, u64)) {
    // SAFETY: by the caller.
    let counts = unsafe { core::slice::from_raw_parts_mut(st.counts, st.bins) };
    add_counts(counts, added, st.bins);
    st.hist_below = st.hist_below.saturating_add(outside.0);
    st.hist_above = st.hist_above.saturating_add(outside.1);
}

/// Runs `call` with the statistics asked for in `stats`, and writes them back on success.
///
/// # Safety
/// `stats` must be null or valid for the size in its first field; its arrays must be valid.
pub(crate) unsafe fn run(
    stats: *mut RmBatchStats,
    store: Store<'_>,
    first_row: u64,
    call: impl FnOnce(Store<'_>, u64, &mut BulkStatistics<'_, '_>) -> Result<(), BatchError>,
) -> i32 {
    if stats.is_null() {
        return match call(store, first_row, &mut BulkStatistics::default()) {
            Ok(()) => 0,
            Err(_) => BAD_OPTION,
        };
    }
    // SAFETY: non-null; the size field is read first.
    if unsafe { size_field(stats) } != size_of::<RmBatchStats>() {
        return BAD_SIZE;
    }
    // SAFETY: the size matches, so this is a whole structure.
    let st = unsafe { &mut *stats };
    let (n_lim, bins, n_grp) = (st.n_limits as usize, st.bins, st.n_groups);
    let (use_sum, use_lim, use_hist, use_grp) = (
        st.flags & 1 != 0,
        st.flags & 2 != 0,
        st.flags & 4 != 0,
        st.flags & 8 != 0,
    );
    if n_lim > MAX_LIMITS || bins > MAX_BINS || n_grp > MAX_GROUPS || st.flags > 15 {
        return BAD_OPTION;
    }
    if (use_hist && st.counts.is_null())
        || (use_grp && (st.groups.is_null() || (st.n_group_ids > 0 && st.group_ids.is_null())))
    {
        return 5;
    }
    let mut summary = st.summary.state;
    let mut limits = [LimitCount::new(0.0); MAX_LIMITS];
    for (l, v) in limits.iter_mut().zip(&st.limit).take(n_lim) {
        *l = LimitCount::new(*v);
    }
    let mut scratch = [0_u64; MAX_BINS];
    let mut hist = if use_hist {
        match Histogram::new(st.low, st.high, scratch.get_mut(..bins).unwrap_or(&mut [])) {
            Ok(h) => Some(h),
            Err(_) => return BAD_OPTION,
        }
    } else {
        None
    };
    let mut summaries = [RunningSummary::new(); MAX_GROUPS];
    let ids: &[u32] = if use_grp && st.n_group_ids > 0 {
        // SAFETY: non-null above; the caller guarantees `n_group_ids` readable values.
        unsafe { core::slice::from_raw_parts(st.group_ids, st.n_group_ids) }
    } else {
        &[]
    };
    if use_grp {
        // SAFETY: non-null above; the caller guarantees `n_groups` readable summaries.
        unsafe { load_groups(st, &mut summaries) };
    }
    let mut bulk = BulkStatistics {
        summary: use_sum.then_some(&mut summary),
        limits: if use_lim {
            limits.get_mut(..n_lim).unwrap_or(&mut [])
        } else {
            &mut []
        },
        histogram: hist.as_mut(),
        groups: use_grp.then(|| Groups {
            ids,
            summaries: summaries.get_mut(..n_grp).unwrap_or(&mut []),
        }),
    };
    if call(store, first_row, &mut bulk).is_err() {
        return BAD_OPTION;
    }
    let (h_below, h_above) = hist.as_ref().map_or((0, 0), |h| (h.below(), h.above()));
    let added = hist_counts(hist.as_ref());
    if use_sum {
        st.summary.set(summary);
    }
    if use_lim {
        store_limits(st, &limits, n_lim);
    }
    if use_hist {
        // SAFETY: non-null above; the caller guarantees `bins` writable counts.
        unsafe { store_hist(st, &added, (h_below, h_above)) };
    }
    if use_grp {
        // SAFETY: non-null above; the caller guarantees `n_groups` writable summaries.
        unsafe { store_groups(st, &summaries) };
    }
    0
}

macro_rules! stats_batch_api {
    ($symbol:ident, $run:ident, $units:ident, $($input:ident),+) => {
        /// Like the plain batch call, and gives statistics of the results in the same pass.
        ///
        /// `out` and `status` may be NULL: the column is then not stored. `first_row` is the row
        /// number of the first lane. A NULL `stats` gives the plain call. The statistics describe
        /// the results of the formula, not the uncertainty of the inputs. A failed row is counted
        /// and left out of the mean, extremes, limits and histogram. A percentile from a
        /// histogram is a range between two bin edges. Returns 10 for a `stats->size` that is
        /// not supported (nothing is written), 11 for refused options.
        ///
        /// # Safety
        /// For nonzero `count`, input pointers must be valid for `count` elements; `out` and
        /// `status` are null or valid for `count`. `stats` is null or valid for its `size`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $symbol(count: usize, $($input: *const f64,)+ out: *mut f64, status: *mut i32, first_row: u64, stats: *mut crate::stats::RmBatchStats) -> i32 {
            if !stats.is_null() {
                // SAFETY: non-null; only the first field is read.
                if unsafe { crate::stats::size_field(stats) } != size_of::<crate::stats::RmBatchStats>() {
                    return 10;
                }
            }
            if count == 0 {
                // SAFETY: the stats pointer is as the caller guarantees.
                return unsafe { crate::stats::run(stats, ricemath_psychro::batch::Store::default(), first_row, |_, _, _| Ok(())) };
            }
            if $( $input.is_null() || )+ false { return 5; }
            if count > isize::MAX as usize / size_of::<f64>() { return 9; }
            $(
                // SAFETY: non-null above; caller guarantees valid aligned input storage.
                let $input = unsafe { core::slice::from_raw_parts($input, count) };
            )+
            let out = if out.is_null() { None } else {
                // SAFETY: caller guarantees writable, aligned, disjoint storage.
                Some(unsafe { core::slice::from_raw_parts_mut(out, count) })
            };
            let status = if status.is_null() { None } else {
                // SAFETY: caller guarantees writable, aligned, disjoint storage.
                Some(unsafe { core::slice::from_raw_parts_mut(status, count) })
            };
            // SAFETY: the stats pointer is as the caller guarantees.
            unsafe {
                crate::stats::run(stats, ricemath_psychro::batch::Store { out, status }, first_row, |store, row, bulk| {
                    ricemath_psychro::batch::$run(ricemath_psychro::batch::Units::$units, $($input,)+ store, row, bulk)
                })
            }
        }
    };
}
