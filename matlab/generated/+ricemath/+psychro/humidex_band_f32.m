function [result, err] = humidex_band_f32(h)
    % HUMIDEX_BAND_F32  Humidex band code 0 to 4
    %
    %   result = ricemath.psychro.humidex_band_f32(h)
    %   [result, err] = ricemath.psychro.humidex_band_f32(h)
    %
    %   Inputs
    %     h [1]: h
    %
    %   Outputs
    %     result [1]: result
    %
    %   Real arrays are broadcast; inputs and outputs are single.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('humidex_band_f32', h);
    else
      result = ricemath_psychro_call('humidex_band_f32', h);
    end
    end
