function [t_dew_point, err] = t_dew_point_from_vap_pres_si_f32(t_dry_bulb, vap_pres)
    % T_DEW_POINT_FROM_VAP_PRES_SI_F32  Dew-point temperature from vapour pressure, by inverting ...
    %
    %   t_dew_point = ricemath.psychro.t_dew_point_from_vap_pres_si_f32(t_dry_bulb, vap_pres)
    %   [t_dew_point, err] = ricemath.psychro.t_dew_point_from_vap_pres_si_f32(t_dry_bulb, vap_pres)
    %
    %   Inputs
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     vap_pres [Pa]: Partial pressure of water vapour in moist air
    %
    %   Outputs
    %     t_dew_point [degC]: Dew-point temperature
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [t_dew_point, err] = ricemath_psychro_call('t_dew_point_from_vap_pres_si_f32', t_dry_bulb, vap_pres);
    else
      t_dew_point = ricemath_psychro_call('t_dew_point_from_vap_pres_si_f32', t_dry_bulb, vap_pres);
    end
    end
