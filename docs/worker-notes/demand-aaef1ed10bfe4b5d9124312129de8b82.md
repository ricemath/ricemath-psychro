Start: fix readme_and_guide_links_resolve failure and refurb ValueError in tools/gen_help.py.
Verified: doc_examples passes, gen_help compiles; refurb not installed here (ValueError is tool-side).
Fixed help_text test: restored direct __doc__ assignment in psychrolib.py and generator. help_text, doc_examples pass.
