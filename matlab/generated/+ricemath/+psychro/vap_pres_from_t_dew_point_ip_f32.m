function [vap_pres, err] = vap_pres_from_t_dew_point_ip_f32(t_dew_point)
    % VAP_PRES_FROM_T_DEW_POINT_IP_F32  Vapour pressure from dew-point temperature (the saturatio...
    %
    %   vap_pres = ricemath.psychro.vap_pres_from_t_dew_point_ip_f32(t_dew_point)
    %   [vap_pres, err] = ricemath.psychro.vap_pres_from_t_dew_point_ip_f32(t_dew_point)
    %
    %   Inputs
    %     t_dew_point [degF]: Dew-point temperature
    %
    %   Outputs
    %     vap_pres [psi]: Partial pressure of water vapour in moist air
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [vap_pres, err] = ricemath_psychro_call('vap_pres_from_t_dew_point_ip_f32', t_dew_point);
    else
      vap_pres = ricemath_psychro_call('vap_pres_from_t_dew_point_ip_f32', t_dew_point);
    end
    end
