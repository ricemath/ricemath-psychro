I will inspect the reported verification audit and the repository rules.
I will repair coverage for the changed test sites without weakening the audit.
I will run focused Rust tests and relevant checks; the full gate belongs to the factory.
Reproduced the failure: 11 missing records, all in the language-documentation audit, and no stale records. Added site-specific structural/exclusion explanations; kept the scanner and all numerical bounds unchanged. Next run the focused audit and related tests.
