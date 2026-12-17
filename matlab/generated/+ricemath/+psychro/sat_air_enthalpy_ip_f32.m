function [sat_air_enthalpy, err] = sat_air_enthalpy_ip_f32(t_dry_bulb, pressure)
    % SAT_AIR_ENTHALPY_IP_F32  Enthalpy of saturated air from dry-bulb temperature and pressure.
    %
    %   sat_air_enthalpy = ricemath.psychro.sat_air_enthalpy_ip_f32(t_dry_bulb, pressure)
    %   [sat_air_enthalpy, err] = ricemath.psychro.sat_air_enthalpy_ip_f32(t_dry_bulb, pressure)
    %
    %   Inputs
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     pressure [psi]: Total (atmospheric) pressure
    %
    %   Outputs
    %     sat_air_enthalpy [Btu/lb]: Enthalpy of saturated air per mass of dry air
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [sat_air_enthalpy, err] = ricemath_psychro_call('sat_air_enthalpy_ip_f32', t_dry_bulb, pressure);
    else
      sat_air_enthalpy = ricemath_psychro_call('sat_air_enthalpy_ip_f32', t_dry_bulb, pressure);
    end
    end
