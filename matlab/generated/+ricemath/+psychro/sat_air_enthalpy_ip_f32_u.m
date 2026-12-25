function [result, err] = sat_air_enthalpy_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev)
    % SAT_AIR_ENTHALPY_IP_F32_U  Enthalpy of saturated air from dry-bulb temperature and pressure...
    %
    %   result = ricemath.psychro.sat_air_enthalpy_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, press...
    %   [result, err] = ricemath.psychro.sat_air_enthalpy_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     t_dry_bulb_std_dev [degF]: Standard deviation of t_dry_bulb
    %     pressure [psi]: Total (atmospheric) pressure
    %     pressure_std_dev [psi]: Standard deviation of pressure
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     sat_air_enthalpy [Btu/lb]: Enthalpy of saturated air per mass of dry air
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('sat_air_enthalpy_ip_f32_u', t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev);
    else
      result = ricemath_psychro_call('sat_air_enthalpy_ip_f32_u', t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev);
    end
    end
