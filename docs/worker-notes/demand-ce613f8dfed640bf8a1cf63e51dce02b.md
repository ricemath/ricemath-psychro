# Worker notes: PSYCHRO-C-HEADER-HAS-NO-NOTE-ABOUT-WHO-READ-A-SOURCE

- Plan: check the header, cite_text, and the new Rust test against the done-criteria.
- Finding: cite_text already drops reader and date; the generated header has no 'Read: direct', 'agent session' or 'row PSY'.
- Red item: cargo fmt --check fails on tests/header_no_reader_notes.rs (an assert! split over lines). Fix: rustfmt form.
- Next: run the focused Rust test and the Python test for spec_read/gen_capi; commit.
