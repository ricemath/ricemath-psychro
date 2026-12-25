function [result, err] = mix_fraction_for_humidity_ip(w1, w2, w_target)
    % MIX_FRACTION_FOR_HUMIDITY_IP  Fraction of stream 1 for a target humidity ratio
    %
    %   result = ricemath.psychro.mix_fraction_for_humidity_ip(w1, w2, w_target)
    %   [result, err] = ricemath.psychro.mix_fraction_for_humidity_ip(w1, w2, w_target)
    %
    %   Inputs
    %     w1 [1]: w1
    %     w2 [1]: w2
    %     w_target [1]: w_target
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
      [result, err] = ricemath_psychro_call('mix_fraction_for_humidity_ip', w1, w2, w_target);
    else
      result = ricemath_psychro_call('mix_fraction_for_humidity_ip', w1, w2, w_target);
    end
    end
