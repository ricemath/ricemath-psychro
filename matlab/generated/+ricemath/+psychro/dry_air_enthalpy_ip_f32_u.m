function [result, err] = dry_air_enthalpy_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev)
    % DRY_AIR_ENTHALPY_IP_F32_U  Enthalpy of dry air from dry-bulb temperature., with uncertainty
    %
    %   result = ricemath.psychro.dry_air_enthalpy_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev)
    %   [result, err] = ricemath.psychro.dry_air_enthalpy_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev)
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     t_dry_bulb [degF]: Dry-bulb temperature
    %     t_dry_bulb_std_dev [degF]: Standard deviation of t_dry_bulb
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     dry_air_enthalpy [Btu/lb]: Enthalpy of dry air
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('dry_air_enthalpy_ip_f32_u', t_dry_bulb, t_dry_bulb_std_dev);
    else
      result = ricemath_psychro_call('dry_air_enthalpy_ip_f32_u', t_dry_bulb, t_dry_bulb_std_dev);
    end
    end
