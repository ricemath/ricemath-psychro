function test_errors()
    % TEST_ERRORS  Octave tests of the two output forms of the wrappers (run by run_tests).
    %
    %   One error for each kind that the fixtures hold (out_of_range, inconsistent_inputs,
    %   non_finite), in the one-output form (throws) and the two-output form (does not throw).
    %
    %   Copyright (c) 2026 Kevin J. Rice
    disp('use test(''test_errors'')');
end

%!function check_kind(fn, args, kind, input, index)
%!  % One output: throws the identifier of the kind, with the words of the Rust text.
%!  id = '';
%!  msg = '';
%!  try
%!    fn(args{:});
%!  catch caught
%!    id = caught.identifier;
%!    msg = caught.message;
%!  end
%!  assert(id, ['ricemath:psychro:' kind]);
%!  assert(~isempty(strfind(msg, ['input `' input '`'])));
%!  % Two outputs: no throw, result [], err holds the status and the detail.
%!  [r, err] = fn(args{:});
%!  assert(isempty(r));
%!  assert(err.kind_name, kind);
%!  assert(err.status, index * 256 + 256 + find(strcmp(kind, ...
%!    {'out_of_range', 'inconsistent_inputs', 'no_convergence', 'non_finite'})));
%!  assert(err.input, input);
%!  assert(err.input_index, index);
%!  assert(err.element, 1);
%!  assert(~isempty(strfind(err.message, ['input `' input '`'])));
%!endfunction

%!test
%! check_kind(@ricemath.psychro.sat_vap_pres_si, {-500}, 'out_of_range', 't_dry_bulb', 0);

%!test
%! check_kind(@ricemath.psychro.sat_vap_pres_si, {NaN}, 'non_finite', 't_dry_bulb', 0);

%!test
%! check_kind(@ricemath.psychro.t_wet_bulb_from_t_dew_point_si, {20, 30, 101325}, ...
%!            'inconsistent_inputs', 't_dew_point', 1);

%!test
%! % Given success in the two-output form, then err is [] and the result is the same.
%! [r, err] = ricemath.psychro.sat_vap_pres_si(20);
%! assert(isempty(err));
%! assert(r, ricemath.psychro.sat_vap_pres_si(20));

%!test
%! % Given an f32 export in the two-output form, then the error has the same detail.
%! [r, err] = ricemath.psychro.sat_vap_pres_si_f32(single(-500));
%! assert(isempty(r));
%! assert(err.input, 't_dry_bulb');

%!test
%! % Given the element of an array that fails, then err.element names it (from 1).
%! [~, err] = ricemath.psychro.sat_vap_pres_si([20 -500 30]);
%! assert(err.element, 2);

%!error <real array> ricemath.psychro.sat_vap_pres_si('a')
