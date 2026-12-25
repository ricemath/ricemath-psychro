function [result, err] = t_dew_point_from_hum_ratio_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)
    % T_DEW_POINT_FROM_HUM_RATIO_IP_F32_U  Dew-point temperature from dry-bulb temperature, humid...
    %
    %   result = ricemath.psychro.t_dew_point_from_hum_ratio_ip_f32_u(t_dry_bulb, t_dry_bulb_std_...
    %   [result, err] = ricemath.psychro.t_dew_point_from_hum_ratio_ip_f32_u(t_dry_bulb, t_dry_bu...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     t_dry_bulb_std_dev [degF]: Standard deviation of t_dry_bulb
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %     hum_ratio_std_dev [lb/lb]: Standard deviation of hum_ratio
    %     pressure [psi]: Total (atmospheric) pressure
    %     pressure_std_dev [psi]: Standard deviation of pressure
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     t_dew_point [degF]: Dew-point temperature
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('t_dew_point_from_hum_ratio_ip_f32_u', t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev);
    else
      result = ricemath_psychro_call('t_dew_point_from_hum_ratio_ip_f32_u', t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev);
    end
    end
