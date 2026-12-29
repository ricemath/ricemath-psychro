function failures = run_tests()
    % RUN_TESTS  Run test() on every test_*.m file of this folder; return the failure count.
    %
    %   failures = run_tests()
    %
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [~, name] = fileparts(files(k).name);
        [passed, total] = test(name, 'quiet');
        printf('%s: %d of %d passed\n', name, passed, total);
        if total == 0
            printf('%s: no tests ran\n', name);
            failures = failures + 1;
        elseif passed < total
            printf('%s: %d test(s) failed\n', name, total - passed);
        end
        failures = failures + (total - passed);
    end
end
