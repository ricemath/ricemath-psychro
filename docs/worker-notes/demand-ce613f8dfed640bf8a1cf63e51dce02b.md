# Worker notes: PSYCHRO-C-HEADER-HAS-NO-NOTE-ABOUT-WHO-READ-A-SOURCE

- Found cite_text, the header regeneration and the no-reader test already on the branch.
- Gate red cause: clippy doc_markdown on the doc comment of tests/header_no_reader_notes.rs.
- Fix: backticks around cite_text and tools/spec_read.py. No gate weakening.
- Next: run the header test with cargo test, plus clippy on that test target, then commit.
- About 5 minutes left: final status line to be written before stopping.
