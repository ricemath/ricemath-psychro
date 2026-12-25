function [result, err] = sat_vap_pres_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev)
    % SAT_VAP_PRES_IP_F32_U  Saturation vapour pressure of water over ice or liquid water, from d...
    %
    %   result = ricemath.psychro.sat_vap_pres_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev)
    %   [result, err] = ricemath.psychro.sat_vap_pres_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev)
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     t_dry_bulb_std_dev [degF]: Standard deviation of t_dry_bulb
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     sat_vap_pres [psi]: Saturation vapour pressure
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('sat_vap_pres_ip_f32_u', t_dry_bulb, t_dry_bulb_std_dev);
    else
      result = ricemath_psychro_call('sat_vap_pres_ip_f32_u', t_dry_bulb, t_dry_bulb_std_dev);
    end
    end
