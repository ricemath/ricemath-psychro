function [t_wet_bulb, err] = t_wet_bulb_from_hum_ratio_si(t_dry_bulb, hum_ratio, pressure)
    % T_WET_BULB_FROM_HUM_RATIO_SI  Wet-bulb temperature from dry-bulb temperature, humidity rati...
    %
    %   t_wet_bulb = ricemath.psychro.t_wet_bulb_from_hum_ratio_si(t_dry_bulb, hum_ratio, pressure)
    %   [t_wet_bulb, err] = ricemath.psychro.t_wet_bulb_from_hum_ratio_si(t_dry_bulb, hum_ratio, ...
    %
    %   Inputs
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     hum_ratio [kg/kg]: Humidity ratio, mass of water per mass of dry air
    %     pressure [Pa]: Total (atmospheric) pressure
    %
    %   Outputs
    %     t_wet_bulb [degC]: Wet-bulb temperature
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [t_wet_bulb, err] = ricemath_psychro_call('t_wet_bulb_from_hum_ratio_si', t_dry_bulb, hum_ratio, pressure);
    else
      t_wet_bulb = ricemath_psychro_call('t_wet_bulb_from_hum_ratio_si', t_dry_bulb, hum_ratio, pressure);
    end
    end
