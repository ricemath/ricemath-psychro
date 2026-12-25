function [result, err] = mix_fraction_for_temperature_si(t1, w1, t2, w2, t_target, pressure)
    % MIX_FRACTION_FOR_TEMPERATURE_SI  Fraction of stream 1 for a target temperature
    %
    %   result = ricemath.psychro.mix_fraction_for_temperature_si(t1, w1, t2, w2, t_target, press...
    %   [result, err] = ricemath.psychro.mix_fraction_for_temperature_si(t1, w1, t2, w2, t_target...
    %
    %   Inputs
    %     t1 [1]: t1
    %     w1 [1]: w1
    %     t2 [1]: t2
    %     w2 [1]: w2
    %     t_target [1]: t_target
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
      [result, err] = ricemath_psychro_call('mix_fraction_for_temperature_si', t1, w1, t2, w2, t_target, pressure);
    else
      result = ricemath_psychro_call('mix_fraction_for_temperature_si', t1, w1, t2, w2, t_target, pressure);
    end
    end
