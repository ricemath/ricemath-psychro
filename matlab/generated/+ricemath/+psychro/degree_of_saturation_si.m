function degree_of_saturation = degree_of_saturation_si(t_dry_bulb, hum_ratio, pressure)
    % DEGREE_OF_SATURATION_SI  Degree of saturation: humidity ratio over the humidity ratio of sa...
    %
    %   degree_of_saturation = ricemath.psychro.degree_of_saturation_si(t_dry_bulb, hum_ratio, pr...
    %
    %   Inputs
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     hum_ratio [kg/kg]: Humidity ratio, mass of water per mass of dry air
    %     pressure [Pa]: Total (atmospheric) pressure
    %
    %   Outputs
    %     degree_of_saturation [1]: Degree of saturation, humidity ratio over saturated humidity ...
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      degree_of_saturation = ricemath_psychro_call('degree_of_saturation_si', t_dry_bulb, hum_ratio, pressure);
    end
