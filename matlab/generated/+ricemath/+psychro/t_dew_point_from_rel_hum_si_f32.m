function t_dew_point = t_dew_point_from_rel_hum_si_f32(t_dry_bulb, rel_hum)
    % T_DEW_POINT_FROM_REL_HUM_SI_F32  Dew-point temperature from dry-bulb temperature and relati...
    %
    %   t_dew_point = ricemath.psychro.t_dew_point_from_rel_hum_si_f32(t_dry_bulb, rel_hum)
    %
    %   Inputs
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     rel_hum [1]: Relative humidity, fraction
    %
    %   Outputs
    %     t_dew_point [degC]: Dew-point temperature
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      t_dew_point = ricemath_psychro_call('t_dew_point_from_rel_hum_si_f32', t_dry_bulb, rel_hum);
    end
