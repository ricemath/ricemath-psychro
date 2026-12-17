function t_fahrenheit = t_fahrenheit_from_t_rankine_ip(t_rankine)
    % T_FAHRENHEIT_FROM_T_RANKINE_IP  Convert a temperature from degrees Rankine to degrees Fahre...
    %
    %   t_fahrenheit = ricemath.psychro.t_fahrenheit_from_t_rankine_ip(t_rankine)
    %
    %   Inputs
    %     t_rankine [degR]: Temperature in degrees Rankine
    %
    %   Outputs
    %     t_fahrenheit [degF]: Temperature in degrees Fahrenheit
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      t_fahrenheit = ricemath_psychro_call('t_fahrenheit_from_t_rankine_ip', t_rankine);
    end
