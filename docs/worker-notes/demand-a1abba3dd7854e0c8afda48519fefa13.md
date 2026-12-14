I will inspect the plan, status, and existing Perl distribution before changing code.
I will resolve the retained Perl lint findings with the smallest allowed change.
I will run the focused Perl checks and the declared tools/gate.sh gate.
I will preserve fixtures, task scope, and the existing gate behavior.
Focused checks pass: perlcritic for all three Perl sources, perltidy for the changed test, and prove (14 assertions). Fixed croak usage, package/return declarations, regex /x flags, and formatting; next run the full gate.
