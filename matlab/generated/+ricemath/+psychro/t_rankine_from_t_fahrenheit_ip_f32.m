function t_rankine = t_rankine_from_t_fahrenheit_ip_f32(t_fahrenheit)
    % T_RANKINE_FROM_T_FAHRENHEIT_IP_F32  Convert a temperature from degrees Fahrenheit to degree...
    %
    %   t_rankine = ricemath.psychro.t_rankine_from_t_fahrenheit_ip_f32(t_fahrenheit)
    %
    %   Inputs
    %     t_fahrenheit [degF]: Temperature in degrees Fahrenheit
    %
    %   Outputs
    %     t_rankine [degR]: Temperature in degrees Rankine
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      t_rankine = ricemath_psychro_call('t_rankine_from_t_fahrenheit_ip_f32', t_fahrenheit);
    end
