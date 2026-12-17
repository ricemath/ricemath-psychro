function standard_atm_temperature = standard_atm_temperature_si(altitude)
    % STANDARD_ATM_TEMPERATURE_SI  Temperature of the standard atmosphere at an altitude.
    %
    %   standard_atm_temperature = ricemath.psychro.standard_atm_temperature_si(altitude)
    %
    %   Inputs
    %     altitude [m]: Altitude above sea level
    %
    %   Outputs
    %     standard_atm_temperature [degC]: Temperature of the standard atmosphere at the altitude
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      standard_atm_temperature = ricemath_psychro_call('standard_atm_temperature_si', altitude);
    end
