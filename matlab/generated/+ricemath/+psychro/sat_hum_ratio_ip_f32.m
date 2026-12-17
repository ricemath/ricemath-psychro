function sat_hum_ratio = sat_hum_ratio_ip_f32(t_dry_bulb, pressure)
    % SAT_HUM_RATIO_IP_F32  Humidity ratio of saturated air from dry-bulb temperature and pressure.
    %
    %   sat_hum_ratio = ricemath.psychro.sat_hum_ratio_ip_f32(t_dry_bulb, pressure)
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     sat_hum_ratio [lb/lb]: Humidity ratio of saturated air
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      sat_hum_ratio = ricemath_psychro_call('sat_hum_ratio_ip_f32', t_dry_bulb, pressure);
    end
