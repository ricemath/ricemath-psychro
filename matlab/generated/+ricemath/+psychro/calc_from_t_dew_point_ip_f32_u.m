function [result, err] = calc_from_t_dew_point_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev)
    % CALC_FROM_T_DEW_POINT_IP_F32_U  All main properties from dry-bulb temperature, dew-point te...
    %
    %   result = ricemath.psychro.calc_from_t_dew_point_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, ...
    %   [result, err] = ricemath.psychro.calc_from_t_dew_point_ip_f32_u(t_dry_bulb, t_dry_bulb_st...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     t_dry_bulb_std_dev [degF]: Standard deviation of t_dry_bulb
    %     t_dew_point [degF]: Dew-point temperature
    %     t_dew_point_std_dev [degF]: Standard deviation of t_dew_point
    %     pressure [psi]: Total (atmospheric) pressure
    %     pressure_std_dev [psi]: Standard deviation of pressure
    %
    %   Outputs
    %     result: struct with one field per output, named as below
    %     each field is a struct with the fields value, std_dev and note
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %     t_wet_bulb [degF]: Wet-bulb temperature
    %     rel_hum [1]: Relative humidity, fraction
    %     vap_pres [psi]: Partial pressure of water vapour in moist air
    %     moist_air_enthalpy [Btu/lb]: Enthalpy of moist air per mass of dry air
    %     moist_air_volume [ft3/lb]: Specific volume of moist air per mass of dry air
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
      [result, err] = ricemath_psychro_call('calc_from_t_dew_point_ip_f32_u', t_dry_bulb, t_dry_bulb_std_dev, t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev);
    else
      result = ricemath_psychro_call('calc_from_t_dew_point_ip_f32_u', t_dry_bulb, t_dry_bulb_std_dev, t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev);
    end
    end
