function [result, err] = t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch_stats(count, first_row)
    % T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO_IP_BATCH_STATS  t_dry_bulb_from_enthalpy_and_hum_rat...
    %
    %   result = ricemath.psychro.t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch_stats(count, fi...
    %   [result, err] = ricemath.psychro.t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch_stats(co...
    %
    %   Inputs
    %     count [1]: count
    %     first_row [1]: first_row
    %
    %   Outputs
    %     result: struct with the fields below, each the shape of the input
    %     alpy [1]: alpy
    %     ratio [1]: ratio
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
      [result, err] = ricemath_psychro_call('t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch_stats', count, first_row);
    else
      result = ricemath_psychro_call('t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch_stats', count, first_row);
    end
    end
