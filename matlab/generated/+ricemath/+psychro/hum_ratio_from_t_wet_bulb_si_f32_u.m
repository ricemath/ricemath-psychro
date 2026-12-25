function [result, err] = hum_ratio_from_t_wet_bulb_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev)
    % HUM_RATIO_FROM_T_WET_BULB_SI_F32_U  Humidity ratio from dry-bulb and wet-bulb temperatures ...
    %
    %   result = ricemath.psychro.hum_ratio_from_t_wet_bulb_si_f32_u(t_dry_bulb, t_dry_bulb_std_d...
    %   [result, err] = ricemath.psychro.hum_ratio_from_t_wet_bulb_si_f32_u(t_dry_bulb, t_dry_bul...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     t_dry_bulb_std_dev [degC]: Standard deviation of t_dry_bulb
    %     t_wet_bulb [degC]: Wet-bulb temperature
    %     t_wet_bulb_std_dev [degC]: Standard deviation of t_wet_bulb
    %     pressure [Pa]: Total (atmospheric) pressure
    %     pressure_std_dev [Pa]: Standard deviation of pressure
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     hum_ratio [kg/kg]: Humidity ratio, mass of water per mass of dry air
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('hum_ratio_from_t_wet_bulb_si_f32_u', t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev);
    else
      result = ricemath_psychro_call('hum_ratio_from_t_wet_bulb_si_f32_u', t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev);
    end
    end
