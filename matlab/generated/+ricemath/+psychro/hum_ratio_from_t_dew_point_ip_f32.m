function hum_ratio = hum_ratio_from_t_dew_point_ip_f32(t_dew_point, pressure)
    % HUM_RATIO_FROM_T_DEW_POINT_IP_F32  Humidity ratio from dew-point temperature and pressure.
    %
    %   hum_ratio = ricemath.psychro.hum_ratio_from_t_dew_point_ip_f32(t_dew_point, pressure)
    %
    %   Inputs
    %     t_dew_point [degF]: Dew-point temperature
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      hum_ratio = ricemath_psychro_call('hum_ratio_from_t_dew_point_ip_f32', t_dew_point, pressure);
    end
