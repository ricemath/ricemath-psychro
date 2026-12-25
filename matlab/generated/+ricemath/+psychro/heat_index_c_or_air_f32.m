function [result, err] = heat_index_c_or_air_f32(t_c, rel_hum)
    % HEAT_INDEX_C_OR_AIR_F32  As heat_index_c; the air temperature outside the fit
    %
    %   result = ricemath.psychro.heat_index_c_or_air_f32(t_c, rel_hum)
    %   [result, err] = ricemath.psychro.heat_index_c_or_air_f32(t_c, rel_hum)
    %
    %   Inputs
    %     t_c [1]: t_c
    %     rel_hum [1]: rel_hum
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
      [result, err] = ricemath_psychro_call('heat_index_c_or_air_f32', t_c, rel_hum);
    else
      result = ricemath_psychro_call('heat_index_c_or_air_f32', t_c, rel_hum);
    end
    end
