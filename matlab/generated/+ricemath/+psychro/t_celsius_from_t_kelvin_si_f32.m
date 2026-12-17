function [t_celsius, err] = t_celsius_from_t_kelvin_si_f32(t_kelvin)
    % T_CELSIUS_FROM_T_KELVIN_SI_F32  Convert a temperature from kelvin to degrees Celsius.
    %
    %   t_celsius = ricemath.psychro.t_celsius_from_t_kelvin_si_f32(t_kelvin)
    %   [t_celsius, err] = ricemath.psychro.t_celsius_from_t_kelvin_si_f32(t_kelvin)
    %
    %   Inputs
    %     t_kelvin [K]: Temperature in kelvin
    %
    %   Outputs
    %     t_celsius [degC]: Temperature in degrees Celsius
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [t_celsius, err] = ricemath_psychro_call('t_celsius_from_t_kelvin_si_f32', t_kelvin);
    else
      t_celsius = ricemath_psychro_call('t_celsius_from_t_kelvin_si_f32', t_kelvin);
    end
    end
