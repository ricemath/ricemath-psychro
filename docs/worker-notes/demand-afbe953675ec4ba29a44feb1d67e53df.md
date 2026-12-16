Start: fix podchecker duplicate link target warnings in Psychro.pm and the gate hang/fail (perl subtest). Plan: run podchecker, fix.
Added perl/t/22-pod.t + MANIFEST entry; podchecker -warnings -warnings clean. Gate cannot run here (no FFI::Platypus, perltidy).
