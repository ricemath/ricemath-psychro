function [hum_ratio, err] = hum_ratio_from_specific_hum_si_f32(specific_hum)
    % HUM_RATIO_FROM_SPECIFIC_HUM_SI_F32  Humidity ratio from specific humidity.
    %
    %   hum_ratio = ricemath.psychro.hum_ratio_from_specific_hum_si_f32(specific_hum)
    %   [hum_ratio, err] = ricemath.psychro.hum_ratio_from_specific_hum_si_f32(specific_hum)
    %
    %   Inputs
    %     specific_hum [kg/kg]: Specific humidity, mass of water per mass of moist air
    %
    %   Outputs
    %     hum_ratio [kg/kg]: Humidity ratio, mass of water per mass of dry air
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [hum_ratio, err] = ricemath_psychro_call('hum_ratio_from_specific_hum_si_f32', specific_hum);
    else
      hum_ratio = ricemath_psychro_call('hum_ratio_from_specific_hum_si_f32', specific_hum);
    end
    end
