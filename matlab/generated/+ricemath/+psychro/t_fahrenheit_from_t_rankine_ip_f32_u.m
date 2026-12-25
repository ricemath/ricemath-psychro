function [result, err] = t_fahrenheit_from_t_rankine_ip_f32_u(t_rankine, t_rankine_std_dev)
    % T_FAHRENHEIT_FROM_T_RANKINE_IP_F32_U  Convert a temperature from degrees Rankine to degrees...
    %
    %   result = ricemath.psychro.t_fahrenheit_from_t_rankine_ip_f32_u(t_rankine, t_rankine_std_dev)
    %   [result, err] = ricemath.psychro.t_fahrenheit_from_t_rankine_ip_f32_u(t_rankine, t_rankin...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     t_rankine [degR]: Temperature in degrees Rankine
    %     t_rankine_std_dev [degR]: Standard deviation of t_rankine
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     t_fahrenheit [degF]: Temperature in degrees Fahrenheit
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('t_fahrenheit_from_t_rankine_ip_f32_u', t_rankine, t_rankine_std_dev);
    else
      result = ricemath_psychro_call('t_fahrenheit_from_t_rankine_ip_f32_u', t_rankine, t_rankine_std_dev);
    end
    end
