function [result, err] = t_dew_point_from_rel_hum_si_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev)
    % T_DEW_POINT_FROM_REL_HUM_SI_U  Dew-point temperature from dry-bulb temperature and relative...
    %
    %   result = ricemath.psychro.t_dew_point_from_rel_hum_si_u(t_dry_bulb, t_dry_bulb_std_dev, r...
    %   [result, err] = ricemath.psychro.t_dew_point_from_rel_hum_si_u(t_dry_bulb, t_dry_bulb_std...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     t_dry_bulb_std_dev [degC]: Standard deviation of t_dry_bulb
    %     rel_hum [1]: Relative humidity, fraction
    %     rel_hum_std_dev [1]: Standard deviation of rel_hum
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     t_dew_point [degC]: Dew-point temperature
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('t_dew_point_from_rel_hum_si_u', t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev);
    else
      result = ricemath_psychro_call('t_dew_point_from_rel_hum_si_u', t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev);
    end
    end
