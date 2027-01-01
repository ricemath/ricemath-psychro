# SVERIF follow-ups after recheck 6 (2027-01-01, base ec0622bd)

Grade B. Open rows:

- F1 (B): statements D1.47, D1.48, D2.2, D3.3, D3.11, D3.14, D3.20, D3.21, D4.2, D6.1, D6.2, D6.3, D6.5, D6.7, D7.1, D7.3, D7.4 and D7.5 stay SKIPPED. Limit: D1.47, D1.48, D2.2 and D7.1 need the pinned PsychroLib checkout from the owner; we may not fetch it. The others need exhaustive audits.
- F8 (B), D3.3: format-limit cells; fails `tests/sverif.rs::core_format_limits_agree_with_oracle` (ignored).
- F9 (B), D3.11: saturation-threshold neighbors; fails `tests/sverif.rs::core_saturation_pressure_neighbors_agree_with_oracle` (ignored).
- F11 (B), D3.20: guarded denominators; fails `tests/sverif.rs::core_guarded_denominators_agree_with_oracle` (ignored).
- F12 (B), D3.21: atmosphere power base; fails `tests/sverif.rs::core_power_base_zero_agrees_with_oracle` (ignored).

Closed in recheck 6: F7 (D3.4 is yes), F6.

Open C header gaps found by `tests/sverif_doc_audit_core.rs::every_c_header_item_has_its_documents_or_a_finding` (grade B, each needs a header doc fix in a later row):

- F13 (B): C-GAP ricemath_psychro.h no document
- F13 (B): C-GAP ricemath_psychro.h no example
- F13 (B): C-GAP ricemath_psychro.h no source
- F13 (B): C-GAP ricemath_psychro_comfort.h no document
- F13 (B): C-GAP ricemath_psychro_comfort.h no errors
- F13 (B): C-GAP ricemath_psychro_comfort.h no source
- F13 (B): C-GAP ricemath_psychro_comfort_uncertain.h no document
- F13 (B): C-GAP ricemath_psychro_comfort_uncertain.h no errors
- F13 (B): C-GAP ricemath_psychro_comfort_uncertain.h no source
- F13 (B): C-GAP ricemath_psychro_forms.h no document
- F13 (B): C-GAP ricemath_psychro_forms.h no errors
- F13 (B): C-GAP ricemath_psychro_forms.h no example
- F13 (B): C-GAP ricemath_psychro_forms.h no source
- F13 (B): C-GAP ricemath_psychro_uncertain.h no document
- F13 (B): C-GAP ricemath_psychro_uncertain.h no errors
- F13 (B): C-GAP ricemath_psychro_uncertain.h no example
- F13 (B): C-GAP ricemath_psychro_uncertain.h no source
- F13 (B): C-GAP ricemath_psychro_uncertain.h no unit
- F13 (B): C-GAP ricemath_psychro_whole_task.h no errors
- F13 (B): C-GAP ricemath_psychro_whole_task.h no source
