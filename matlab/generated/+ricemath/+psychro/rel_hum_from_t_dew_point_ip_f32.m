function [rel_hum, err] = rel_hum_from_t_dew_point_ip_f32(t_dry_bulb, t_dew_point)
    % REL_HUM_FROM_T_DEW_POINT_IP_F32  Relative humidity from dry-bulb and dew-point temperatures.
    %
    %   rel_hum = ricemath.psychro.rel_hum_from_t_dew_point_ip_f32(t_dry_bulb, t_dew_point)
    %   [rel_hum, err] = ricemath.psychro.rel_hum_from_t_dew_point_ip_f32(t_dry_bulb, t_dew_point)
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     t_dew_point [degF]: Dew-point temperature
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
      [rel_hum, err] = ricemath_psychro_call('rel_hum_from_t_dew_point_ip_f32', t_dry_bulb, t_dew_point);
    else
      rel_hum = ricemath_psychro_call('rel_hum_from_t_dew_point_ip_f32', t_dry_bulb, t_dew_point);
    end
    end
