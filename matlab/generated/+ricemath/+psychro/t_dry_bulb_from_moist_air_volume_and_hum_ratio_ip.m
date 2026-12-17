function t_dry_bulb = t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip(volume, hum_ratio, pressure)
    % T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO_IP  Dry-bulb temperature from moist-air spec...
    %
    %   t_dry_bulb = ricemath.psychro.t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip(volume, h...
    %
    %   Inputs
    %     volume [ft3/lb]: Specific volume of moist air per mass of dry air
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      t_dry_bulb = ricemath_psychro_call('t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip', volume, hum_ratio, pressure);
    end
