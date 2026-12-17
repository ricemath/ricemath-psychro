function moist_air_enthalpy = moist_air_enthalpy_ip_f32(t_dry_bulb, hum_ratio)
    % MOIST_AIR_ENTHALPY_IP_F32  Enthalpy of moist air per mass of dry air.
    %
    %   moist_air_enthalpy = ricemath.psychro.moist_air_enthalpy_ip_f32(t_dry_bulb, hum_ratio)
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %
    %   Outputs
    %     moist_air_enthalpy [Btu/lb]: Enthalpy of moist air per mass of dry air
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      moist_air_enthalpy = ricemath_psychro_call('moist_air_enthalpy_ip_f32', t_dry_bulb, hum_ratio);
    end
