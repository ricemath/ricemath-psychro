function [result, err] = dry_air_density_ip_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev)
    % DRY_AIR_DENSITY_IP_U  Density of dry air from dry-bulb temperature and pressure., with unce...
    %
    %   result = ricemath.psychro.dry_air_density_ip_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, ...
    %   [result, err] = ricemath.psychro.dry_air_density_ip_u(t_dry_bulb, t_dry_bulb_std_dev, pre...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     t_dry_bulb_std_dev [degF]: Standard deviation of t_dry_bulb
    %     pressure [psi]: Total (atmospheric) pressure
    %     pressure_std_dev [psi]: Standard deviation of pressure
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     dry_air_density [lb/ft3]: Density of dry air
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('dry_air_density_ip_u', t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev);
    else
      result = ricemath_psychro_call('dry_air_density_ip_u', t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev);
    end
    end
