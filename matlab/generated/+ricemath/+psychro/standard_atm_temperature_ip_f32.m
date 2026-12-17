function [standard_atm_temperature, err] = standard_atm_temperature_ip_f32(altitude)
    % STANDARD_ATM_TEMPERATURE_IP_F32  Temperature of the standard atmosphere at an altitude.
    %
    %   standard_atm_temperature = ricemath.psychro.standard_atm_temperature_ip_f32(altitude)
    %   [standard_atm_temperature, err] = ricemath.psychro.standard_atm_temperature_ip_f32(altitude)
    %
    %   Inputs
    %     altitude [ft]: Altitude above sea level
    %
    %   Outputs
    %     standard_atm_temperature [degF]: Temperature of the standard atmosphere at the altitude
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [standard_atm_temperature, err] = ricemath_psychro_call('standard_atm_temperature_ip_f32', altitude);
    else
      standard_atm_temperature = ricemath_psychro_call('standard_atm_temperature_ip_f32', altitude);
    end
    end
