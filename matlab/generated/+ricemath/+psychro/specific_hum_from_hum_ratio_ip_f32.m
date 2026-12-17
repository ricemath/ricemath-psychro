function specific_hum = specific_hum_from_hum_ratio_ip_f32(hum_ratio)
    % SPECIFIC_HUM_FROM_HUM_RATIO_IP_F32  Specific humidity (water per mass of moist air) from hu...
    %
    %   specific_hum = ricemath.psychro.specific_hum_from_hum_ratio_ip_f32(hum_ratio)
    %
    %   Inputs
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %
    %   Outputs
    %     specific_hum [lb/lb]: Specific humidity, mass of water per mass of moist air
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      specific_hum = ricemath_psychro_call('specific_hum_from_hum_ratio_ip_f32', hum_ratio);
    end
