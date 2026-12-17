function t_dry_bulb = t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32(volume, hum_ratio, pressure)
    % T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO_SI_F32  Dry-bulb temperature from moist-air ...
    %
    %   t_dry_bulb = ricemath.psychro.t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32(volum...
    %
    %   Inputs
    %     volume [m3/kg]: Specific volume of moist air per mass of dry air
    %     hum_ratio [kg/kg]: Humidity ratio, mass of water per mass of dry air
    %     pressure [Pa]: Total (atmospheric) pressure
    %
    %   Outputs
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      t_dry_bulb = ricemath_psychro_call('t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32', volume, hum_ratio, pressure);
    end
