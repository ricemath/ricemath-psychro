# Methods of the process functions (src/process.rs)

Every balance is per mass flow of DRY air, at one constant pressure, in steady flow, with no work. The properties come from `si` (or `ip` for the module `process::ip`, with the same code on the IP table: degF, Btu/lb, lb/s; liquid-water heat capacity 1.0 Btu/(lb degF) and liquid reference 32 degF). Only the property functions of `si`/`ip` are used (see `docs/methods/si-ip.md`); the process module has no second property formula. Enthalpy h(t, w) is `moist_air_enthalpy`: h = cp_a t + w (L + cp_v t) in SI (J/kg, with the constants of that section). Humidity ratios w are in kg water per kg dry air. All sections here are derived in this repository; no handbook was read. Checks: a flow must be finite and above 0 (`NonFinite`, then `OutOfRange`); a humidity ratio finite and not negative; a pressure finite and above 0; other numbers finite.

The constant `LIQUID_WATER_HEAT_CAPACITY` (4186 J/(kg K)) and `LIQUID_WATER_HEAT_CAPACITY_IP` (1.0 Btu/(lb degF)) are round values that were not taken from a source that was read. They are used only for the enthalpy of the condensate in `coil_loads`.

## mix_streams

**Calculates:** the state after the adiabatic mixing of two streams (m1, t1, w1) and (m2, t2, w2) at the same pressure.

**Derivation:** start from conservation of dry air, of water and of energy for a control volume with two inlets and one outlet. Dry air: m3 = m1 + m2. Water: m3 w3 = m1 w1 + m2 w2. Energy (no heat, no work, constant pressure): m3 h3 = m1 h1 + m2 h2. Divide the last two by m3: w3 = (m1 w1 + m2 w2) / m3 and h3 = (m1 h1 + m2 h2) / m3. The temperature t3 is the one for which h(t3, w3) = h3, that is `t_dry_bulb_from_enthalpy_and_hum_ratio(h3, w3)` (the inverse of the enthalpy function in t, which is linear in t).

**Steps in the code:** check m1, t1, w1, m2, t2, w2 and the pressure; h1 and h2 from the enthalpy function; m3, w3, h3 by the equations above; t3 from the inverse; the saturation humidity ratio at t3 with `sat_hum_ratio`; `rel_hum` with `rel_hum_from_hum_ratio(t3, w3, p)`; `fog` is true when w3 is above the saturation value (then liquid water forms and the returned state is the formal one).

**Range and errors:** `NonFinite`, `OutOfRange`, or the error of a property function (for example a saturation pressure outside the temperature range of the system).

## mix_fraction_for_temperature

**Calculates:** the fraction f of the dry-air mass that comes from stream 1 so that the mixture has the dry-bulb temperature `t_target`.

**Derivation:** with f the fraction of stream 1, w(f) = f w1 + (1 - f) w2 and h(f) = f h1 + (1 - f) h2 (as in `mix_streams`). The target is the root of g(f) = t(h(f), w(f)) - t_target, with t the inverse of the enthalpy function.

**Steps in the code:** check the numbers; `t_target` outside the two temperatures is `OutOfRange` on `t_target`; `t1 == t2` is `InconsistentInputs` on `t2`; `t_target == t1` gives 1 and `t_target == t2` gives 0. Otherwise a bracket [0, 1] with the sign of g at the ends; the first probe is the linear guess (t_target - t2) / (t1 - t2), the next probes are the midpoints of the bracket; stop when g is 0 or the bracket is narrower than 1e-15; at most 200 probes, then `NoConvergence` on `t_target`.

**Range and errors:** `NonFinite`, `OutOfRange`, `InconsistentInputs`, `NoConvergence`.

## mix_fraction_for_humidity

**Calculates:** the fraction f of stream 1 for a target humidity ratio.

**Derivation:** w_target = f w1 + (1 - f) w2, so f = (w_target - w2) / (w1 - w2).

**Steps in the code:** check the three ratios; `w1 == w2` is `InconsistentInputs` on `w2`; compute f; f outside 0 to 1 is `OutOfRange` on `w_target`.

**Range and errors:** `NonFinite`, `OutOfRange`, `InconsistentInputs`.

## sensible_heat

**Calculates:** the heat to change the temperature at a constant humidity ratio, in W (SI) or Btu/s (IP). Positive for heating.

**Derivation:** the energy balance of a heater with no change of w gives Q = m (h(t_out, w) - h(t_in, w)).

**Steps in the code:** check m (finite; its sign is not checked), w (not negative) and the pressure (above 0; it is not used in the formula); compute the two enthalpies and the difference. A non-finite temperature gives a non-finite enthalpy, reported as `OutOfRange` on `t_dry_bulb` by the enthalpy function.

**Range and errors:** `NonFinite`, `OutOfRange`.

## coil_loads

