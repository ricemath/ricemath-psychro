function dry_air_volume = dry_air_volume_si_f32(t_dry_bulb, pressure)
    % DRY_AIR_VOLUME_SI_F32  Specific volume of dry air from dry-bulb temperature and pressure.
    %
    %   dry_air_volume = ricemath.psychro.dry_air_volume_si_f32(t_dry_bulb, pressure)
    %
    %   Inputs
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     pressure [Pa]: Total (atmospheric) pressure
    %
    %   Outputs
    %     dry_air_volume [m3/kg]: Specific volume of dry air
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      dry_air_volume = ricemath_psychro_call('dry_air_volume_si_f32', t_dry_bulb, pressure);
    end
