function [hum_ratio, err] = hum_ratio_from_t_wet_bulb_ip_f32(t_dry_bulb, t_wet_bulb, pressure)
    % HUM_RATIO_FROM_T_WET_BULB_IP_F32  Humidity ratio from dry-bulb and wet-bulb temperatures an...
    %
    %   hum_ratio = ricemath.psychro.hum_ratio_from_t_wet_bulb_ip_f32(t_dry_bulb, t_wet_bulb, pre...
    %   [hum_ratio, err] = ricemath.psychro.hum_ratio_from_t_wet_bulb_ip_f32(t_dry_bulb, t_wet_bu...
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     t_wet_bulb [degF]: Wet-bulb temperature
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [hum_ratio, err] = ricemath_psychro_call('hum_ratio_from_t_wet_bulb_ip_f32', t_dry_bulb, t_wet_bulb, pressure);
    else
      hum_ratio = ricemath_psychro_call('hum_ratio_from_t_wet_bulb_ip_f32', t_dry_bulb, t_wet_bulb, pressure);
    end
    end
