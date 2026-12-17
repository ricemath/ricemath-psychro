function rel_hum = rel_hum_from_t_dew_point_si_f32(t_dry_bulb, t_dew_point)
    % REL_HUM_FROM_T_DEW_POINT_SI_F32  Relative humidity from dry-bulb and dew-point temperatures.
    %
    %   rel_hum = ricemath.psychro.rel_hum_from_t_dew_point_si_f32(t_dry_bulb, t_dew_point)
    %
    %   Inputs
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     t_dew_point [degC]: Dew-point temperature
    %
    %   Outputs
    %     rel_hum [1]: Relative humidity, fraction
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      rel_hum = ricemath_psychro_call('rel_hum_from_t_dew_point_si_f32', t_dry_bulb, t_dew_point);
    end
