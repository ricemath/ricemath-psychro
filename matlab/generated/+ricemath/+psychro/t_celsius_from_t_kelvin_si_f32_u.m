function [result, err] = t_celsius_from_t_kelvin_si_f32_u(t_kelvin, t_kelvin_std_dev)
    % T_CELSIUS_FROM_T_KELVIN_SI_F32_U  Convert a temperature from kelvin to degrees Celsius., wi...
    %
    %   result = ricemath.psychro.t_celsius_from_t_kelvin_si_f32_u(t_kelvin, t_kelvin_std_dev)
    %   [result, err] = ricemath.psychro.t_celsius_from_t_kelvin_si_f32_u(t_kelvin, t_kelvin_std_...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     t_kelvin [K]: Temperature in kelvin
    %     t_kelvin_std_dev [K]: Standard deviation of t_kelvin
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     t_celsius [degC]: Temperature in degrees Celsius
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('t_celsius_from_t_kelvin_si_f32_u', t_kelvin, t_kelvin_std_dev);
    else
      result = ricemath_psychro_call('t_celsius_from_t_kelvin_si_f32_u', t_kelvin, t_kelvin_std_dev);
    end
    end
