function [sat_vap_pres, err] = sat_vap_pres_ip_f32(t_dry_bulb)
    % SAT_VAP_PRES_IP_F32  Saturation vapour pressure of water over ice or liquid water, from dry...
    %
    %   sat_vap_pres = ricemath.psychro.sat_vap_pres_ip_f32(t_dry_bulb)
    %   [sat_vap_pres, err] = ricemath.psychro.sat_vap_pres_ip_f32(t_dry_bulb)
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %
    %   Outputs
    %     sat_vap_pres [psi]: Saturation vapour pressure
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [sat_vap_pres, err] = ricemath_psychro_call('sat_vap_pres_ip_f32', t_dry_bulb);
    else
      sat_vap_pres = ricemath_psychro_call('sat_vap_pres_ip_f32', t_dry_bulb);
    end
    end
