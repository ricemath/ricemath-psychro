//! Owned wasm statistics. The core batch API computes every value and statistic.
use batch::bulk::{BulkStatistics, Groups, Histogram, LimitCount, RunningSummary};
use core::cell::RefCell;
use ricemath_psychro::batch::{self, Store, Units};

#[derive(Clone, Default)]
struct Statistics {
    enabled: bool,
    summary: RunningSummary,
    limits: Vec<LimitCount>,
    edges: Option<(f64, f64)>,
    counts: Vec<u64>,
    below: u64,
    above: u64,
    ids: Vec<u32>,
    groups: Vec<RunningSummary>,
}

#[derive(Default)]
struct State {
    wire: Vec<f64>,
    objects: Vec<Option<Statistics>>,
}

std::thread_local! { static STATE: RefCell<State> = RefCell::new(State::default()); }

// JavaScript numbers must be exact nonnegative integers at this boundary.
fn integer(v: f64) -> Option<u32> {
    v.to_string().parse().ok()
}

fn number(n: u64) -> f64 {
    let bytes = n.to_le_bytes();
    let low = u32::from_le_bytes(bytes[..4].try_into().unwrap_or_default());
    let high = u32::from_le_bytes(bytes[4..].try_into().unwrap_or_default());
    f64::from(high) * 4_294_967_296.0 + f64::from(low)
}

impl Statistics {
    fn create(w: &[f64]) -> Option<Self> {
        let (&enabled, rest) = w.split_first()?;
        let n = usize::try_from(integer(*rest.first()?)?).ok()?;
        let bins = usize::try_from(integer(*rest.get(1)?)?).ok()?;
        let groups = usize::try_from(integer(*rest.get(2)?)?).ok()?;
        if n > 8 || bins > 256 || groups > 64 {
            return None;
        }
        let (low, high) = (*rest.get(3)?, *rest.get(4)?);
        let edges = (bins != 0).then_some((low, high));
        if edges.is_some() && Histogram::new(low, high, &mut vec![0; bins]).is_err() {
            return None;
        }
        let limits = rest
            .get(5..5 + n)?
            .iter()
            .map(|v| LimitCount::new(*v))
            .collect();
        let ids = rest
            .get(5 + n..)?
            .iter()
            .map(|v| integer(*v))
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            enabled: enabled != 0.0,
            limits,
            edges,
            counts: vec![0; bins],
            ids,
            groups: vec![RunningSummary::new(); groups],
            ..Self::default()
        })
    }

    fn run(&mut self, op: u32, unit: u32, first: u64, wire: &mut Vec<f64>) -> Option<()> {
        let n = usize::try_from(integer(*wire.first()?)?).ok()?;
        let store = *wire.get(1)? != 0.0;
        let arity = if op == 2 || op == 3 { 3 } else { 2 };
        if wire.len() != 2 + n * arity {
            return None;
        }
        let a = wire.get(2..2 + n)?;
        let b = wire.get(2 + n..2 + 2 * n)?;
        let p = wire.get(2 + 2 * n..).unwrap_or_default();
        let mut out = if store { vec![0.0; n] } else { Vec::new() };
        let mut status = if store { vec![0; n] } else { Vec::new() };
        let mut counts = vec![0; self.counts.len()];
        let mut histogram = match self.edges {
            Some((low, high)) => Some(Histogram::new(low, high, &mut counts).ok()?),
            None => None,
        };
        let mut options = BulkStatistics {
            summary: self.enabled.then_some(&mut self.summary),
            limits: &mut self.limits,
            histogram: histogram.as_mut(),
            groups: (!self.groups.is_empty()).then_some(Groups {
                ids: &self.ids,
                summaries: &mut self.groups,
            }),
        };
        let storage = Store {
            out: store.then_some(out.as_mut_slice()),
            status: store.then_some(status.as_mut_slice()),
        };
        let units = match unit {
            0 => Units::Si,
            1 => Units::Ip,
            _ => return None,
        };
        match op {
            0 => batch::moist_air_enthalpy_values_stats(units, a, b, storage, first, &mut options),
            1 => batch::t_dry_bulb_from_enthalpy_and_hum_ratio_values_stats(
                units,
                a,
                b,
                storage,
                first,
                &mut options,
            ),
            2 => batch::moist_air_volume_values_stats(units, a, b, p, storage, first, &mut options),
            3 => {
                batch::moist_air_density_values_stats(units, a, b, p, storage, first, &mut options)
            }
            4 => batch::dry_air_density_values_stats(units, a, b, storage, first, &mut options),
            5 => batch::hum_ratio_from_vap_pres_values_stats(
                units,
                a,
                b,
                storage,
                first,
                &mut options,
            ),
            _ => return None,
        }
        .ok()?;
        if let Some(h) = histogram {
            self.below = self.below.saturating_add(h.below());
            self.above = self.above.saturating_add(h.above());
        }
        for (a, b) in self.counts.iter_mut().zip(counts) {
            *a = a.saturating_add(b);
        }
        *wire = out;
        wire.extend(status.into_iter().map(f64::from));
        Some(())
    }

    fn merge(&mut self, other: &Self) -> Option<()> {
        if self.enabled != other.enabled
            || self.edges.map(|(a, b)| (a.to_bits(), b.to_bits()))
                != other.edges.map(|(a, b)| (a.to_bits(), b.to_bits()))
            || self.counts.len() != other.counts.len()
            || self.groups.len() != other.groups.len()
            || self.limits.len() != other.limits.len()
            || self
                .limits
                .iter()
                .zip(&other.limits)
                .any(|(a, b)| a.limit.to_bits() != b.limit.to_bits())
        {
            return None;
        }
        self.summary.merge(&other.summary);
        for (a, b) in self.limits.iter_mut().zip(&other.limits) {
            a.merge(b).ok()?;
        }
        for (a, b) in self.groups.iter_mut().zip(&other.groups) {
            a.merge(b);
        }
        for (a, b) in self.counts.iter_mut().zip(&other.counts) {
            *a = a.saturating_add(*b);
        }
        self.below = self.below.saturating_add(other.below);
        self.above = self.above.saturating_add(other.above);
        Some(())
    }

    fn read(&self, wire: &mut Vec<f64>) {
        wire.clear();
        let fields = |s: &RunningSummary| {
            let (min_row, min) = s.min().unwrap_or((0, f64::NAN));
            let (max_row, max) = s.max().unwrap_or((0, f64::NAN));
            [
                number(s.count()),
                number(s.failed()),
                s.mean().unwrap_or(f64::NAN),
                s.std_dev().unwrap_or(f64::NAN),
                min,
                number(min_row),
                max,
                number(max_row),
            ]
        };
        wire.extend(fields(&self.summary));
        for l in &self.limits {
            wire.extend([number(l.below), number(l.at_or_above)]);
        }
        wire.extend(self.counts.iter().copied().map(number));
        wire.extend([number(self.below), number(self.above)]);
        for g in &self.groups {
            wire.extend(fields(g));
        }
    }
}

