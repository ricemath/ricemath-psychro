function dry_air_density = dry_air_density_ip_f32(t_dry_bulb, pressure)
    % DRY_AIR_DENSITY_IP_F32  Density of dry air from dry-bulb temperature and pressure.
    %
    %   dry_air_density = ricemath.psychro.dry_air_density_ip_f32(t_dry_bulb, pressure)
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     dry_air_density [lb/ft3]: Density of dry air
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      dry_air_density = ricemath_psychro_call('dry_air_density_ip_f32', t_dry_bulb, pressure);
    end
