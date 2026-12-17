function sea_level_pressure = sea_level_pressure_ip_f32(station_pressure, altitude, t_dry_bulb)
    % SEA_LEVEL_PRESSURE_IP_F32  Sea-level pressure from station pressure, altitude and dry-bulb ...
    %
    %   sea_level_pressure = ricemath.psychro.sea_level_pressure_ip_f32(station_pressure, altitud...
    %
    %   Inputs
    %     station_pressure [psi]: Observed pressure at the station altitude
    %     altitude [ft]: Altitude above sea level
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %
    %   Outputs
    %     sea_level_pressure [psi]: Pressure reduced to sea level
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      sea_level_pressure = ricemath_psychro_call('sea_level_pressure_ip_f32', station_pressure, altitude, t_dry_bulb);
    end