/// Resize the transfer buffer, returning its address. Views expire at the next export call.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn psy_bulk_buffer(len: u32) -> u32 {
    STATE.with_borrow_mut(|s| {
        if len != 0 {
            s.wire.resize(len as usize, 0.0);
        }
        super::address(s.wire.as_ptr())
    })
}

/// Owned-statistics protocol: create (0), run (1), merge (2), read (3), close (4).
/// Creation returns a positive handle; other successful actions return 0. Errors return -11,
/// matching the C library bad-option code. All addresses belong to this instance.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn psy_bulk(action: u32, handle: u32, op: u32, unit: u32, first: u64) -> i32 {
    STATE.with_borrow_mut(|State { wire, objects }| {
        let result = (|| {
            if action == 0 {
                let object = Statistics::create(wire)?;
                let slot = objects
                    .iter()
                    .position(Option::is_none)
                    .unwrap_or(objects.len());
                if slot == objects.len() {
                    objects.push(None);
                }
                *objects.get_mut(slot)? = Some(object);
                return i32::try_from(slot + 1).ok();
            }
            let slot = usize::try_from(handle.checked_sub(1)?).ok()?;
            if action == 4 {
                *objects.get_mut(slot)? = None;
                return Some(0);
            }
            let other = if action == 2 {
                if handle == op {
                    return None;
                }
                Some(
                    objects
                        .get(usize::try_from(op.checked_sub(1)?).ok()?)?
                        .as_ref()?
                        .clone(),
                )
            } else {
                None
            };
            let object = objects.get_mut(slot)?.as_mut()?;
            match action {
                1 => object.run(op, unit, first, wire)?,
                2 => object.merge(other.as_ref()?)?,
                3 => object.read(wire),
                _ => return None,
            }
            Some(0)
        })();
        result.unwrap_or(-11)
    })
}
