function t_wet_bulb = t_wet_bulb_from_t_dew_point_si(t_dry_bulb, t_dew_point, pressure)
    % T_WET_BULB_FROM_T_DEW_POINT_SI  Wet-bulb temperature from dry-bulb and dew-point temperatur...
    %
    %   t_wet_bulb = ricemath.psychro.t_wet_bulb_from_t_dew_point_si(t_dry_bulb, t_dew_point, pre...
    %
    %   Inputs
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     t_dew_point [degC]: Dew-point temperature
    %     pressure [Pa]: Total (atmospheric) pressure
    %
    %   Outputs
    %     t_wet_bulb [degC]: Wet-bulb temperature
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      t_wet_bulb = ricemath_psychro_call('t_wet_bulb_from_t_dew_point_si', t_dry_bulb, t_dew_point, pressure);
    end
