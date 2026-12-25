function [result, err] = coil_bypass_ip(t_in, w_in, t_apparatus_dew_point, bypass_factor, pressure)
    % COIL_BYPASS_IP  Coil with a bypass factor
    %
    %   result = ricemath.psychro.coil_bypass_ip(t_in, w_in, t_apparatus_dew_point, bypass_factor...
    %   [result, err] = ricemath.psychro.coil_bypass_ip(t_in, w_in, t_apparatus_dew_point, bypass...
    %
    %   Inputs
    %     t_in [1]: t_in
    %     w_in [1]: w_in
    %     t_apparatus_dew_point [1]: t_apparatus_dew_point
    %     bypass_factor [1]: bypass_factor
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
      [result, err] = ricemath_psychro_call('coil_bypass_ip', t_in, w_in, t_apparatus_dew_point, bypass_factor, pressure);
    else
      result = ricemath_psychro_call('coil_bypass_ip', t_in, w_in, t_apparatus_dew_point, bypass_factor, pressure);
    end
    end
