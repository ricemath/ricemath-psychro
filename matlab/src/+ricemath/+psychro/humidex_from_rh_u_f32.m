function [result, err] = humidex_from_rh_u_f32(t_c, t_c_std_dev, rel_hum, rel_hum_std_dev, fit_uncertainty)
    % HUMIDEX_FROM_RH_U_F32  humidex_from_rh_u_f32 with a standard deviation for each input
    %
    %   result = ricemath.psychro.humidex_from_rh_u_f32(t_c, t_c_std_dev, rel_hum, rel_hum_std_dev, fit_uncertainty)
    %   [result, err] = ricemath.psychro.humidex_from_rh_u_f32(t_c, t_c_std_dev, rel_hum, rel_hum_std_dev, fit_uncertainty)
    %
    %   Each measured input is two arguments: the value and NAME_std_dev. The inputs are
    %   independent. fit_uncertainty is in the unit of the result.
    %   result is a struct. Each output has the fields OUTPUT_value, OUTPUT_std_dev and
    %   OUTPUT_note.
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:bad_std_dev for a negative or non-finite standard deviation,
    %   and the kinds of the plain functions. With two outputs the call never throws for a C
    %   status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('humidex_from_rh_u_f32', t_c, t_c_std_dev, rel_hum, rel_hum_std_dev, fit_uncertainty);
    else
      result = ricemath_psychro_call('humidex_from_rh_u_f32', t_c, t_c_std_dev, rel_hum, rel_hum_std_dev, fit_uncertainty);
    end
    end
