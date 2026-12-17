function [vap_pres, err] = vap_pres_from_rel_hum_ip_f32(t_dry_bulb, rel_hum)
    % VAP_PRES_FROM_REL_HUM_IP_F32  Partial pressure of water vapour from dry-bulb temperature an...
    %
    %   vap_pres = ricemath.psychro.vap_pres_from_rel_hum_ip_f32(t_dry_bulb, rel_hum)
    %   [vap_pres, err] = ricemath.psychro.vap_pres_from_rel_hum_ip_f32(t_dry_bulb, rel_hum)
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     rel_hum [1]: Relative humidity, fraction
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
      [vap_pres, err] = ricemath_psychro_call('vap_pres_from_rel_hum_ip_f32', t_dry_bulb, rel_hum);
    else
      vap_pres = ricemath_psychro_call('vap_pres_from_rel_hum_ip_f32', t_dry_bulb, rel_hum);
    end
    end
