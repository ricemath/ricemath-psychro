function [degree_of_saturation, err] = degree_of_saturation_ip_f32(t_dry_bulb, hum_ratio, pressure)
    % DEGREE_OF_SATURATION_IP_F32  Degree of saturation: humidity ratio over the humidity ratio o...
    %
    %   degree_of_saturation = ricemath.psychro.degree_of_saturation_ip_f32(t_dry_bulb, hum_ratio...
    %   [degree_of_saturation, err] = ricemath.psychro.degree_of_saturation_ip_f32(t_dry_bulb, hu...
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     degree_of_saturation [1]: Degree of saturation, humidity ratio over saturated humidity ...
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [degree_of_saturation, err] = ricemath_psychro_call('degree_of_saturation_ip_f32', t_dry_bulb, hum_ratio, pressure);
    else
      degree_of_saturation = ricemath_psychro_call('degree_of_saturation_ip_f32', t_dry_bulb, hum_ratio, pressure);
    end
    end
