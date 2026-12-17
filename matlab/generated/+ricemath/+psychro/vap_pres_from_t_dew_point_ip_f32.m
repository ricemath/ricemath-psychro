function vap_pres = vap_pres_from_t_dew_point_ip_f32(t_dew_point)
    % VAP_PRES_FROM_T_DEW_POINT_IP_F32  Vapour pressure from dew-point temperature (the saturatio...
    %
    %   vap_pres = ricemath.psychro.vap_pres_from_t_dew_point_ip_f32(t_dew_point)
    %
    %   Inputs
    %     t_dew_point [degF]: Dew-point temperature
    %
    %   Outputs
    %     vap_pres [psi]: Partial pressure of water vapour in moist air
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      vap_pres = ricemath_psychro_call('vap_pres_from_t_dew_point_ip_f32', t_dew_point);
    end
