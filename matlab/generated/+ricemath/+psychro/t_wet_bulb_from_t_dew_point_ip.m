function [t_wet_bulb, err] = t_wet_bulb_from_t_dew_point_ip(t_dry_bulb, t_dew_point, pressure)
    % T_WET_BULB_FROM_T_DEW_POINT_IP  Wet-bulb temperature from dry-bulb and dew-point temperatur...
    %
    %   t_wet_bulb = ricemath.psychro.t_wet_bulb_from_t_dew_point_ip(t_dry_bulb, t_dew_point, pre...
    %   [t_wet_bulb, err] = ricemath.psychro.t_wet_bulb_from_t_dew_point_ip(t_dry_bulb, t_dew_poi...
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     t_dew_point [degF]: Dew-point temperature
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     t_wet_bulb [degF]: Wet-bulb temperature
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [t_wet_bulb, err] = ricemath_psychro_call('t_wet_bulb_from_t_dew_point_ip', t_dry_bulb, t_dew_point, pressure);
    else
      t_wet_bulb = ricemath_psychro_call('t_wet_bulb_from_t_dew_point_ip', t_dry_bulb, t_dew_point, pressure);
    end
    end
