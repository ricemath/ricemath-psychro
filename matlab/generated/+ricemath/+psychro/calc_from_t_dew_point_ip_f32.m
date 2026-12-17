function [result, err] = calc_from_t_dew_point_ip_f32(t_dry_bulb, t_dew_point, pressure)
    % CALC_FROM_T_DEW_POINT_IP_F32  All main properties from dry-bulb temperature, dew-point temp...
    %
    %   result = ricemath.psychro.calc_from_t_dew_point_ip_f32(t_dry_bulb, t_dew_point, pressure)
    %   [result, err] = ricemath.psychro.calc_from_t_dew_point_ip_f32(t_dry_bulb, t_dew_point, pr...
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     t_dew_point [degF]: Dew-point temperature
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     result: struct with the fields below, each the shape of the input
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %     t_wet_bulb [degF]: Wet-bulb temperature
    %     rel_hum [1]: Relative humidity, fraction
    %     vap_pres [psi]: Partial pressure of water vapour in moist air
    %     moist_air_enthalpy [Btu/lb]: Enthalpy of moist air per mass of dry air
    %     moist_air_volume [ft3/lb]: Specific volume of moist air per mass of dry air
    %     degree_of_saturation [1]: Degree of saturation, humidity ratio over saturated humidity ...
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('calc_from_t_dew_point_ip_f32', t_dry_bulb, t_dew_point, pressure);
    else
      result = ricemath_psychro_call('calc_from_t_dew_point_ip_f32', t_dry_bulb, t_dew_point, pressure);
    end
    end
