//! Verified psychrometric functions (moist air properties).
//!
//! **Status: specifications and fixtures only.** This crate has no
//! implementation yet. The 45 function specifications live in `spec/psychro/`
//! and the reference values in `tests/fixtures/`; the Rust code is written in
//! a later step (row PSY-2 of `PLAN.md`) and must not change the fixtures.
//!
//! The planned API has two modules, `si` and `ip`, with the same function
//! names in each, and no global unit state.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
