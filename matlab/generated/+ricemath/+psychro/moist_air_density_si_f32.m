function [moist_air_density, err] = moist_air_density_si_f32(t_dry_bulb, hum_ratio, pressure)
    % MOIST_AIR_DENSITY_SI_F32  Density of moist air: mass of dry air plus water per volume.
    %
    %   moist_air_density = ricemath.psychro.moist_air_density_si_f32(t_dry_bulb, hum_ratio, pres...
    %   [moist_air_density, err] = ricemath.psychro.moist_air_density_si_f32(t_dry_bulb, hum_rati...
    %
    %   Inputs
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     hum_ratio [kg/kg]: Humidity ratio, mass of water per mass of dry air
    %     pressure [Pa]: Total (atmospheric) pressure
    %
    %   Outputs
    %     moist_air_density [kg/m3]: Density of moist air (mass of dry air plus water per volume)
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [moist_air_density, err] = ricemath_psychro_call('moist_air_density_si_f32', t_dry_bulb, hum_ratio, pressure);
    else
      moist_air_density = ricemath_psychro_call('moist_air_density_si_f32', t_dry_bulb, hum_ratio, pressure);
    end
    end
