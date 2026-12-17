function rel_hum = rel_hum_from_t_wet_bulb_ip(t_dry_bulb, t_wet_bulb, pressure)
    % REL_HUM_FROM_T_WET_BULB_IP  Relative humidity from dry-bulb and wet-bulb temperatures and p...
    %
    %   rel_hum = ricemath.psychro.rel_hum_from_t_wet_bulb_ip(t_dry_bulb, t_wet_bulb, pressure)
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     t_wet_bulb [degF]: Wet-bulb temperature
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     rel_hum [1]: Relative humidity, fraction
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      rel_hum = ricemath_psychro_call('rel_hum_from_t_wet_bulb_ip', t_dry_bulb, t_wet_bulb, pressure);
    end
