function [result, err] = standard_atm_temperature_ip_f32_u(altitude, altitude_std_dev)
    % STANDARD_ATM_TEMPERATURE_IP_F32_U  Temperature of the standard atmosphere at an altitude., ...
    %
    %   result = ricemath.psychro.standard_atm_temperature_ip_f32_u(altitude, altitude_std_dev)
    %   [result, err] = ricemath.psychro.standard_atm_temperature_ip_f32_u(altitude, altitude_std...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     altitude [ft]: Altitude above sea level
    %     altitude_std_dev [ft]: Standard deviation of altitude
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     standard_atm_temperature [degF]: Temperature of the standard atmosphere at the altitude
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('standard_atm_temperature_ip_f32_u', altitude, altitude_std_dev);
    else
      result = ricemath_psychro_call('standard_atm_temperature_ip_f32_u', altitude, altitude_std_dev);
    end
    end
