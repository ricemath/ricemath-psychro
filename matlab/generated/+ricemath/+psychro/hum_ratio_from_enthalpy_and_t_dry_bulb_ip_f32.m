function hum_ratio = hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32(enthalpy, t_dry_bulb)
    % HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB_IP_F32  Humidity ratio from moist-air enthalpy and d...
    %
    %   hum_ratio = ricemath.psychro.hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32(enthalpy, t_dr...
    %
    %   Inputs
    %     enthalpy [Btu/lb]: Enthalpy of moist air per mass of dry air
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %
    %   Outputs
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      hum_ratio = ricemath_psychro_call('hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32', enthalpy, t_dry_bulb);
    end
