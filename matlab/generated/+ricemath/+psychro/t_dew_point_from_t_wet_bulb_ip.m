function [t_dew_point, err] = t_dew_point_from_t_wet_bulb_ip(t_dry_bulb, t_wet_bulb, pressure)
    % T_DEW_POINT_FROM_T_WET_BULB_IP  Dew-point temperature from dry-bulb and wet-bulb temperatur...
    %
    %   t_dew_point = ricemath.psychro.t_dew_point_from_t_wet_bulb_ip(t_dry_bulb, t_wet_bulb, pre...
    %   [t_dew_point, err] = ricemath.psychro.t_dew_point_from_t_wet_bulb_ip(t_dry_bulb, t_wet_bu...
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     t_wet_bulb [degF]: Wet-bulb temperature
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     t_dew_point [degF]: Dew-point temperature
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [t_dew_point, err] = ricemath_psychro_call('t_dew_point_from_t_wet_bulb_ip', t_dry_bulb, t_wet_bulb, pressure);
    else
      t_dew_point = ricemath_psychro_call('t_dew_point_from_t_wet_bulb_ip', t_dry_bulb, t_wet_bulb, pressure);
    end
    end
