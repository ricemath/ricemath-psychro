function [standard_atm_pressure, err] = standard_atm_pressure_si(altitude)
    % STANDARD_ATM_PRESSURE_SI  Pressure of the standard atmosphere at an altitude.
    %
    %   standard_atm_pressure = ricemath.psychro.standard_atm_pressure_si(altitude)
    %   [standard_atm_pressure, err] = ricemath.psychro.standard_atm_pressure_si(altitude)
    %
    %   Inputs
    %     altitude [m]: Altitude above sea level
    %
    %   Outputs
    %     standard_atm_pressure [Pa]: Pressure of the standard atmosphere at the altitude
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [standard_atm_pressure, err] = ricemath_psychro_call('standard_atm_pressure_si', altitude);
    else
      standard_atm_pressure = ricemath_psychro_call('standard_atm_pressure_si', altitude);
    end
    end
