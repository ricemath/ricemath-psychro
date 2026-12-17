function moist_air_density = moist_air_density_ip(t_dry_bulb, hum_ratio, pressure)
    % MOIST_AIR_DENSITY_IP  Density of moist air: mass of dry air plus water per volume.
    %
    %   moist_air_density = ricemath.psychro.moist_air_density_ip(t_dry_bulb, hum_ratio, pressure)
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     moist_air_density [lb/ft3]: Density of moist air (mass of dry air plus water per volume)
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      moist_air_density = ricemath_psychro_call('moist_air_density_ip', t_dry_bulb, hum_ratio, pressure);
    end
