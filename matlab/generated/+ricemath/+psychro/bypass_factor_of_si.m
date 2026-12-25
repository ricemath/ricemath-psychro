function [result, err] = bypass_factor_of_si(h_in, h_out, h_adp)
    % BYPASS_FACTOR_OF_SI  Bypass factor from enthalpies
    %
    %   result = ricemath.psychro.bypass_factor_of_si(h_in, h_out, h_adp)
    %   [result, err] = ricemath.psychro.bypass_factor_of_si(h_in, h_out, h_adp)
    %
    %   Inputs
    %     h_in [1]: h_in
    %     h_out [1]: h_out
    %     h_adp [1]: h_adp
    %
    %   Outputs
    %     result [1]: result
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('bypass_factor_of_si', h_in, h_out, h_adp);
    else
      result = ricemath_psychro_call('bypass_factor_of_si', h_in, h_out, h_adp);
    end
    end