**Calculates:** the loads of a cooling and dehumidifying coil from (m, t_in, w_in, t_out, w_out, t_condensate): condensate flow, total heat removed, the sensible and latent parts and the sensible heat ratio.

**Derivation:** water balance: the condensate flow is mc = m (w_in - w_out). Energy balance of steady flow: m h_in = m h_out + mc h_liq + Q, so the heat removed is Q = m (h_in - h_out) - mc h_liq, with h_liq = c_w (t_condensate - t0) for liquid water (t0 = 0 degC or 32 degF, the reference of the enthalpy function; c_w is the round constant above). The split into parts is a convention: the sensible part is the cooling at the outlet humidity ratio, Q_s = m (h(t_in, w_out) - h(t_out, w_out)); the latent part is Q - Q_s; the sensible heat ratio is Q_s / Q.

**Steps in the code:** check the numbers; `w_out > w_in` is `InconsistentInputs` on `w_out`; the equations above in that order; `Q == 0` is `InconsistentInputs` on `t_out` (the ratio is not defined).

**Range and errors:** `NonFinite`, `OutOfRange`, `InconsistentInputs`.

## humidify_steam

**Calculates:** the state after the injection of steam into an air stream, from (m, t_in, w_in), `steam_flow`, `steam_enthalpy` (J/kg, in the reference state of the enthalpy function) and the pressure.

**Derivation:** water balance: m w_out = m w_in + steam_flow. Energy balance (adiabatic): m h_out = m h_in + steam_flow h_steam. Divide by m: w_out = w_in + steam_flow / m and h_out = h_in + (steam_flow / m) h_steam. The temperature is the inverse of the enthalpy function at (h_out, w_out). The crate has no steam table: the caller gives the enthalpy of the steam.

**Steps in the code:** check the numbers (the steam flow not negative); h_in; w_out; h_out; t_out from the inverse; the state with its enthalpy and `rel_hum`. The relative humidity is formal above saturation.

**Range and errors:** `NonFinite`, `OutOfRange`, or an error of a property function.

## humidify_adiabatic

**Calculates:** the state after an adiabatic humidifier (spray, pad, direct evaporative cooler) from (t_in, w_in), the `effectiveness` and the pressure.

**Derivation:** the starting assumptions are that the wet-bulb temperature t_wb of the inlet air stays constant along the process (the model of this crate) and the definition of the saturation effectiveness e = (t_in - t_out) / (t_in - t_wb). Then t_out = t_in - e (t_in - t_wb), and w_out is the humidity ratio of the state with the dry bulb t_out and the wet bulb t_wb.

**Steps in the code:** check the numbers and `effectiveness` in 0 to 1; t_wb = `t_wet_bulb_from_hum_ratio(t_in, w_in, p)`, not above t_in; t_out as above, not below t_wb; w_out = `hum_ratio_from_t_wet_bulb(t_out, t_wb, p)`; the state with its enthalpy and `rel_hum`.

**Range and errors:** `NonFinite`, `OutOfRange`, or an error of a property function.

## coil_bypass

**Calculates:** the coil outlet state from the inlet state, the apparatus dew point and the bypass factor.

**Derivation:** the model is that the fraction `bypass_factor` of the air passes the coil unchanged and the rest leaves as saturated air at the apparatus dew point; the outlet is the adiabatic mixing of the two, as derived in `mix_streams`, with the flows `bypass_factor` and `1 - bypass_factor`.

**Steps in the code:** check the numbers and the factor in 0 to 1; w_adp = `sat_hum_ratio(t_adp, p)`; the mixing step of `mix_streams` on (bypass_factor, t_in, w_in) and (1 - bypass_factor, t_adp, w_adp); the result is the state of the mixture (temperature, humidity ratio, enthalpy, `rel_hum`). The fog flag is not returned. Textbooks often define the factor with temperatures; the values differ a little from this enthalpy form.

**Range and errors:** `NonFinite`, `OutOfRange`, or an error of a property function.

## bypass_factor_of

**Calculates:** the bypass factor from enthalpies.

**Equation:** BF = (h_out - h_adp) / (h_in - h_adp). This is the definition of the factor in the enthalpy form that `coil_bypass` uses (it follows from the mixing equation h_out = BF h_in + (1 - BF) h_adp).

**Steps in the code:** check that the three numbers are finite; `h_in == h_adp` is `InconsistentInputs` on `h_adp`; divide. The result is not limited to 0 to 1.

**Range and errors:** `NonFinite`, `InconsistentInputs`.

## dry_air_mass_flow

**Calculates:** the mass flow of dry air from a volume flow.

**Equation:** m = V / v, where v is the specific volume of moist air per mass of dry air (`moist_air_volume`), so m is in kg/s (SI) or lb/s (IP) of dry air.

**Steps in the code:** check the volume flow (above 0), t, w and the pressure; divide by `moist_air_volume(t, w, p)`.

**Range and errors:** `NonFinite`, `OutOfRange`.
