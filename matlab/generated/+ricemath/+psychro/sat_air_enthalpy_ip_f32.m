function sat_air_enthalpy = sat_air_enthalpy_ip_f32(t_dry_bulb, pressure)
    % SAT_AIR_ENTHALPY_IP_F32  Enthalpy of saturated air from dry-bulb temperature and pressure.
    %
    %   sat_air_enthalpy = ricemath.psychro.sat_air_enthalpy_ip_f32(t_dry_bulb, pressure)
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
    %   non_finite (the C status of the call, with the detail text).
    %
    %   Copyright (c) 2026 Kevin J. Rice
      sat_air_enthalpy = ricemath_psychro_call('sat_air_enthalpy_ip_f32', t_dry_bulb, pressure);
    end
