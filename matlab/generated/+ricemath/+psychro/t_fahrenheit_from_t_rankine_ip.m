function [t_fahrenheit, err] = t_fahrenheit_from_t_rankine_ip(t_rankine)
    % T_FAHRENHEIT_FROM_T_RANKINE_IP  Convert a temperature from degrees Rankine to degrees Fahre...
    %
    %   t_fahrenheit = ricemath.psychro.t_fahrenheit_from_t_rankine_ip(t_rankine)
    %   [t_fahrenheit, err] = ricemath.psychro.t_fahrenheit_from_t_rankine_ip(t_rankine)
    %
    %   Inputs
    %     t_rankine [degR]: Temperature in degrees Rankine
    %
    %   Outputs
    %     t_fahrenheit [degF]: Temperature in degrees Fahrenheit
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [t_fahrenheit, err] = ricemath_psychro_call('t_fahrenheit_from_t_rankine_ip', t_rankine);
    else
      t_fahrenheit = ricemath_psychro_call('t_fahrenheit_from_t_rankine_ip', t_rankine);
    end
    end
