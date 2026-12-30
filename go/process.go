package psychro

import "math"

// Air-conditioning processes. These methods port ricemath_psychro::process and process::ip.
// Every balance is per mass flow of dry air. SI uses degC, Pa, kg/s and J/kg; IP uses degF, psi, lb/s and Btu/lb.

// LiquidWaterHeatCapacitySI is the heat capacity of liquid water in J/(kg K); liquid at 0 degC has enthalpy 0.
const LiquidWaterHeatCapacitySI = 4186.0

// LiquidWaterHeatCapacityIP is the heat capacity of liquid water in Btu/(lb degF); liquid at 32 degF has enthalpy 0.
const LiquidWaterHeatCapacityIP = 1.0

// MixResult is the state after mixing two streams.
type MixResult struct {
	DryAirFlow float64 // Mass flow of dry air of the mixture.
	TDryBulb   float64 // Dry-bulb temperature.
	HumRatio   float64 // Humidity ratio.
	Enthalpy   float64 // Moist-air enthalpy.
	RelHum     float64 // Relative humidity (fraction).
	Fog        bool    // True when the mixture holds more water than saturated air.
}

// ProcessState is the state of air after a process.
type ProcessState struct {
	TDryBulb float64
	HumRatio float64
	Enthalpy float64
	RelHum   float64
}

// CoilLoads are the loads of a cooling coil with dehumidification.
type CoilLoads struct {
	CondensateFlow    float64
	Total             float64
	Sensible          float64
	Latent            float64
	SensibleHeatRatio float64
}

func (s *System) cWater() float64 {
	if s.enthalpyScale == 1000.0 {
		return LiquidWaterHeatCapacitySI
	}
	return LiquidWaterHeatCapacityIP
}

func pFinite(x float64, name string) error { return checkFinite(namedInput{name, x}) }

func pFlow(x float64, name string) error {
	if err := pFinite(x, name); err != nil {
		return err
	}
	return checkRange(x > 0, name)
}

func pRatio(x float64, name string) error {
	if err := pFinite(x, name); err != nil {
		return err
	}
	return checkRange(x >= 0, name)
}

func pUnit(x float64, name string) error {
	if err := pFinite(x, name); err != nil {
		return err
	}
	return checkRange(x >= 0 && x <= 1, name)
}

func pPressure(p float64) error {
	if err := pFinite(p, "pressure"); err != nil {
		return err
	}
	return checkRange(p > 0, "pressure")
}

func firstError(errs ...error) error {
	for _, e := range errs {
		if e != nil {
			return e
		}
	}
	return nil
}

func (s *System) mixCore(m1, t1, w1, m2, t2, w2, pressure float64) (MixResult, error) {
	h1, err := s.MoistAirEnthalpy(t1, w1)
	if err != nil {
		return MixResult{}, err
	}
	h2, err := s.MoistAirEnthalpy(t2, w2)
	if err != nil {
		return MixResult{}, err
	}
	m3 := m1 + m2
	w3 := (float64(m1*w1) + float64(m2*w2)) / m3
	h3 := (float64(m1*h1) + float64(m2*h2)) / m3
	t3, err := s.TDryBulbFromEnthalpyAndHumRatio(h3, w3)
	if err != nil {
		return MixResult{}, err
	}
	wSat, err := s.SatHumRatio(t3, pressure)
	if err != nil {
		return MixResult{}, err
	}
	rh, err := s.RelHumFromHumRatio(t3, w3, pressure)
	if err != nil {
		return MixResult{}, err
	}
	return MixResult{DryAirFlow: m3, TDryBulb: t3, HumRatio: w3, Enthalpy: h3, RelHum: rh, Fog: w3 > wSat}, nil
}

// MixStreams mixes two moist-air streams (flow of dry air, temperature, humidity ratio) at one pressure.
// Errors: a flow of 0 or below, a humidity ratio below 0, a pressure of 0 or below, NonFinite, and any state the property functions refuse.
func (s *System) MixStreams(m1, t1, w1, m2, t2, w2, pressure float64) (MixResult, error) {
	if err := firstError(pFlow(m1, "m1"), pFinite(t1, "t1"), pRatio(w1, "w1"),
		pFlow(m2, "m2"), pFinite(t2, "t2"), pRatio(w2, "w2"), pPressure(pressure)); err != nil {
		return MixResult{}, err
	}
	return s.mixCore(m1, t1, w1, m2, t2, w2, pressure)
}

// MixFractionForHumidity gives the share of stream 1 that mixes to a target humidity ratio.
// Errors: NonFinite, OutOfRange (target outside the two streams), InconsistentInputs (equal humidity ratios).
func MixFractionForHumidity(w1, w2, wTarget float64) (float64, error) {
	if err := firstError(pRatio(w1, "w1"), pRatio(w2, "w2"), pRatio(wTarget, "w_target")); err != nil {
		return 0, err
	}
	if w1 == w2 {
		return 0, &Error{Kind: InconsistentInputs, Input: "w2"}
	}
	f := (wTarget - w2) / (w1 - w2)
	if err := checkRange(f >= 0 && f <= 1, "w_target"); err != nil {
		return 0, err
	}
	return f, nil
}

