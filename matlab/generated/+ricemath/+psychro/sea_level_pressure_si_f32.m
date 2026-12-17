function [sea_level_pressure, err] = sea_level_pressure_si_f32(station_pressure, altitude, t_dry_bulb)
    % SEA_LEVEL_PRESSURE_SI_F32  Sea-level pressure from station pressure, altitude and dry-bulb ...
    %
    %   sea_level_pressure = ricemath.psychro.sea_level_pressure_si_f32(station_pressure, altitud...
    %   [sea_level_pressure, err] = ricemath.psychro.sea_level_pressure_si_f32(station_pressure, ...
    %
    %   Inputs
    %     station_pressure [Pa]: Observed pressure at the station altitude
    %     altitude [m]: Altitude above sea level
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %
    %   Outputs
    %     sea_level_pressure [Pa]: Pressure reduced to sea level
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [sea_level_pressure, err] = ricemath_psychro_call('sea_level_pressure_si_f32', station_pressure, altitude, t_dry_bulb);
    else
      sea_level_pressure = ricemath_psychro_call('sea_level_pressure_si_f32', station_pressure, altitude, t_dry_bulb);
    end
    end
