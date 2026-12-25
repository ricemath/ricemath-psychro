function [result, err] = t_rankine_from_t_fahrenheit_ip_f32_u(t_fahrenheit, t_fahrenheit_std_dev)
    % T_RANKINE_FROM_T_FAHRENHEIT_IP_F32_U  Convert a temperature from degrees Fahrenheit to degr...
    %
    %   result = ricemath.psychro.t_rankine_from_t_fahrenheit_ip_f32_u(t_fahrenheit, t_fahrenheit...
    %   [result, err] = ricemath.psychro.t_rankine_from_t_fahrenheit_ip_f32_u(t_fahrenheit, t_fah...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     t_fahrenheit [degF]: Temperature in degrees Fahrenheit
    %     t_fahrenheit_std_dev [degF]: Standard deviation of t_fahrenheit
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     t_rankine [degR]: Temperature in degrees Rankine
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('t_rankine_from_t_fahrenheit_ip_f32_u', t_fahrenheit, t_fahrenheit_std_dev);
    else
      result = ricemath_psychro_call('t_rankine_from_t_fahrenheit_ip_f32_u', t_fahrenheit, t_fahrenheit_std_dev);
    end
    end
