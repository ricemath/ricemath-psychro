function t_kelvin = t_kelvin_from_t_celsius_si_f32(t_celsius)
    % T_KELVIN_FROM_T_CELSIUS_SI_F32  Convert a temperature from degrees Celsius to kelvin.
    %
    %   t_kelvin = ricemath.psychro.t_kelvin_from_t_celsius_si_f32(t_celsius)
    %
    %   Inputs
    %     t_celsius [degC]: Temperature in degrees Celsius
    %
    %   Outputs
    %     t_kelvin [K]: Temperature in kelvin
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      t_kelvin = ricemath_psychro_call('t_kelvin_from_t_celsius_si_f32', t_celsius);
    end
