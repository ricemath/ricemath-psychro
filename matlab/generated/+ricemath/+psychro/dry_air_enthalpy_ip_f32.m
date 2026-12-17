function dry_air_enthalpy = dry_air_enthalpy_ip_f32(t_dry_bulb)
    % DRY_AIR_ENTHALPY_IP_F32  Enthalpy of dry air from dry-bulb temperature.
    %
    %   dry_air_enthalpy = ricemath.psychro.dry_air_enthalpy_ip_f32(t_dry_bulb)
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %
    %   Outputs
    %     dry_air_enthalpy [Btu/lb]: Enthalpy of dry air
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      dry_air_enthalpy = ricemath_psychro_call('dry_air_enthalpy_ip_f32', t_dry_bulb);
    end
