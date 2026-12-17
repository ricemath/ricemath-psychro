function t_dew_point = t_dew_point_from_hum_ratio_ip_f32(t_dry_bulb, hum_ratio, pressure)
    % T_DEW_POINT_FROM_HUM_RATIO_IP_F32  Dew-point temperature from dry-bulb temperature, humidit...
    %
    %   t_dew_point = ricemath.psychro.t_dew_point_from_hum_ratio_ip_f32(t_dry_bulb, hum_ratio, p...
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     t_dew_point [degF]: Dew-point temperature
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      t_dew_point = ricemath_psychro_call('t_dew_point_from_hum_ratio_ip_f32', t_dry_bulb, hum_ratio, pressure);
    end
