function [result, err] = humidify_adiabatic_ip(t_in, w_in, effectiveness, pressure)
    % HUMIDIFY_ADIABATIC_IP  Spray or pad humidifier
    %
    %   result = ricemath.psychro.humidify_adiabatic_ip(t_in, w_in, effectiveness, pressure)
    %   [result, err] = ricemath.psychro.humidify_adiabatic_ip(t_in, w_in, effectiveness, pressure)
    %
    %   Inputs
    %     t_in [1]: t_in
    %     w_in [1]: w_in
    %     effectiveness [1]: effectiveness
    %     pressure [1]: pressure
    %
    %   Outputs
    %     result: struct with the fields below, each the shape of the input
    %     t_dry_bulb [1]: t_dry_bulb
    %     hum_ratio [1]: hum_ratio
    %     enthalpy [1]: enthalpy
    %     rel_hum [1]: rel_hum
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('humidify_adiabatic_ip', t_in, w_in, effectiveness, pressure);
    else
      result = ricemath_psychro_call('humidify_adiabatic_ip', t_in, w_in, effectiveness, pressure);
    end
    end
