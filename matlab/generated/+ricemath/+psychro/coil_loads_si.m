function [result, err] = coil_loads_si(m, t_in, w_in, t_out, w_out, t_condensate)
    % COIL_LOADS_SI  Loads of a cooling and dehumidifying coil
    %
    %   result = ricemath.psychro.coil_loads_si(m, t_in, w_in, t_out, w_out, t_condensate)
    %   [result, err] = ricemath.psychro.coil_loads_si(m, t_in, w_in, t_out, w_out, t_condensate)
    %
    %   Inputs
    %     m [1]: m
    %     t_in [1]: t_in
    %     w_in [1]: w_in
    %     t_out [1]: t_out
    %     w_out [1]: w_out
    %     t_condensate [1]: t_condensate
    %
    %   Outputs
    %     result: struct with the fields below, each the shape of the input
    %     condensate_flow [1]: condensate_flow
    %     total [1]: total
    %     sensible [1]: sensible
    %     latent [1]: latent
    %     sensible_heat_ratio [1]: sensible_heat_ratio
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('coil_loads_si', m, t_in, w_in, t_out, w_out, t_condensate);
    else
      result = ricemath_psychro_call('coil_loads_si', m, t_in, w_in, t_out, w_out, t_condensate);
    end
    end
