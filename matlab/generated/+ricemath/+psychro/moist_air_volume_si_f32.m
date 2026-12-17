function moist_air_volume = moist_air_volume_si_f32(t_dry_bulb, hum_ratio, pressure)
    % MOIST_AIR_VOLUME_SI_F32  Specific volume of moist air per mass of dry air.
    %
    %   moist_air_volume = ricemath.psychro.moist_air_volume_si_f32(t_dry_bulb, hum_ratio, pressure)
    %
    %   Inputs
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     hum_ratio [kg/kg]: Humidity ratio, mass of water per mass of dry air
    %     pressure [Pa]: Total (atmospheric) pressure
    %
    %   Outputs
    %     moist_air_volume [m3/kg]: Specific volume of moist air per mass of dry air
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      moist_air_volume = ricemath_psychro_call('moist_air_volume_si_f32', t_dry_bulb, hum_ratio, pressure);
    end
