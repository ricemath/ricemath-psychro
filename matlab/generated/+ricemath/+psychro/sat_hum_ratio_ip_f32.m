function [sat_hum_ratio, err] = sat_hum_ratio_ip_f32(t_dry_bulb, pressure)
    % SAT_HUM_RATIO_IP_F32  Humidity ratio of saturated air from dry-bulb temperature and pressure.
    %
    %   sat_hum_ratio = ricemath.psychro.sat_hum_ratio_ip_f32(t_dry_bulb, pressure)
    %   [sat_hum_ratio, err] = ricemath.psychro.sat_hum_ratio_ip_f32(t_dry_bulb, pressure)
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
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [sat_hum_ratio, err] = ricemath_psychro_call('sat_hum_ratio_ip_f32', t_dry_bulb, pressure);
    else
      sat_hum_ratio = ricemath_psychro_call('sat_hum_ratio_ip_f32', t_dry_bulb, pressure);
    end
    end
