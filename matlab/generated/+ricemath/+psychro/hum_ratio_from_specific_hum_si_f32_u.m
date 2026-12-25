function [result, err] = hum_ratio_from_specific_hum_si_f32_u(specific_hum, specific_hum_std_dev)
    % HUM_RATIO_FROM_SPECIFIC_HUM_SI_F32_U  Humidity ratio from specific humidity., with uncertainty
    %
    %   result = ricemath.psychro.hum_ratio_from_specific_hum_si_f32_u(specific_hum, specific_hum...
    %   [result, err] = ricemath.psychro.hum_ratio_from_specific_hum_si_f32_u(specific_hum, speci...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     specific_hum [kg/kg]: Specific humidity, mass of water per mass of moist air
    %     specific_hum_std_dev [kg/kg]: Standard deviation of specific_hum
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     hum_ratio [kg/kg]: Humidity ratio, mass of water per mass of dry air
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('hum_ratio_from_specific_hum_si_f32_u', specific_hum, specific_hum_std_dev);
    else
      result = ricemath_psychro_call('hum_ratio_from_specific_hum_si_f32_u', specific_hum, specific_hum_std_dev);
    end
    end
