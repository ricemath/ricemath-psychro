function [rel_hum, err] = rel_hum_from_t_wet_bulb_ip_f32(t_dry_bulb, t_wet_bulb, pressure)
    % REL_HUM_FROM_T_WET_BULB_IP_F32  Relative humidity from dry-bulb and wet-bulb temperatures a...
    %
    %   rel_hum = ricemath.psychro.rel_hum_from_t_wet_bulb_ip_f32(t_dry_bulb, t_wet_bulb, pressure)
    %   [rel_hum, err] = ricemath.psychro.rel_hum_from_t_wet_bulb_ip_f32(t_dry_bulb, t_wet_bulb, ...
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     t_wet_bulb [degF]: Wet-bulb temperature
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
      [rel_hum, err] = ricemath_psychro_call('rel_hum_from_t_wet_bulb_ip_f32', t_dry_bulb, t_wet_bulb, pressure);
    else
      rel_hum = ricemath_psychro_call('rel_hum_from_t_wet_bulb_ip_f32', t_dry_bulb, t_wet_bulb, pressure);
    end
    end
