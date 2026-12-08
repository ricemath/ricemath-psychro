//! Kills the missed mutant of `<impl fmt::Display for BatchError>::fmt` in
//! `src/batch.rs`: the message must name the argument and both lengths.
use ricemath_psychro::batch::{self, BatchError, Units};

#[test]
fn length_mismatch_display_names_argument_and_lengths() {
    let error = BatchError::LengthMismatch {
        argument: "pressure",
        expected: 3,
        found: 2,
    };
    assert_eq!(error.to_string(), "length of `pressure` is 2, expected 3");
}

#[test]
fn length_mismatch_display_at_zero_lengths_is_not_empty() {
    let error = BatchError::LengthMismatch {
        argument: "out",
        expected: 0,
        found: 1,
    };
    let text = format!("{error}");
    assert!(!text.is_empty());
    assert_eq!(text, "length of `out` is 1, expected 0");
}

#[test]
fn batch_call_error_message_matches_its_fields() {
    let mut out = [Ok(0.0)];
    let error = batch::dry_air_density(Units::Si, &[], &[], &mut out).unwrap_err();
    let BatchError::LengthMismatch {
        argument,
        expected,
        found,
    } = error
    else {
        panic!("unexpected batch error: {error:?}");
    };
    assert_eq!(expected, 0);
    assert_eq!(found, 1);
    assert_eq!(
        error.to_string(),
        format!("length of `{argument}` is 1, expected 0")
    );
}
