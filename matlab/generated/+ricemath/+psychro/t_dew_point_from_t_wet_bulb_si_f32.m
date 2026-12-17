function t_dew_point = t_dew_point_from_t_wet_bulb_si_f32(t_dry_bulb, t_wet_bulb, pressure)
    % T_DEW_POINT_FROM_T_WET_BULB_SI_F32  Dew-point temperature from dry-bulb and wet-bulb temper...
    %
    %   t_dew_point = ricemath.psychro.t_dew_point_from_t_wet_bulb_si_f32(t_dry_bulb, t_wet_bulb,...
    %
    %   Inputs
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     t_wet_bulb [degC]: Wet-bulb temperature
    %     pressure [Pa]: Total (atmospheric) pressure
    %
    %   Outputs
    %     t_dew_point [degC]: Dew-point temperature
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      t_dew_point = ricemath_psychro_call('t_dew_point_from_t_wet_bulb_si_f32', t_dry_bulb, t_wet_bulb, pressure);
    end
