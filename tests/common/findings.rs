//! The fixture rows whose spec tolerance cannot be met, with the bound that was measured.
//!
//! Each entry names a finding in `docs/psy-2-spec-findings.md`. The test for the row uses the
//! measured bound instead of the tolerance of the spec. The list is empty since findings F2 to
//! F5 and F9 were fixed in 2026-12: the specs now state the measured bounds. Add an entry only
//! with a finding.

/// One row with a measured bound. The bound is in the unit of the spec tolerance for the route
/// (relative with the generator's floor, or K for the output of a solver).
pub(crate) struct Exception {
    /// The row id after the `thermo.psychro.` prefix.
    pub row: &'static str,
    /// The measured bound (the measured maximum, rounded up).
    pub bound: f64,
    /// The finding in `docs/psy-2-spec-findings.md`.
    pub finding: &'static str,
}

pub(crate) const EXCEPTIONS: &[Exception] = &[];

/// The measured bound for a row id, if the row is in the list.
pub(crate) fn bound_for(id: &str) -> Option<&'static Exception> {
    let short = id.strip_prefix("thermo.psychro.").unwrap_or(id);
    EXCEPTIONS.iter().find(|e| e.row == short)
}
