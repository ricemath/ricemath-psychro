function [result, err] = humidex_f32(t_c, dew_point_c)
    % HUMIDEX_F32  T_c and dew_point_c in degC; result humidex number
    %
    %   result = ricemath.psychro.humidex_f32(t_c, dew_point_c)
    %   [result, err] = ricemath.psychro.humidex_f32(t_c, dew_point_c)
    %
    %   Inputs
    %     t_c [1]: t_c
    %     dew_point_c [1]: dew_point_c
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
      [result, err] = ricemath_psychro_call('humidex_f32', t_c, dew_point_c);
    else
      result = ricemath_psychro_call('humidex_f32', t_c, dew_point_c);
    end
    end
