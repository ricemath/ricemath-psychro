function [result, err] = hum_ratio_from_vap_pres_ip_batch_stats(count, first_row)
    % HUM_RATIO_FROM_VAP_PRES_IP_BATCH_STATS  hum_ratio_from_vap_pres_ip_batch_stats
    %
    %   result = ricemath.psychro.hum_ratio_from_vap_pres_ip_batch_stats(count, first_row)
    %   [result, err] = ricemath.psychro.hum_ratio_from_vap_pres_ip_batch_stats(count, first_row)
    %
    %   Inputs
    %     count [1]: count
    %     first_row [1]: first_row
    %
    %   Outputs
    %     result: struct with the fields below, each the shape of the input
    %     pres [1]: pres
    %     sure [1]: sure
    %      [1]: 
    %     us [1]: us
    %     s [1]: s
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('hum_ratio_from_vap_pres_ip_batch_stats', count, first_row);
    else
      result = ricemath_psychro_call('hum_ratio_from_vap_pres_ip_batch_stats', count, first_row);
    end
    end
