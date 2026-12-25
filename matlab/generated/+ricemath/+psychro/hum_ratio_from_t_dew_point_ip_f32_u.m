function [result, err] = hum_ratio_from_t_dew_point_ip_f32_u(t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev)
    % HUM_RATIO_FROM_T_DEW_POINT_IP_F32_U  Humidity ratio from dew-point temperature and pressure...
    %
    %   result = ricemath.psychro.hum_ratio_from_t_dew_point_ip_f32_u(t_dew_point, t_dew_point_st...
    %   [result, err] = ricemath.psychro.hum_ratio_from_t_dew_point_ip_f32_u(t_dew_point, t_dew_p...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     t_dew_point [degF]: Dew-point temperature
    %     t_dew_point_std_dev [degF]: Standard deviation of t_dew_point
    %     pressure [psi]: Total (atmospheric) pressure
    %     pressure_std_dev [psi]: Standard deviation of pressure
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('hum_ratio_from_t_dew_point_ip_f32_u', t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev);
    else
      result = ricemath_psychro_call('hum_ratio_from_t_dew_point_ip_f32_u', t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev);
    end
    end
