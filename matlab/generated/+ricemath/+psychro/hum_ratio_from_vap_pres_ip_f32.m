function hum_ratio = hum_ratio_from_vap_pres_ip_f32(vap_pres, pressure)
    % HUM_RATIO_FROM_VAP_PRES_IP_F32  Humidity ratio from vapour pressure and total pressure.
    %
    %   hum_ratio = ricemath.psychro.hum_ratio_from_vap_pres_ip_f32(vap_pres, pressure)
    %
    %   Inputs
    %     vap_pres [psi]: Partial pressure of water vapour in moist air
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      hum_ratio = ricemath_psychro_call('hum_ratio_from_vap_pres_ip_f32', vap_pres, pressure);
    end
