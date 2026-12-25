function [result, err] = mix_streams_ip(m1, t1, w1, m2, t2, w2, pressure)
    % MIX_STREAMS_IP  Mix two streams; flows per dry air
    %
    %   result = ricemath.psychro.mix_streams_ip(m1, t1, w1, m2, t2, w2, pressure)
    %   [result, err] = ricemath.psychro.mix_streams_ip(m1, t1, w1, m2, t2, w2, pressure)
    %
    %   Inputs
    %     m1 [1]: m1
    %     t1 [1]: t1
    %     w1 [1]: w1
    %     m2 [1]: m2
    %     t2 [1]: t2
    %     w2 [1]: w2
    %     pressure [1]: pressure
    %
    %   Outputs
    %     result: struct with the fields below, each the shape of the input
    %     dry_air_flow [1]: dry_air_flow
    %     t_dry_bulb [1]: t_dry_bulb
    %     hum_ratio [1]: hum_ratio
    %     enthalpy [1]: enthalpy
    %     rel_hum [1]: rel_hum
    %     fog [1]: fog
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('mix_streams_ip', m1, t1, w1, m2, t2, w2, pressure);
    else
      result = ricemath_psychro_call('mix_streams_ip', m1, t1, w1, m2, t2, w2, pressure);
    end
    end
