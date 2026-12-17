function hum_ratio = hum_ratio_from_t_wet_bulb_si(t_dry_bulb, t_wet_bulb, pressure)
    % HUM_RATIO_FROM_T_WET_BULB_SI  Humidity ratio from dry-bulb and wet-bulb temperatures and pr...
    %
    %   hum_ratio = ricemath.psychro.hum_ratio_from_t_wet_bulb_si(t_dry_bulb, t_wet_bulb, pressure)
    %
    %   Inputs
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     t_wet_bulb [degC]: Wet-bulb temperature
    %     pressure [Pa]: Total (atmospheric) pressure
    %
    %   Outputs
    %     hum_ratio [kg/kg]: Humidity ratio, mass of water per mass of dry air
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      hum_ratio = ricemath_psychro_call('hum_ratio_from_t_wet_bulb_si', t_dry_bulb, t_wet_bulb, pressure);
    end
