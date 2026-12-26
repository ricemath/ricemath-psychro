function [result, err] = coil_loads_u(m, m_std_dev, t_in, t_in_std_dev, w_in, w_in_std_dev, t_out, t_out_std_dev, w_out, w_out_std_dev, t_condensate, t_condensate_std_dev)
    % COIL_LOADS_U  coil_loads_si_u with a standard deviation for each input
    %
    %   result = ricemath.psychro.coil_loads_u(m, m_std_dev, t_in, t_in_std_dev, w_in, w_in_std_dev, t_out, t_out_std_dev, w_out, w_out_std_dev, t_condensate, t_condensate_std_dev)
    %   [result, err] = ricemath.psychro.coil_loads_u(m, m_std_dev, t_in, t_in_std_dev, w_in, w_in_std_dev, t_out, t_out_std_dev, w_out, w_out_std_dev, t_condensate, t_condensate_std_dev)
    %
    %   Each measured input is two arguments: the value and NAME_std_dev. The inputs are
    %   independent.
    %   result is a struct. Each output has the fields OUTPUT_value, OUTPUT_std_dev and
    %   OUTPUT_note.
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:bad_std_dev for a negative or non-finite standard deviation,
    %   and the kinds of the plain functions. With two outputs the call never throws for a C
    %   status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('coil_loads_u', m, m_std_dev, t_in, t_in_std_dev, w_in, w_in_std_dev, t_out, t_out_std_dev, w_out, w_out_std_dev, t_condensate, t_condensate_std_dev);
    else
      result = ricemath_psychro_call('coil_loads_u', m, m_std_dev, t_in, t_in_std_dev, w_in, w_in_std_dev, t_out, t_out_std_dev, w_out, w_out_std_dev, t_condensate, t_condensate_std_dev);
    end
    end