// MixFractionForTemperature gives the share of stream 1 (dry-air mass) that mixes to a target dry-bulb temperature.
// Errors: NonFinite, OutOfRange (target outside the two streams), InconsistentInputs (equal temperatures), NoConvergence.
func (s *System) MixFractionForTemperature(t1, w1, t2, w2, tTarget, pressure float64) (float64, error) {
	if err := firstError(pFinite(t1, "t1"), pFinite(t2, "t2"), pFinite(tTarget, "t_target"),
		pRatio(w1, "w1"), pRatio(w2, "w2"), pPressure(pressure)); err != nil {
		return 0, err
	}
	if tTarget < math.Min(t1, t2) || tTarget > math.Max(t1, t2) {
		return 0, &Error{Kind: OutOfRange, Input: "t_target"}
	}
	switch {
	case t1 == t2:
		return 0, &Error{Kind: InconsistentInputs, Input: "t2"}
	case tTarget == t1:
		return 1.0, nil
	case tTarget == t2:
		return 0.0, nil
	}
	h1, err := s.MoistAirEnthalpy(t1, w1)
	if err != nil {
		return 0, err
	}
	h2, err := s.MoistAirEnthalpy(t2, w2)
	if err != nil {
		return 0, err
	}
	g := func(f float64) (float64, error) {
		w := float64(f*w1) + float64((1.0-f)*w2)
		h := float64(f*h1) + float64((1.0-f)*h2)
		t, err := s.TDryBulbFromEnthalpyAndHumRatio(h, w)
		return t - tTarget, err
	}
	lo, hi := 0.0, 1.0
	signLo := !math.Signbit(t2 - tTarget)
	f := (tTarget - t2) / (t1 - t2)
	for range 200 {
		gv, err := g(f)
		if err != nil {
			return 0, err
		}
		if gv == 0.0 || (hi-lo) < 1.0e-15 {
			return f, nil
		}
		if !math.Signbit(gv) == signLo {
			lo = f
		} else {
			hi = f
		}
		f = 0.5 * (lo + hi)
	}
	return 0, &Error{Kind: NoConvergence, Input: "t_target"}
}

func (s *System) stateOf(t, w, pressure float64) (ProcessState, error) {
	h, err := s.MoistAirEnthalpy(t, w)
	if err != nil {
		return ProcessState{}, err
	}
	rh, err := s.RelHumFromHumRatio(t, w, pressure)
	if err != nil {
		return ProcessState{}, err
	}
	return ProcessState{TDryBulb: t, HumRatio: w, Enthalpy: h, RelHum: rh}, nil
}

// SensibleHeat gives the heat flow m*(h(t_out, w) - h(t_in, w)) at a fixed humidity ratio.
// Errors: NonFinite, OutOfRange (humidity ratio below 0, pressure of 0 or below).
func (s *System) SensibleHeat(m, tIn, tOut, w, pressure float64) (float64, error) {
	if err := firstError(pFinite(m, "m"), pRatio(w, "w"), pPressure(pressure)); err != nil {
		return 0, err
	}
	hOut, err := s.MoistAirEnthalpy(tOut, w)
	if err != nil {
		return 0, err
	}
	hIn, err := s.MoistAirEnthalpy(tIn, w)
	if err != nil {
		return 0, err
	}
	return m * (hOut - hIn), nil
}

// CoilLoads gives the loads of a cooling coil. The sensible part is the cooling at the outlet humidity ratio.
// Errors: NonFinite, OutOfRange (flow of 0 or below), InconsistentInputs (w_out above w_in, or a total load of 0).
func (s *System) CoilLoads(m, tIn, wIn, tOut, wOut, tCondensate float64) (CoilLoads, error) {
	if err := firstError(pFlow(m, "m"), pFinite(tIn, "t_in"), pFinite(tOut, "t_out"),
		pFinite(tCondensate, "t_condensate"), pRatio(wIn, "w_in"), pRatio(wOut, "w_out")); err != nil {
		return CoilLoads{}, err
	}
	if wOut > wIn {
		return CoilLoads{}, &Error{Kind: InconsistentInputs, Input: "w_out"}
	}
	mc := m * (wIn - wOut)
	hIn, err := s.MoistAirEnthalpy(tIn, wIn)
	if err != nil {
		return CoilLoads{}, err
	}
	hOut, err := s.MoistAirEnthalpy(tOut, wOut)
	if err != nil {
		return CoilLoads{}, err
	}
	hLiquid := s.cWater() * (tCondensate - s.tFreeze)
	total := float64(m*(hIn-hOut)) - float64(mc*hLiquid)
	hMid, err := s.MoistAirEnthalpy(tIn, wOut)
	if err != nil {
		return CoilLoads{}, err
	}
	sensible := m * (hMid - hOut)
	if total == 0.0 {
		return CoilLoads{}, &Error{Kind: InconsistentInputs, Input: "t_out"}
	}
	loads := CoilLoads{CondensateFlow: mc, Total: total, Sensible: sensible, Latent: total - sensible, SensibleHeatRatio: sensible / total}
	for _, x := range []float64{loads.CondensateFlow, loads.Total, loads.Sensible, loads.Latent, loads.SensibleHeatRatio} {
		if math.IsNaN(x) || math.IsInf(x, 0) {
			return CoilLoads{}, &Error{Kind: OutOfRange, Input: "total"}
		}
	}
	return loads, nil
}

