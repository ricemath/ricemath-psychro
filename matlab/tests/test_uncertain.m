function test_uncertain()
    % TEST_UNCERTAIN  Octave tests of the forms with an uncertainty (run by run_tests).
    %
    %   The coverage test reads capi/generated/ricemath_psychro_uncertain.h and fails with
    %   the name of each export that has no wrapper in matlab/generated.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    disp('use test(''test_uncertain'')');
end

%!function names = header_names()
%!  text = fileread(fullfile(pwd, 'capi', 'generated', 'ricemath_psychro_uncertain.h'));
%!  tok = regexp(text, 'int32_t rm_psychro_(\w+)_propagate\(', 'tokens');
%!  names = cellfun(@(t) [t{1} '_u'], tok, 'UniformOutput', false);
%!endfunction

%!function bad = missing_names(names, have)
%!  bad = names(~ismember(names, have));
%!endfunction

%!function have = wrapper_names()
%!  pkg = fullfile(pwd, 'matlab', 'generated', '+ricemath', '+psychro');
%!  files = dir(fullfile(pkg, '*_u.m'));
%!  have = cellfun(@(f) f(1:end - 2), {files.name}, 'UniformOutput', false);
%!endfunction

%!test
%! names = header_names();
%! assert(numel(names) >= 172);
%! bad = missing_names(names, wrapper_names());
%! assert(isempty(bad), ['no wrapper for: ' strjoin(bad, ', ')]);
%! assert(all(ismember(names, ricemath_psychro_mex('functions'))));

%!test
%! % A copy of the list without one function fails and names it.
%! have = wrapper_names();
%! have(strcmp(have, 'sat_vap_pres_si_u')) = [];
%! bad = missing_names(header_names(), have);
%! assert(bad, {'sat_vap_pres_si_u'});

%!test
%! % The value of a form with an uncertainty is the value of the plain function.
%! r = ricemath.psychro.sat_vap_pres_si_u(20, 0.5);
%! assert(r.value, ricemath.psychro.sat_vap_pres_si(20));
%! assert(r.std_dev > 0);
%! assert(r.note, 0);
%! r = ricemath.psychro.sat_vap_pres_ip_u(68, 1);
%! assert(r.value, ricemath.psychro.sat_vap_pres_ip(68));

%!test
%! s = ricemath.psychro.calc_from_rel_hum_si(20, 0.5, 101325);
%! r = ricemath.psychro.calc_from_rel_hum_si_u(20, 0.5, 0.02, 0.01, 101325, 10);
%! assert(r.hum_ratio.value, s.hum_ratio);
%! assert(r.t_dew_point.value, s.t_dew_point);
%! assert(r.hum_ratio.std_dev > 0);

%!test
%! % Zero standard deviation gives zero standard deviation; arrays are broadcast.
%! t = [0 10 20; 30 35 40];
%! r = ricemath.psychro.sat_vap_pres_si_u(t, 0);
%! assert(size(r.value), size(t));
%! assert(r.std_dev, zeros(size(t)));
%! assert(r.value, ricemath.psychro.sat_vap_pres_si(t));

%!test
%! r = ricemath.psychro.sat_vap_pres_si_f32_u(20, 0.5);
%! assert(class(r.value), 'single');
%! assert(class(r.std_dev), 'single');

%!test
%! % An invalid input throws the error of the plain function.
%! id = '';
%! try
%!   ricemath.psychro.sat_vap_pres_si_u(-500, 0.1);
%! catch caught
%!   id = caught.identifier;
%! end
%! assert(id, 'ricemath:psychro:out_of_range');

%!test
%! % A bad standard deviation is a C status; with two outputs it is a struct.
%! [r, err] = ricemath.psychro.sat_vap_pres_si_u(20, -1);
%! assert(r, []);
%! assert(err.kind_name, 'bad_std_dev');
%! assert(err.input, 't_dry_bulb');

%!error <real array> ricemath.psychro.sat_vap_pres_si_u('a', 1)
