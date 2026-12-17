function rel_hum = rel_hum_from_t_wet_bulb_si(t_dry_bulb, t_wet_bulb, pressure)
    % REL_HUM_FROM_T_WET_BULB_SI  Relative humidity from dry-bulb and wet-bulb temperatures and p...
    %
    %   rel_hum = ricemath.psychro.rel_hum_from_t_wet_bulb_si(t_dry_bulb, t_wet_bulb, pressure)
    %
    %   Inputs
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     t_wet_bulb [degC]: Wet-bulb temperature
    %     pressure [Pa]: Total (atmospheric) pressure
    %
    %   Outputs
    %     rel_hum [1]: Relative humidity, fraction
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      rel_hum = ricemath_psychro_call('rel_hum_from_t_wet_bulb_si', t_dry_bulb, t_wet_bulb, pressure);
    end
