function [result, err] = sensible_heat_si(m, t_in, t_out, w, pressure)
    % SENSIBLE_HEAT_SI  Sensible heat of a stream with no condensate
    %
    %   result = ricemath.psychro.sensible_heat_si(m, t_in, t_out, w, pressure)
    %   [result, err] = ricemath.psychro.sensible_heat_si(m, t_in, t_out, w, pressure)
    %
    %   Inputs
    %     m [1]: m
    %     t_in [1]: t_in
    %     t_out [1]: t_out
    %     w [1]: w
    %     pressure [1]: pressure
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
      [result, err] = ricemath_psychro_call('sensible_heat_si', m, t_in, t_out, w, pressure);
    else
      result = ricemath_psychro_call('sensible_heat_si', m, t_in, t_out, w, pressure);
    end
    end
