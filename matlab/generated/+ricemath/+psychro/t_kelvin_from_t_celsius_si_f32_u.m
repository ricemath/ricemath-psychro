function [result, err] = t_kelvin_from_t_celsius_si_f32_u(t_celsius, t_celsius_std_dev)
    % T_KELVIN_FROM_T_CELSIUS_SI_F32_U  Convert a temperature from degrees Celsius to kelvin., wi...
    %
    %   result = ricemath.psychro.t_kelvin_from_t_celsius_si_f32_u(t_celsius, t_celsius_std_dev)
    %   [result, err] = ricemath.psychro.t_kelvin_from_t_celsius_si_f32_u(t_celsius, t_celsius_st...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     t_celsius [degC]: Temperature in degrees Celsius
    %     t_celsius_std_dev [degC]: Standard deviation of t_celsius
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     t_kelvin [K]: Temperature in kelvin
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('t_kelvin_from_t_celsius_si_f32_u', t_celsius, t_celsius_std_dev);
    else
      result = ricemath_psychro_call('t_kelvin_from_t_celsius_si_f32_u', t_celsius, t_celsius_std_dev);
    end
    end
