function [result, err] = t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_u(volume, volume_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)
    % T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO_IP_F32_U  Dry-bulb temperature from moist-ai...
    %
    %   result = ricemath.psychro.t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_u(volume,...
    %   [result, err] = ricemath.psychro.t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_u(...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     volume [ft3/lb]: Specific volume of moist air per mass of dry air
    %     volume_std_dev [ft3/lb]: Standard deviation of volume
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %     hum_ratio_std_dev [lb/lb]: Standard deviation of hum_ratio
    %     pressure [psi]: Total (atmospheric) pressure
    %     pressure_std_dev [psi]: Standard deviation of pressure
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_u', volume, volume_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev);
    else
      result = ricemath_psychro_call('t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_u', volume, volume_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev);
    end
    end
