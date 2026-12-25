function [result, err] = hum_ratio_from_rel_hum_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev, pressure, pressure_std_dev)
    % HUM_RATIO_FROM_REL_HUM_IP_F32_U  Humidity ratio from dry-bulb temperature, relative humidit...
    %
    %   result = ricemath.psychro.hum_ratio_from_rel_hum_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev,...
    %   [result, err] = ricemath.psychro.hum_ratio_from_rel_hum_ip_f32_u(t_dry_bulb, t_dry_bulb_s...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     t_dry_bulb_std_dev [degF]: Standard deviation of t_dry_bulb
    %     rel_hum [1]: Relative humidity, fraction
    %     rel_hum_std_dev [1]: Standard deviation of rel_hum
    %     pressure [psi]: Total (atmospheric) pressure
    %     pressure_std_dev [psi]: Standard deviation of pressure
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('hum_ratio_from_rel_hum_ip_f32_u', t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev, pressure, pressure_std_dev);
    else
      result = ricemath_psychro_call('hum_ratio_from_rel_hum_ip_f32_u', t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev, pressure, pressure_std_dev);
    end
    end
