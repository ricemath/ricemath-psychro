//! The guide `docs/guide/bulk-data.md`: its example runs and shows its real output.
mod example {
    include!("../docs/guide/bulk-data-example.rs");
}

#[test]
fn print_example_output() {
    println!("{}", example::guide_output().unwrap());
}
