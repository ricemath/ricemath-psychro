Plan: add Usage/Errors/Examples/See also to public fns 31-43 of src/si.rs (docs only). Owner goal: user-facing rustdoc. Then cargo test --doc, cargo doc, gate.
Read fns 31-43, specs, system.rs. fns are in si module only, so doctests import ricemath_psychro::si::<fn>; replace old Errors/Examples in place. Next: edit.
