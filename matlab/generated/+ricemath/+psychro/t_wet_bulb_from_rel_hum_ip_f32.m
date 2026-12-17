function t_wet_bulb = t_wet_bulb_from_rel_hum_ip_f32(t_dry_bulb, rel_hum, pressure)
    % T_WET_BULB_FROM_REL_HUM_IP_F32  Wet-bulb temperature from dry-bulb temperature, relative hu...
    %
    %   t_wet_bulb = ricemath.psychro.t_wet_bulb_from_rel_hum_ip_f32(t_dry_bulb, rel_hum, pressure)
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     rel_hum [1]: Relative humidity, fraction
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     t_wet_bulb [degF]: Wet-bulb temperature
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      t_wet_bulb = ricemath_psychro_call('t_wet_bulb_from_rel_hum_ip_f32', t_dry_bulb, rel_hum, pressure);
    end
