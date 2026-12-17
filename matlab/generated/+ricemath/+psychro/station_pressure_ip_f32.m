function [station_pressure, err] = station_pressure_ip_f32(sea_level_pressure, altitude, t_dry_bulb)
    % STATION_PRESSURE_IP_F32  Station pressure from sea-level pressure, altitude and dry-bulb te...
    %
    %   station_pressure = ricemath.psychro.station_pressure_ip_f32(sea_level_pressure, altitude,...
    %   [station_pressure, err] = ricemath.psychro.station_pressure_ip_f32(sea_level_pressure, al...
    %
    %   Inputs
    %     sea_level_pressure [psi]: Pressure reduced to sea level
    %     altitude [ft]: Altitude above sea level
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %
    %   Outputs
    %     station_pressure [psi]: Observed pressure at the station altitude
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [station_pressure, err] = ricemath_psychro_call('station_pressure_ip_f32', sea_level_pressure, altitude, t_dry_bulb);
    else
      station_pressure = ricemath_psychro_call('station_pressure_ip_f32', sea_level_pressure, altitude, t_dry_bulb);
    end
    end
