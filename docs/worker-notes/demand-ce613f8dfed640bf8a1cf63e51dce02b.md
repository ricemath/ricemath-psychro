Plan: remove reader/date/session wording from cite_text in tools/spec_read.py, regenerate capi/generated via tools/gen_capi.py, add a test that cite_text adds no reader or date, check declarations unchanged.
- started: locating cite_text and the header text sources.
- done: cite_text edited, gen_capi run, header has no reader/date text, non-comment declarations unchanged, cargo test header_no_reader_notes passes (2/2). Committed as 9bfe28b5.
- final: stopping with the gate not run (only the focused test was run, per the session budget).
