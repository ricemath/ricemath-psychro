function [result, err] = moist_air_density_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)
    % MOIST_AIR_DENSITY_SI_F32_U  Density of moist air: mass of dry air plus water per volume., w...
    %
    %   result = ricemath.psychro.moist_air_density_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_...
    %   [result, err] = ricemath.psychro.moist_air_density_si_f32_u(t_dry_bulb, t_dry_bulb_std_de...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     t_dry_bulb_std_dev [degC]: Standard deviation of t_dry_bulb
    %     hum_ratio [kg/kg]: Humidity ratio, mass of water per mass of dry air
    %     hum_ratio_std_dev [kg/kg]: Standard deviation of hum_ratio
    %     pressure [Pa]: Total (atmospheric) pressure
    %     pressure_std_dev [Pa]: Standard deviation of pressure
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     moist_air_density [kg/m3]: Density of moist air (mass of dry air plus water per volume)
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('moist_air_density_si_f32_u', t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev);
    else
      result = ricemath_psychro_call('moist_air_density_si_f32_u', t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev);
    end
    end
