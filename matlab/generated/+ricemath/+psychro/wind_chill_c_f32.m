function [result, err] = wind_chill_c_f32(t_c, v_kmh)
    % WIND_CHILL_C_F32  T_c in degC, v_kmh in km/h; result degC
    %
    %   result = ricemath.psychro.wind_chill_c_f32(t_c, v_kmh)
    %   [result, err] = ricemath.psychro.wind_chill_c_f32(t_c, v_kmh)
    %
    %   Inputs
    %     t_c [1]: t_c
    %     v_kmh [1]: v_kmh
    %
    %   Outputs
    %     result [1]: result
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('wind_chill_c_f32', t_c, v_kmh);
    else
      result = ricemath_psychro_call('wind_chill_c_f32', t_c, v_kmh);
    end
    end
