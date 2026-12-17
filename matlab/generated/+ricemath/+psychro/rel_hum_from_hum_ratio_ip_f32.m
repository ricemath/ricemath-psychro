function [rel_hum, err] = rel_hum_from_hum_ratio_ip_f32(t_dry_bulb, hum_ratio, pressure)
    % REL_HUM_FROM_HUM_RATIO_IP_F32  Relative humidity from dry-bulb temperature, humidity ratio ...
    %
    %   rel_hum = ricemath.psychro.rel_hum_from_hum_ratio_ip_f32(t_dry_bulb, hum_ratio, pressure)
    %   [rel_hum, err] = ricemath.psychro.rel_hum_from_hum_ratio_ip_f32(t_dry_bulb, hum_ratio, pr...
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     rel_hum [1]: Relative humidity, fraction
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [rel_hum, err] = ricemath_psychro_call('rel_hum_from_hum_ratio_ip_f32', t_dry_bulb, hum_ratio, pressure);
    else
      rel_hum = ricemath_psychro_call('rel_hum_from_hum_ratio_ip_f32', t_dry_bulb, hum_ratio, pressure);
    end
    end
