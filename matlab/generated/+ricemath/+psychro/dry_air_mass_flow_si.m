function [result, err] = dry_air_mass_flow_si(volume_flow, t, w, pressure)
    % DRY_AIR_MASS_FLOW_SI  Dry-air mass flow from a volume flow
    %
    %   result = ricemath.psychro.dry_air_mass_flow_si(volume_flow, t, w, pressure)
    %   [result, err] = ricemath.psychro.dry_air_mass_flow_si(volume_flow, t, w, pressure)
    %
    %   Inputs
    %     volume_flow [1]: volume_flow
    %     t [1]: t
    %     w [1]: w
    %     pressure [1]: pressure
    %
    %   Outputs
    %     result [1]: result
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('dry_air_mass_flow_si', volume_flow, t, w, pressure);
    else
      result = ricemath_psychro_call('dry_air_mass_flow_si', volume_flow, t, w, pressure);
    end
    end
