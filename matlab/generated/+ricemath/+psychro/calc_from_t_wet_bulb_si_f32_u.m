function [result, err] = calc_from_t_wet_bulb_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev)
    % CALC_FROM_T_WET_BULB_SI_F32_U  All main properties from dry-bulb temperature, wet-bulb temp...
    %
    %   result = ricemath.psychro.calc_from_t_wet_bulb_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t...
    %   [result, err] = ricemath.psychro.calc_from_t_wet_bulb_si_f32_u(t_dry_bulb, t_dry_bulb_std...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     t_dry_bulb_std_dev [degC]: Standard deviation of t_dry_bulb
    %     t_wet_bulb [degC]: Wet-bulb temperature
    %     t_wet_bulb_std_dev [degC]: Standard deviation of t_wet_bulb
    %     pressure [Pa]: Total (atmospheric) pressure
    %     pressure_std_dev [Pa]: Standard deviation of pressure
    %
    %   Outputs
    %     result: struct with one field per output, named as below
    %     each field is a struct with the fields value, std_dev and note
    %     hum_ratio [kg/kg]: Humidity ratio, mass of water per mass of dry air
    %     t_dew_point [degC]: Dew-point temperature
    %     rel_hum [1]: Relative humidity, fraction
    %     vap_pres [Pa]: Partial pressure of water vapour in moist air
    %     moist_air_enthalpy [J/kg]: Enthalpy of moist air per mass of dry air
    %     moist_air_volume [m3/kg]: Specific volume of moist air per mass of dry air
    %     degree_of_saturation [1]: Degree of saturation, humidity ratio over saturated humidity ...
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('calc_from_t_wet_bulb_si_f32_u', t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev);
    else
      result = ricemath_psychro_call('calc_from_t_wet_bulb_si_f32_u', t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev);
    end
    end
