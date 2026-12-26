function [result, err] = mix_streams_u(m1, m1_std_dev, t1, t1_std_dev, w1, w1_std_dev, m2, m2_std_dev, t2, t2_std_dev, w2, w2_std_dev, pressure)
    % MIX_STREAMS_U  mix_streams_si_u with a standard deviation for each input
    %
    %   result = ricemath.psychro.mix_streams_u(m1, m1_std_dev, t1, t1_std_dev, w1, w1_std_dev, m2, m2_std_dev, t2, t2_std_dev, w2, w2_std_dev, pressure)
    %   [result, err] = ricemath.psychro.mix_streams_u(m1, m1_std_dev, t1, t1_std_dev, w1, w1_std_dev, m2, m2_std_dev, t2, t2_std_dev, w2, w2_std_dev, pressure)
    %
    %   Each measured input is two arguments: the value and NAME_std_dev. The inputs are
    %   independent.
    %   result is a struct. Each output has the fields OUTPUT_value, OUTPUT_std_dev and
    %   OUTPUT_note and the field fog.
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:bad_std_dev for a negative or non-finite standard deviation,
    %   and the kinds of the plain functions. With two outputs the call never throws for a C
    %   status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('mix_streams_u', m1, m1_std_dev, t1, t1_std_dev, w1, w1_std_dev, m2, m2_std_dev, t2, t2_std_dev, w2, w2_std_dev, pressure);
    else
      result = ricemath_psychro_call('mix_streams_u', m1, m1_std_dev, t1, t1_std_dev, w1, w1_std_dev, m2, m2_std_dev, t2, t2_std_dev, w2, w2_std_dev, pressure);
    end
    end
