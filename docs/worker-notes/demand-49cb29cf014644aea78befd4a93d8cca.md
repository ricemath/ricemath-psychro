# Worker notes: PSYCHRO-FOOTER-IS-THE-END-OF-EACH-LANGUAGE-PAGE

- Goal: on six language pages, the footer (`---` plus copyright) becomes the last content; only an HTML comment may follow.
- Plan: find the footer and the text after it on each page; move needed sections before `## Technical notes`; other text goes into `## Technical notes`.
- Done: csharp, java, r, ada, matlab pages: the uncertainty section moved above the footer (these pages have no Technical notes section). c-api: its Technical notes section moved to the end, after the two uncertainty sections, then the footer.
- Done: capi/tests/doc_examples.mjs section order updated to match (Technical notes after the two uncertainty sections).
- Checked: no generator writes these tail sections (csharp/gen_csharp.py keeps the text after Release notes unchanged).
- Verified: tools/check_pages.py prints "check_pages: ok". For each page, the sorted lines equal the base lines, so no words were lost.
- Not run: capi doc_examples.mjs (needs the built C library), csharp/java/r/ada/matlab test suites, and the full gate.
- Last line: all edits made and checked by reading; committing now.