// HumidifySteam adds steam to an air stream. Inputs: dry-air flow, state in, steam flow, steam enthalpy, pressure.
// Errors: NonFinite, OutOfRange (flow of 0 or below, negative steam flow), and any state the property functions refuse.
func (s *System) HumidifySteam(m, tIn, wIn, steamFlow, steamEnthalpy, pressure float64) (ProcessState, error) {
	if err := firstError(pFlow(m, "m"), pFinite(tIn, "t_in"), pRatio(wIn, "w_in"),
		pRatio(steamFlow, "steam_flow"), pFinite(steamEnthalpy, "steam_enthalpy"), pPressure(pressure)); err != nil {
		return ProcessState{}, err
	}
	hIn, err := s.MoistAirEnthalpy(tIn, wIn)
	if err != nil {
		return ProcessState{}, err
	}
	wOut := wIn + steamFlow/m
	hOut := hIn + float64((steamFlow/m)*steamEnthalpy)
	tOut, err := s.TDryBulbFromEnthalpyAndHumRatio(hOut, wOut)
	if err != nil {
		return ProcessState{}, err
	}
	return s.stateOf(tOut, wOut, pressure)
}

// HumidifyAdiabatic moistens air along the wet-bulb line. The effectiveness is a fraction (0 to 1).
// Errors: NonFinite, OutOfRange (effectiveness outside 0 to 1), and any state the property functions refuse.
func (s *System) HumidifyAdiabatic(tIn, wIn, effectiveness, pressure float64) (ProcessState, error) {
	if err := firstError(pFinite(tIn, "t_in"), pRatio(wIn, "w_in"), pUnit(effectiveness, "effectiveness"), pPressure(pressure)); err != nil {
		return ProcessState{}, err
	}
	twb, err := s.TWetBulbFromHumRatio(tIn, wIn, pressure)
	if err != nil {
		return ProcessState{}, err
	}
	twb = math.Min(twb, tIn)
	tOut := math.Max(tIn-float64(effectiveness*(tIn-twb)), twb)
	wOut, err := s.HumRatioFromTWetBulb(tOut, twb, pressure)
	if err != nil {
		return ProcessState{}, err
	}
	return s.stateOf(tOut, wOut, pressure)
}

// CoilBypass gives the leaving state of a coil with a bypass factor (0 to 1) and an apparatus dew point.
// Errors: NonFinite, OutOfRange (bypass factor outside 0 to 1), and any state the property functions refuse.
func (s *System) CoilBypass(tIn, wIn, tApparatusDewPoint, bypassFactor, pressure float64) (ProcessState, error) {
	if err := firstError(pFinite(tIn, "t_in"), pRatio(wIn, "w_in"), pFinite(tApparatusDewPoint, "t_apparatus_dew_point"),
		pUnit(bypassFactor, "bypass_factor"), pPressure(pressure)); err != nil {
		return ProcessState{}, err
	}
	wAdp, err := s.SatHumRatio(tApparatusDewPoint, pressure)
	if err != nil {
		return ProcessState{}, err
	}
	m, err := s.mixCore(bypassFactor, tIn, wIn, 1.0-bypassFactor, tApparatusDewPoint, wAdp, pressure)
	if err != nil {
		return ProcessState{}, err
	}
	return ProcessState{TDryBulb: m.TDryBulb, HumRatio: m.HumRatio, Enthalpy: m.Enthalpy, RelHum: m.RelHum}, nil
}

// BypassFactorOf gives (h_out - h_adp)/(h_in - h_adp). Errors: NonFinite, InconsistentInputs (h_in equals h_adp).
func BypassFactorOf(hIn, hOut, hAdp float64) (float64, error) {
	if err := firstError(pFinite(hIn, "h_in"), pFinite(hOut, "h_out"), pFinite(hAdp, "h_adp")); err != nil {
		return 0, err
	}
	if hIn == hAdp {
		return 0, &Error{Kind: InconsistentInputs, Input: "h_adp"}
	}
	return (hOut - hAdp) / (hIn - hAdp), nil
}

// DryAirMassFlow converts a volume flow of moist air to the mass flow of dry air. Errors: NonFinite, OutOfRange.
func (s *System) DryAirMassFlow(volumeFlow, t, w, pressure float64) (float64, error) {
	if err := firstError(pFlow(volumeFlow, "volume_flow"), pFinite(t, "t"), pRatio(w, "w"), pPressure(pressure)); err != nil {
		return 0, err
	}
	v, err := s.MoistAirVolume(t, w, pressure)
	if err != nil {
		return 0, err
	}
	return volumeFlow / v, nil
}
