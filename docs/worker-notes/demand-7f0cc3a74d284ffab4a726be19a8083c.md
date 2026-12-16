Plan: fix cpan.yml secret rules in tools/check_release_files.py, add cpan.yml checks in perl/t/00-dist.t, fix perlcritic on 00-dist.t, docs, then run gate.
Minute ~10: refactored 00-dist.t cpan checks into sub (main complexity was 21). check_release_files.py already passes (release files are consistent). Perl::Critic/Tidy/FFI::Platypus not installed here: cannot run perl gate.
