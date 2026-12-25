function [result, err] = heat_index_f_f32(t_f, rel_hum)
    % HEAT_INDEX_F_F32  T_f in degF, rel_hum a fraction; result degF
    %
    %   result = ricemath.psychro.heat_index_f_f32(t_f, rel_hum)
    %   [result, err] = ricemath.psychro.heat_index_f_f32(t_f, rel_hum)
    %
    %   Inputs
    %     t_f [1]: t_f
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
      [result, err] = ricemath_psychro_call('heat_index_f_f32', t_f, rel_hum);
    else
      result = ricemath_psychro_call('heat_index_f_f32', t_f, rel_hum);
    end
    end
