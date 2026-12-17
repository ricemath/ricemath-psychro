function [result, err] = calc_from_t_wet_bulb_si_f32(t_dry_bulb, t_wet_bulb, pressure)
    % CALC_FROM_T_WET_BULB_SI_F32  All main properties from dry-bulb temperature, wet-bulb temper...
    %
    %   result = ricemath.psychro.calc_from_t_wet_bulb_si_f32(t_dry_bulb, t_wet_bulb, pressure)
    %   [result, err] = ricemath.psychro.calc_from_t_wet_bulb_si_f32(t_dry_bulb, t_wet_bulb, pres...
    %
    %   Inputs
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     t_wet_bulb [degC]: Wet-bulb temperature
    %     pressure [Pa]: Total (atmospheric) pressure
    %
    %   Outputs
    %     result: struct with the fields below, each the shape of the input
    %     hum_ratio [kg/kg]: Humidity ratio, mass of water per mass of dry air
    %     t_dew_point [degC]: Dew-point temperature
    %     rel_hum [1]: Relative humidity, fraction
    %     vap_pres [Pa]: Partial pressure of water vapour in moist air
    %     moist_air_enthalpy [J/kg]: Enthalpy of moist air per mass of dry air
    %     moist_air_volume [m3/kg]: Specific volume of moist air per mass of dry air
    %     degree_of_saturation [1]: Degree of saturation, humidity ratio over saturated humidity ...
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('calc_from_t_wet_bulb_si_f32', t_dry_bulb, t_wet_bulb, pressure);
    else
      result = ricemath_psychro_call('calc_from_t_wet_bulb_si_f32', t_dry_bulb, t_wet_bulb, pressure);
    end
    end
