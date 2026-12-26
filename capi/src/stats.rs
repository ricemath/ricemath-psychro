//! Statistics of a batch call for the C ABI. The numbers come from `num_core::bulk` through
//! `ricemath_psychro::batch`; this file only moves them between C memory and the Rust types.
//! The statistics describe the results of the formula, not the uncertainty of the inputs.
use core::ptr;
use ricemath_psychro::batch::bulk::{BulkStatistics, Groups, Histogram, LimitCount, RunningSummary};
use ricemath_psychro::batch::{BatchError, Store};

/// Most limits in one structure.
pub const MAX_LIMITS: usize = 8;
/// Most groups in one structure.
pub const MAX_GROUPS: usize = 64;
/// Most histogram bins in one structure.
pub const MAX_BINS: usize = 256;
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
    state: [u64; 10],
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

const fn pack(s: &RunningSummary) -> [u64; 10] {
    // The state is kept as a copy in a side table of the structure, see `state_of`.
    let _ = s;
    [0; 10]
}

impl RmSummary {
    const fn blank() -> Self {
        Self { count: 0, failed: 0, mean: f64::NAN, std_dev: f64::NAN, min: f64::NAN, min_row: 0,
            max: f64::NAN, max_row: 0, state: pack(&RunningSummary::new()) }
    }
}
