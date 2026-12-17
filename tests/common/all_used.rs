//! Each target that compiles `common` runs only a part of it. This module reads every shared item,
//! so that such a target needs no `dead_code` exception. It runs nothing. A new shared item that a
//! target does not use gives a `dead_code` warning there until it is named here.

use crate::common::{self, findings, replay, replay32};

const _: () = {
    let _: Option<(common::Args, common::Outputs, common::Called, common::Dim)> = None;
    let _ = (common::ROOT, common::FIXTURE_KINDS);
    let _ = (
        common::call,
        common::spec_dir,
        common::fixture_dir,
        common::fixture_files,
    );
    let _ = (
        common::read_rows,
        common::parse_f64,
        common::args_of,
        common::outputs_of,
    );
    let _ = (
        common::load_spec,
        common::spec_names,
        common::scale_of,
        common::dim_of,
    );
    let _ = (common::is_solver_output, common::measure, common::si_to_ip);
    let _ = (common::POUND, common::FOOT, common::INCH, common::G0);
    let _ = (findings::EXCEPTIONS, findings::bound_for);
    let _ = (replay::replay, replay::strings, replay::check_error);
    let _ = (
        replay32::replay32,
        replay32::round32,
        replay32::is_f32,
        replay32::call32,
    );
    let _ = (
        replay32::ulp32,
        replay32::ulps_of,
        replay32::ulp_term,
        replay32::tol32,
    );
    let _ = replay32::check_values32;
};

const _: fn(&common::Spec) = |s| {
    let _ = (&s.name, &s.solver, &s.solver_tolerance, &s.f32_ulps);
    let _ = (&s.tol, &s.numerical, &s.edge_cases, &s.raw);
};
