function vapor_pressure_deficit = vapor_pressure_deficit_ip_f32(t_dry_bulb, hum_ratio, pressure)
    % VAPOR_PRESSURE_DEFICIT_IP_F32  Vapour pressure deficit: saturation pressure minus actual va...
    %
    %   vapor_pressure_deficit = ricemath.psychro.vapor_pressure_deficit_ip_f32(t_dry_bulb, hum_r...
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     hum_ratio [lb/lb]: Humidity ratio, mass of water per mass of dry air
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     vapor_pressure_deficit [psi]: Vapour pressure deficit
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      vapor_pressure_deficit = ricemath_psychro_call('vapor_pressure_deficit_ip_f32', t_dry_bulb, hum_ratio, pressure);
    end
