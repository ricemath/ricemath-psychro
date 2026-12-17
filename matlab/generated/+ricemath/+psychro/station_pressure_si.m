function station_pressure = station_pressure_si(sea_level_pressure, altitude, t_dry_bulb)
    % STATION_PRESSURE_SI  Station pressure from sea-level pressure, altitude and dry-bulb temper...
    %
    %   station_pressure = ricemath.psychro.station_pressure_si(sea_level_pressure, altitude, t_d...
    %
    %   Inputs
    %     sea_level_pressure [Pa]: Pressure reduced to sea level
    %     altitude [m]: Altitude above sea level
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %
    %   Outputs
    %     station_pressure [Pa]: Observed pressure at the station altitude
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      station_pressure = ricemath_psychro_call('station_pressure_si', sea_level_pressure, altitude, t_dry_bulb);
    end
