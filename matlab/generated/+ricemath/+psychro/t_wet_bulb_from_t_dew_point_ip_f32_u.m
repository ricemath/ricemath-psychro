function [result, err] = t_wet_bulb_from_t_dew_point_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev)
    % T_WET_BULB_FROM_T_DEW_POINT_IP_F32_U  Wet-bulb temperature from dry-bulb and dew-point temp...
    %
    %   result = ricemath.psychro.t_wet_bulb_from_t_dew_point_ip_f32_u(t_dry_bulb, t_dry_bulb_std...
    %   [result, err] = ricemath.psychro.t_wet_bulb_from_t_dew_point_ip_f32_u(t_dry_bulb, t_dry_b...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     t_dry_bulb_std_dev [degF]: Standard deviation of t_dry_bulb
    %     t_dew_point [degF]: Dew-point temperature
    %     t_dew_point_std_dev [degF]: Standard deviation of t_dew_point
    %     pressure [psi]: Total (atmospheric) pressure
    %     pressure_std_dev [psi]: Standard deviation of pressure
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     t_wet_bulb [degF]: Wet-bulb temperature
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('t_wet_bulb_from_t_dew_point_ip_f32_u', t_dry_bulb, t_dry_bulb_std_dev, t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev);
    else
      result = ricemath_psychro_call('t_wet_bulb_from_t_dew_point_ip_f32_u', t_dry_bulb, t_dry_bulb_std_dev, t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev);
    end
    end
