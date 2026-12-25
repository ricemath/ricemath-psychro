function [result, err] = station_pressure_ip_f32_u(sea_level_pressure, sea_level_pressure_std_dev, altitude, altitude_std_dev, t_dry_bulb, t_dry_bulb_std_dev)
    % STATION_PRESSURE_IP_F32_U  Station pressure from sea-level pressure, altitude and dry-bulb ...
    %
    %   result = ricemath.psychro.station_pressure_ip_f32_u(sea_level_pressure, sea_level_pressur...
    %   [result, err] = ricemath.psychro.station_pressure_ip_f32_u(sea_level_pressure, sea_level_...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     sea_level_pressure [psi]: Pressure reduced to sea level
    %     sea_level_pressure_std_dev [psi]: Standard deviation of sea_level_pressure
    %     altitude [ft]: Altitude above sea level
    %     altitude_std_dev [ft]: Standard deviation of altitude
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     t_dry_bulb_std_dev [degF]: Standard deviation of t_dry_bulb
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     station_pressure [psi]: Observed pressure at the station altitude
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('station_pressure_ip_f32_u', sea_level_pressure, sea_level_pressure_std_dev, altitude, altitude_std_dev, t_dry_bulb, t_dry_bulb_std_dev);
    else
      result = ricemath_psychro_call('station_pressure_ip_f32_u', sea_level_pressure, sea_level_pressure_std_dev, altitude, altitude_std_dev, t_dry_bulb, t_dry_bulb_std_dev);
    end
    end
