function t_wet_bulb = t_wet_bulb_from_hum_ratio_ip(t_dry_bulb, hum_ratio, pressure)
    % T_WET_BULB_FROM_HUM_RATIO_IP  Wet-bulb temperature from dry-bulb temperature, humidity rati...
    %
    %   t_wet_bulb = ricemath.psychro.t_wet_bulb_from_hum_ratio_ip(t_dry_bulb, hum_ratio, pressure)
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     t_wet_bulb [degF]: Wet-bulb temperature
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      t_wet_bulb = ricemath_psychro_call('t_wet_bulb_from_hum_ratio_ip', t_dry_bulb, hum_ratio, pressure);
    end
