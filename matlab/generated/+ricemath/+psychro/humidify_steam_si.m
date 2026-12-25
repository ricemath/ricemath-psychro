function [result, err] = humidify_steam_si(m, t_in, w_in, steam_flow, steam_enthalpy, pressure)
    % HUMIDIFY_STEAM_SI  Add steam to a stream
    %
    %   result = ricemath.psychro.humidify_steam_si(m, t_in, w_in, steam_flow, steam_enthalpy, pr...
    %   [result, err] = ricemath.psychro.humidify_steam_si(m, t_in, w_in, steam_flow, steam_entha...
    %
    %   Inputs
    %     m [1]: m
    %     t_in [1]: t_in
    %     w_in [1]: w_in
    %     steam_flow [1]: steam_flow
    %     steam_enthalpy [1]: steam_enthalpy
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
      [result, err] = ricemath_psychro_call('humidify_steam_si', m, t_in, w_in, steam_flow, steam_enthalpy, pressure);
    else
      result = ricemath_psychro_call('humidify_steam_si', m, t_in, w_in, steam_flow, steam_enthalpy, pressure);
    end
    end
