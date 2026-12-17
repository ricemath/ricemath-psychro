function [vap_pres, err] = vap_pres_from_hum_ratio_ip_f32(hum_ratio, pressure)
    % VAP_PRES_FROM_HUM_RATIO_IP_F32  Vapour pressure from humidity ratio and total pressure.
    %
    %   vap_pres = ricemath.psychro.vap_pres_from_hum_ratio_ip_f32(hum_ratio, pressure)
    %   [vap_pres, err] = ricemath.psychro.vap_pres_from_hum_ratio_ip_f32(hum_ratio, pressure)
    %
    %   Inputs
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %     pressure [psi]: Total (atmospheric) pressure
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
      [vap_pres, err] = ricemath_psychro_call('vap_pres_from_hum_ratio_ip_f32', hum_ratio, pressure);
    else
      vap_pres = ricemath_psychro_call('vap_pres_from_hum_ratio_ip_f32', hum_ratio, pressure);
    end
    end
