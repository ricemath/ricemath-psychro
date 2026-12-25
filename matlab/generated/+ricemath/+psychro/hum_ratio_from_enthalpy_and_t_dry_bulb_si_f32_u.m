function [result, err] = hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32_u(enthalpy, enthalpy_std_dev, t_dry_bulb, t_dry_bulb_std_dev)
    % HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB_SI_F32_U  Humidity ratio from moist-air enthalpy and...
    %
    %   result = ricemath.psychro.hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32_u(enthalpy, entha...
    %   [result, err] = ricemath.psychro.hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32_u(enthalpy...
    %
    %   Inputs (a value and its standard deviation, in the unit of the value)
    %     enthalpy [J/kg]: Enthalpy of moist air per mass of dry air
    %     enthalpy_std_dev [J/kg]: Standard deviation of enthalpy
    %     t_dry_bulb [degC]: Dry-bulb temperature
    %     t_dry_bulb_std_dev [degC]: Standard deviation of t_dry_bulb
    %
    %   Outputs
    %     result: struct with the fields value, std_dev and note
    %     hum_ratio [kg/kg]: Humidity ratio, mass of water per mass of dry air
    %     note: 0, or kind + 256 * (input position + 1); 1 near_limit, 2 unavailable
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: the C status of the call, as for the plain function, and also
    %   ricemath:psychro:bad_std_dev and ricemath:psychro:unavailable. With two outputs
    %   the call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32_u', enthalpy, enthalpy_std_dev, t_dry_bulb, t_dry_bulb_std_dev);
    else
      result = ricemath_psychro_call('hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32_u', enthalpy, enthalpy_std_dev, t_dry_bulb, t_dry_bulb_std_dev);
    end
    end
