# Exact fractions round once; cited marks measured data, exact-ok marks limits or constant tables.
"""Check new Rust decimal literals without rounding their decimal values."""


def self_test() -> None:
    """Reject a rounded fraction with its source location."""
    expected = "sample.rs:1: literal 0.3333333333333333 is not exact; use a fraction or mark"
    actual = check_text("0.3333333333333333", "sample.rs")
    if actual != [expected]:
        raise AssertionError(actual)


if __name__ == "__main__":
    self_test()
