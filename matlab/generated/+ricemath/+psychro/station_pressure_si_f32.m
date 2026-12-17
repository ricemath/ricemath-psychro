function station_pressure = station_pressure_si_f32(sea_level_pressure, altitude, t_dry_bulb)
    % STATION_PRESSURE_SI_F32  Station pressure from sea-level pressure, altitude and dry-bulb te...
    %
    %   station_pressure = ricemath.psychro.station_pressure_si_f32(sea_level_pressure, altitude,...
    %
    %   Inputs
    %     sea_level_pressure [Pa]: Pressure reduced to sea level
    %     altitude [m]: Altitude above sea level
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %
    %   Outputs
    %     station_pressure [Pa]: Observed pressure at the station altitude
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      station_pressure = ricemath_psychro_call('station_pressure_si_f32', sea_level_pressure, altitude, t_dry_bulb);
    end
