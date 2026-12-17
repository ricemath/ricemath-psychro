function [dry_air_volume, err] = dry_air_volume_ip_f32(t_dry_bulb, pressure)
    % DRY_AIR_VOLUME_IP_F32  Specific volume of dry air from dry-bulb temperature and pressure.
    %
    %   dry_air_volume = ricemath.psychro.dry_air_volume_ip_f32(t_dry_bulb, pressure)
    %   [dry_air_volume, err] = ricemath.psychro.dry_air_volume_ip_f32(t_dry_bulb, pressure)
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     dry_air_volume [ft3/lb]: Specific volume of dry air
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [dry_air_volume, err] = ricemath_psychro_call('dry_air_volume_ip_f32', t_dry_bulb, pressure);
    else
      dry_air_volume = ricemath_psychro_call('dry_air_volume_ip_f32', t_dry_bulb, pressure);
    end
    end
