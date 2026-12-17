function hum_ratio = hum_ratio_from_specific_hum_ip_f32(specific_hum)
    % HUM_RATIO_FROM_SPECIFIC_HUM_IP_F32  Humidity ratio from specific humidity.
    %
    %   hum_ratio = ricemath.psychro.hum_ratio_from_specific_hum_ip_f32(specific_hum)
    %
    %   Inputs
    %     specific_hum [lb/lb]: Specific humidity, mass of water per mass of moist air
    %
    %   Outputs
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      hum_ratio = ricemath_psychro_call('hum_ratio_from_specific_hum_ip_f32', specific_hum);
    end
