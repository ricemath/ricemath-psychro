function t_dry_bulb = t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32(enthalpy, hum_ratio)
    % T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO_IP_F32  Dry-bulb temperature from moist-air enthalpy...
    %
    %   t_dry_bulb = ricemath.psychro.t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32(enthalpy, hum...
    %
    %   Inputs
    %     enthalpy [Btu/lb]: Enthalpy of moist air per mass of dry air
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %
    %   Outputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      t_dry_bulb = ricemath_psychro_call('t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32', enthalpy, hum_ratio);
    end
