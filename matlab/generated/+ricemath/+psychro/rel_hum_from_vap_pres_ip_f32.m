function rel_hum = rel_hum_from_vap_pres_ip_f32(t_dry_bulb, vap_pres)
    % REL_HUM_FROM_VAP_PRES_IP_F32  Relative humidity from dry-bulb temperature and vapour pressure.
    %
    %   rel_hum = ricemath.psychro.rel_hum_from_vap_pres_ip_f32(t_dry_bulb, vap_pres)
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     vap_pres [psi]: Partial pressure of water vapour in moist air
    %
    %   Outputs
    %     rel_hum [1]: Relative humidity, fraction
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      rel_hum = ricemath_psychro_call('rel_hum_from_vap_pres_ip_f32', t_dry_bulb, vap_pres);
    end
