% Example calls of the ricemath psychro functions.
% Copyright (c) 2026 Kevin J. Rice

% SI, double: dew point from dry-bulb temperature and relative humidity.
t_dew = ricemath.psychro.t_dew_point_from_rel_hum_si(25, 0.5);
fprintf('dew point: %.12g degC\n', t_dew);

% IP, double: wet bulb from dry bulb, relative humidity and pressure.
t_wet = ricemath.psychro.t_wet_bulb_from_rel_hum_ip(77, 0.5, 14.696);
fprintf('wet bulb: %.12g degF\n', t_wet);

% An array input gives an array result.
p_sat = ricemath.psychro.sat_vap_pres_si([10 20 30]);
fprintf('saturation pressure: %.12g Pa\n', p_sat);

% A complete state is a struct.
state = ricemath.psychro.calc_from_rel_hum_si(25, 0.5, 101325);
fprintf('humidity ratio: %.12g kg/kg\n', state.hum_ratio);
fprintf('enthalpy: %.12g J/kg\n', state.moist_air_enthalpy);

% single: the f32 form takes and gives single values.
p_atm = ricemath.psychro.standard_atm_pressure_si_f32(single(1000));
fprintf('pressure at 1000 m: %.12g Pa (%s)\n', p_atm, class(p_atm));

% Two outputs: a bad input does not throw.
[result, err] = ricemath.psychro.t_dew_point_from_rel_hum_si(25, 50);
fprintf('result is empty: %d\n', isempty(result));
fprintf('error: %s: %s\n', err.kind_name, err.message);
