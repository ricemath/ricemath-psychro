# Worker notes: PSYCHRO-FOOTER-IS-THE-END-OF-EACH-LANGUAGE-PAGE

- Goal: on six language pages, the footer (`---` plus copyright) becomes the last content; only an HTML comment may follow.
- Plan: find the footer and the text after it on each page; move needed sections before `## Technical notes`; other text goes into `## Technical notes`.
- Check tools/check_pages.py and any template or generator that writes these pages; fix the source, then regenerate.
- Run only check_pages.py and the tests that name these pages (not the whole gate).
