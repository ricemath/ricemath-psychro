function [result, err] = vap_pres_from_t_dew_point_ip_u(t_dew_point, t_dew_point_std_dev)
    % VAP_PRES_FROM_T_DEW_POINT_IP_U  Vapour pressure from dew-point temperature (the saturation ...
    %
    %   result = ricemath.psychro.vap_pres_from_t_dew_point_ip_u(t_dew_point, t_dew_point_std_dev)
    %   [result, err] = ricemath.psychro.vap_pres_from_t_dew_point_ip_u(t_dew_point, t_dew_point_...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     t_dew_point [degF]: Dew-point temperature
    %     t_dew_point_std_dev [degF]: Standard deviation of t_dew_point
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     vap_pres [psi]: Partial pressure of water vapour in moist air
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('vap_pres_from_t_dew_point_ip_u', t_dew_point, t_dew_point_std_dev);
    else
      result = ricemath_psychro_call('vap_pres_from_t_dew_point_ip_u', t_dew_point, t_dew_point_std_dev);
    end
    end
