function [hum_ratio, err] = hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32(enthalpy, t_dry_bulb)
    % HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB_IP_F32  Humidity ratio from moist-air enthalpy and d...
    %
    %   hum_ratio = ricemath.psychro.hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32(enthalpy, t_dr...
    %   [hum_ratio, err] = ricemath.psychro.hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32(enthalp...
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
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [hum_ratio, err] = ricemath_psychro_call('hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32', enthalpy, t_dry_bulb);
    else
      hum_ratio = ricemath_psychro_call('hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32', enthalpy, t_dry_bulb);
    end
    end
