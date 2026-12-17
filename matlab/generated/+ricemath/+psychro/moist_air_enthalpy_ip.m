function [moist_air_enthalpy, err] = moist_air_enthalpy_ip(t_dry_bulb, hum_ratio)
    % MOIST_AIR_ENTHALPY_IP  Enthalpy of moist air per mass of dry air.
    %
    %   moist_air_enthalpy = ricemath.psychro.moist_air_enthalpy_ip(t_dry_bulb, hum_ratio)
    %   [moist_air_enthalpy, err] = ricemath.psychro.moist_air_enthalpy_ip(t_dry_bulb, hum_ratio)
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %
    %   Outputs
    %     moist_air_enthalpy [Btu/lb]: Enthalpy of moist air per mass of dry air
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [moist_air_enthalpy, err] = ricemath_psychro_call('moist_air_enthalpy_ip', t_dry_bulb, hum_ratio);
    else
      moist_air_enthalpy = ricemath_psychro_call('moist_air_enthalpy_ip', t_dry_bulb, hum_ratio);
    end
    end
