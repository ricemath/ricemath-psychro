function [vapor_pressure_deficit, err] = vapor_pressure_deficit_si_f32(t_dry_bulb, hum_ratio, pressure)
    % VAPOR_PRESSURE_DEFICIT_SI_F32  Vapour pressure deficit: saturation pressure minus actual va...
    %
    %   vapor_pressure_deficit = ricemath.psychro.vapor_pressure_deficit_si_f32(t_dry_bulb, hum_r...
    %   [vapor_pressure_deficit, err] = ricemath.psychro.vapor_pressure_deficit_si_f32(t_dry_bulb...
    %
    %   Inputs
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     hum_ratio [kg/kg]: Humidity ratio, mass of water per mass of dry air
    %     pressure [Pa]: Total (atmospheric) pressure
    %
    %   Outputs
    %     vapor_pressure_deficit [Pa]: Vapour pressure deficit
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [vapor_pressure_deficit, err] = ricemath_psychro_call('vapor_pressure_deficit_si_f32', t_dry_bulb, hum_ratio, pressure);
    else
      vapor_pressure_deficit = ricemath_psychro_call('vapor_pressure_deficit_si_f32', t_dry_bulb, hum_ratio, pressure);
    end
    end
