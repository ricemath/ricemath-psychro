function [specific_hum, err] = specific_hum_from_hum_ratio_si_f32(hum_ratio)
    % SPECIFIC_HUM_FROM_HUM_RATIO_SI_F32  Specific humidity (water per mass of moist air) from hu...
    %
    %   specific_hum = ricemath.psychro.specific_hum_from_hum_ratio_si_f32(hum_ratio)
    %   [specific_hum, err] = ricemath.psychro.specific_hum_from_hum_ratio_si_f32(hum_ratio)
    %
    %   Inputs
    %     hum_ratio [kg/kg]: Humidity ratio, mass of water per mass of dry air
    %
    %   Outputs
    %     specific_hum [kg/kg]: Specific humidity, mass of water per mass of moist air
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [specific_hum, err] = ricemath_psychro_call('specific_hum_from_hum_ratio_si_f32', hum_ratio);
    else
      specific_hum = ricemath_psychro_call('specific_hum_from_hum_ratio_si_f32', hum_ratio);
    end
    end
