package psychro

import (
	"math"

	"ricemath.com/psychro/internal/libm"
)

// This file ports the forward-mode derivatives of src/uncertain.rs: every formula of the plain
// functions is written again on dual numbers (a value and its gradient with respect to at most
// three inputs). No finite differences are used.

const maxSites = 6

// dual is a value with its gradient with respect to the (at most 3) inputs.
type dual struct {
	v float64
	g [3]float64
}

func kc(v float64) dual { return dual{v: v} }

func dvar(v float64, i int) dual {
	d := dual{v: v}
	d.g[i] = 1
	return d
}

func (a dual) mapTo(v, slope float64) dual {
	return dual{v: v, g: [3]float64{a.g[0] * slope, a.g[1] * slope, a.g[2] * slope}}
}

func (a dual) exp() dual { e := libm.Exp(a.v); return a.mapTo(e, e) }
func (a dual) ln() dual  { return a.mapTo(libm.Log(a.v), 1.0/a.v) }
func (a dual) pow(e float64) dual {
	return a.mapTo(libm.Pow(a.v, e), float64(e*libm.Pow(a.v, e-1.0)))
}

func add(a, b dual) dual {
	d := dual{v: a.v + b.v}
	for i := range d.g {
		d.g[i] = a.g[i] + b.g[i]
	}
	return d
}

func sub(a, b dual) dual {
	d := dual{v: a.v - b.v}
	for i := range d.g {
		d.g[i] = a.g[i] - b.g[i]
	}
	return d
}

func mul(a, b dual) dual {
	d := dual{v: a.v * b.v}
	for i := range d.g {
		d.g[i] = float64(a.g[i]*b.v) + float64(a.v*b.g[i])
	}
	return d
}

func div(a, b dual) dual {
	d := dual{v: a.v / b.v}
	for i := range d.g {
		d.g[i] = (float64(a.g[i]*b.v) - float64(a.v*b.g[i])) / float64(b.v*b.v)
	}
	return d
}

type covariance [3][3]float64

func sigma(cov *covariance, g *[3]float64) float64 {
	s := 0.0
	for i := range g {
		for j := range g {
			s += float64(float64(g[i]*g[j]) * cov[i][j])
		}
	}
	return libm.Pow(math.Max(s, 0.0), 0.5)
}

type site struct {
	q    dual
	th   float64
	name string
}

// evalCtx is the state of one evaluation: the covariance of the inputs, the sides that are forced
// and the branch points that the evaluation met.
type evalCtx struct {
	cov       covariance
	forcedSet [maxSites]bool
	forcedVal [maxSites]bool
	sites     [maxSites]site
	n         int
	notes     [maxSites]site
	nn        int
}

// branch marks a place where the formula changes. true is the side with q >= th.
func (c *evalCtx) branch(q dual, th float64, name string) bool {
	natural := q.v >= th
	if c.n >= maxSites {
		return natural
	}
	k := c.n
	c.n++
	c.sites[k] = site{q, th, name}
	if c.forcedSet[k] {
		return c.forcedVal[k]
	}
	return natural
}

// note marks a place where the value is continuous and the slope of one side is used: it gives a
// warning and nothing else.
func (c *evalCtx) note(q dual, th float64, name string) {
	if c.nn < maxSites {
		c.notes[c.nn] = site{q, th, name}
		c.nn++
	}
}

func (c *evalCtx) sigma(q dual) float64 { return sigma(&c.cov, &q.g) }

// res is one output of an evaluation: a dual number, or the reason why it is not available.
type res struct {
	d      dual
	reason string
}

const (
	notAnOutput = "not an output"
	iceWater    = "ice/water saturation pressure at the triple point"
	dewLimit    = "dew point limited to the dry bulb"
	wbFreezing  = "wet-bulb equation at freezing"
	floorName   = "hum_ratio floor"
)

type outs [8]res

func lnPwsD(c lnPws, t dual) dual {
	poly := mul(t, add(kc(c.linear), mul(t, add(kc(c.square), mul(t, add(kc(c.cube), mul(t, kc(c.fourth))))))))
	return add(add(add(div(kc(c.inverse), t), kc(c.constant)), poly), mul(kc(c.log), t.ln()))
}

func (s *System) pwsFixed(t dual, upper bool) dual {
	c := s.ice
	if upper {
		c = s.water
	}
	return lnPwsD(c, add(t, kc(s.zeroOffset))).exp()
}

func (s *System) pwsD(t dual, c *evalCtx) dual {
	return s.pwsFixed(t, c.branch(t, s.tTriple, iceWater))
}

func floorPlain(w dual) dual { return dual{v: math.Max(w.v, minHumRatio), g: w.g} }

func floorD(w dual, c *evalCtx) dual {
	c.note(w, minHumRatio, floorName)
	return floorPlain(w)
}

func wFromPw(pw, p dual, c *evalCtx) dual {
	return floorD(div(mul(kc(molarMassRatio), pw), sub(p, pw)), c)
}

func pwFromW(w, p dual, c *evalCtx) dual {
	w = floorD(w, c)
	return div(mul(p, w), add(kc(molarMassRatio), w))
}

// dewRaw is the dew point by the implicit derivative of pws(t) = pw (never a derivative of the loop).
func (s *System) dewRaw(pw dual, c *evalCtx) (dual, error) {
	t0, err := s.dewPointFromPw(s.tMax, pw.v, "vap_pres")
	if err != nil {
		return dual{}, err
	}
	slope := func(upper bool, t float64) float64 { return s.pwsFixed(dvar(t, 0), upper).g[0] }
	nat := t0 >= s.tTriple
	q := pw.mapTo(t0, 1.0/slope(nat, t0))
	upper := c.branch(q, s.tTriple, iceWater)
	if upper == nat {
		return q, nil
	}
	t := t0
	for range 8 {
		f := s.pwsFixed(dvar(t, 0), upper)
		t -= (f.v - pw.v) / f.g[0]
	}
	return pw.mapTo(t, 1.0/slope(upper, t)), nil
}

func (s *System) dewLimited(td, pw dual, c *evalCtx) (dual, error) {
	raw, err := s.dewRaw(pw, c)
	if err != nil {
		return dual{}, err
	}
	// A dew point above the dry bulb is the dry bulb.
	if c.branch(sub(raw, td), 0.0, dewLimit) {
		return td, nil
	}
	return raw, nil
}

func (s *System) wbFormula(td, twb, wsat dual, upper bool) dual {
	k := s.wetBulbBelow
	if upper {
		k = s.wetBulbAbove
	}
	den := sub(add(kc(k.a), mul(kc(k.d), td)), mul(kc(k.e), twb))
	num := sub(mul(sub(kc(k.a), mul(kc(k.b), twb)), wsat), mul(kc(k.c), sub(td, twb)))
	return floorPlain(div(num, den))
}

func (s *System) wbForward(td, twb, p dual, c *evalCtx) dual {
	pws := s.pwsD(twb, c)
	wsat := wFromPw(pws, p, c)
	upper := c.branch(twb, s.tFreeze, wbFreezing)
	return s.wbFormula(td, twb, wsat, upper)
}

// wbFixed is the wet-bulb equation on a fixed side, with the saturation pressure of the natural side.
func (s *System) wbFixed(td, twb, p dual, upper bool) dual {
	pws := s.pwsFixed(twb, twb.v >= s.tTriple)
	wsat := floorPlain(div(mul(kc(molarMassRatio), pws), sub(p, pws)))
	return s.wbFormula(td, twb, wsat, upper)
}

// wbInverse is the wet bulb from the humidity ratio, by the implicit derivative of the equation.
func (s *System) wbInverse(td, w, p dual, c *evalCtx) (res, error) {
	t0, err := s.TWetBulbFromHumRatio(td.v, w.v, p.v)
	if err != nil {
		return res{}, err
	}
	// The two sets of constants do not meet at freezing: between their two values at the freezing
	// point there are two wet bulbs, so the wet bulb is not available there.
	at := func(upper bool) float64 { return s.wbFixed(kc(td.v), kc(s.tFreeze), kc(p.v), upper).v }
	a, b := at(true), at(false)
	lo, hi := math.Min(a, b), math.Max(a, b)
	s2 := 2.0 * c.sigma(w)
	if w.v+s2 >= lo && w.v-s2 <= hi {
		return res{reason: "the humidity ratio is in or near the band where two wet bulbs fit (freezing)"}, nil
	}
	f := s.wbFixed(dvar(td.v, 0), dvar(t0, 1), dvar(p.v, 2), t0 >= s.tFreeze)
	d := dual{v: t0}
	for i := range d.g {
		d.g[i] = (w.g[i] - float64(f.g[0]*td.g[i]) - float64(f.g[2]*p.g[i])) / f.g[1]
	}
	return res{d: d}, nil
}

func (s *System) enthalpyD(t, w dual) dual {
	return mul(kc(s.enthalpyScale), add(mul(kc(s.cpAir), t), mul(w, add(kc(s.latentHeat), mul(kc(s.cpVapour), t)))))
}

func (s *System) volumeD(t, w, p dual) dual {
	num := mul(mul(kc(s.rDa), add(t, kc(s.zeroOffset))), add(kc(1.0), mul(kc(volumeFactor), w)))
	return div(num, mul(kc(s.pressureFactor), p))
}

func (s *System) scaleHeightD(z, t dual) dual {
	inner := add(add(t, div(mul(kc(s.lapseHalf), z), kc(2.0))), kc(s.zeroOffset))
	return div(mul(kc(s.scaleHeightR), inner), kc(s.scaleHeightG))
}

func single(d dual) outs {
	var o outs
	for i := range o {
		o[i] = res{reason: notAnOutput}
	}
	o[0] = res{d: d}
	return o
}

// eval evaluates one function: values and gradients of all its outputs.
func (s *System) eval(name string, x [3]float64, c *evalCtx) (outs, error) {
	a, b, p := dvar(x[0], 0), dvar(x[1], 1), dvar(x[2], 2)
	switch name {
	case "sat_vap_pres", "vap_pres_from_t_dew_point":
		return single(s.pwsD(a, c)), nil
	case "vap_pres_from_rel_hum":
		return single(mul(b, s.pwsD(a, c))), nil
	case "rel_hum_from_vap_pres":
		return single(div(b, s.pwsD(a, c))), nil
	case "t_dew_point_from_vap_pres":
		d, err := s.dewLimited(a, b, c)
		return single(d), err
	case "rel_hum_from_t_dew_point":
		pt := s.pwsD(a, c)
		return single(div(s.pwsD(b, c), pt)), nil
	case "t_dew_point_from_rel_hum":
		pt := s.pwsD(a, c)
		d, err := s.dewLimited(a, mul(b, pt), c)
		return single(d), err
	}
	return s.evalMoist(name, a, b, p, c)
}

// evalMoist is the second half of eval.
func (s *System) evalMoist(name string, a, b, p dual, c *evalCtx) (outs, error) {
	switch name {
	case "hum_ratio_from_vap_pres":
		return single(wFromPw(a, b, c)), nil
	case "vap_pres_from_hum_ratio":
		return single(pwFromW(a, b, c)), nil
	case "hum_ratio_from_rel_hum":
		pt := s.pwsD(a, c)
		return single(wFromPw(mul(b, pt), p, c)), nil
	case "rel_hum_from_hum_ratio":
		pw := pwFromW(b, p, c)
		return single(div(pw, s.pwsD(a, c))), nil
	case "hum_ratio_from_t_dew_point", "sat_hum_ratio":
		pd := s.pwsD(a, c)
		return single(wFromPw(pd, b, c)), nil
	case "t_dew_point_from_hum_ratio":
		pw := pwFromW(b, p, c)
		d, err := s.dewLimited(a, pw, c)
		return single(d), err
	case "specific_hum_from_hum_ratio":
		w := floorD(a, c)
		return single(div(w, add(kc(1.0), w))), nil
	case "hum_ratio_from_specific_hum":
		return single(floorD(div(a, sub(kc(1.0), a)), c)), nil
	}
	return s.evalWet(name, a, b, p, c)
}

// evalWet is the third part of eval.
func (s *System) evalWet(name string, a, b, p dual, c *evalCtx) (outs, error) {
	switch name {
	case "hum_ratio_from_t_wet_bulb":
		return single(s.wbForward(a, b, p, c)), nil
	case "t_wet_bulb_from_hum_ratio", "t_wet_bulb_from_t_dew_point", "t_wet_bulb_from_rel_hum":
		return s.wetBulbOutput(name, a, b, p, c)
	case "rel_hum_from_t_wet_bulb":
		w := s.wbForward(a, b, p, c)
		pw := pwFromW(w, p, c)
		return single(div(pw, s.pwsD(a, c))), nil
	case "t_dew_point_from_t_wet_bulb":
		w := s.wbForward(a, b, p, c)
		pw := pwFromW(w, p, c)
		d, err := s.dewLimited(a, pw, c)
		return single(d), err
	case "sat_air_enthalpy":
		pt := s.pwsD(a, c)
		ws := wFromPw(pt, b, c)
		return single(s.enthalpyD(a, ws)), nil
	case "degree_of_saturation":
		pt := s.pwsD(a, c)
		ws := wFromPw(pt, p, c)
		return single(div(floorD(b, c), ws)), nil
	case "vapor_pressure_deficit":
		pt := s.pwsD(a, c)
		pw := pwFromW(b, p, c)
		return single(mul(pt, sub(kc(1.0), div(pw, pt)))), nil
	}
	return s.evalThermal(name, a, b, p, c)
}

func (s *System) wetBulbOutput(name string, a, b, p dual, c *evalCtx) (outs, error) {
	w := b
	switch name {
	case "t_wet_bulb_from_t_dew_point":
		pd := s.pwsD(b, c)
		w = wFromPw(pd, p, c)
	case "t_wet_bulb_from_rel_hum":
		pt := s.pwsD(a, c)
		w = wFromPw(mul(b, pt), p, c)
	}
	o := single(kc(0))
	r, err := s.wbInverse(a, w, p, c)
	o[0] = r
	return o, err
}

// evalThermal holds the thermal, volume and atmosphere formulas.
func (s *System) evalThermal(name string, a, b, p dual, c *evalCtx) (outs, error) {
	switch name {
	case "dry_air_enthalpy":
		return single(mul(kc(s.enthalpyScale*s.cpAir), a)), nil
	case "dry_air_volume":
		return single(div(mul(kc(s.rDa), add(a, kc(s.zeroOffset))), mul(kc(s.pressureFactor), b))), nil
	case "dry_air_density":
		return single(div(mul(kc(s.pressureFactor), b), mul(kc(s.rDa), add(a, kc(s.zeroOffset))))), nil
	case "moist_air_enthalpy":
		return single(s.enthalpyD(a, floorD(b, c))), nil
	case "t_dry_bulb_from_enthalpy_and_hum_ratio":
		w := floorD(b, c)
		num := sub(div(a, kc(s.enthalpyScale)), mul(kc(s.latentHeat), w))
		return single(div(num, add(kc(s.cpAir), mul(kc(s.cpVapour), w)))), nil
	case "hum_ratio_from_enthalpy_and_t_dry_bulb":
		num := sub(div(a, kc(s.enthalpyScale)), mul(kc(s.cpAir), b))
		return single(floorD(div(num, add(kc(s.latentHeat), mul(kc(s.cpVapour), b))), c)), nil
	case "moist_air_volume":
		return single(s.volumeD(a, floorD(b, c), p)), nil
	case "t_dry_bulb_from_moist_air_volume_and_hum_ratio":
		w := floorD(b, c)
		num := mul(mul(a, kc(s.pressureFactor)), p)
		return single(sub(div(num, mul(kc(s.rDa), add(kc(1.0), mul(kc(volumeFactor), w)))), kc(s.zeroOffset))), nil
	case "moist_air_density":
		w := floorD(b, c)
		return single(div(add(kc(1.0), w), s.volumeD(a, w, p))), nil
	case "standard_atm_pressure":
		return single(mul(kc(s.stdPressure0), sub(kc(1.0), mul(kc(s.stdPressureK), a)).pow(5.2559))), nil
	case "standard_atm_temperature":
		return single(sub(kc(s.stdTemperature0), mul(kc(s.stdTemperatureK), a))), nil
	case "sea_level_pressure":
		return single(mul(a, div(b, s.scaleHeightD(b, p)).exp())), nil
	case "station_pressure":
		return single(div(a, div(b, s.scaleHeightD(b, p)).exp())), nil
	case "t_kelvin_from_t_celsius", "t_rankine_from_t_fahrenheit":
		return single(add(a, kc(s.zeroOffset))), nil
	case "t_celsius_from_t_kelvin", "t_fahrenheit_from_t_rankine":
		return single(sub(a, kc(s.zeroOffset))), nil
	case "calc_from_rel_hum", "calc_from_t_dew_point", "calc_from_t_wet_bulb":
		return s.calcD(name, a, b, p, c)
	}
	return outs{}, &Error{Kind: OutOfRange, Input: "function"}
}

// calcD is the three calc_from_* functions. Each saturation pressure is used once, so that both
// sides of a seam are never mixed.
func (s *System) calcD(name string, t, m, p dual, c *evalCtx) (outs, error) {
	pwsT := s.pwsD(t, c)
	var o outs
	for i := range o {
		o[i] = res{reason: notAnOutput}
	}
	var w dual
	var err error
	switch name {
	case "calc_from_rel_hum":
		w = wFromPw(mul(m, pwsT), p, c)
		if o[1], err = s.wbInverse(t, w, p, c); err != nil {
			return o, err
		}
		pw := pwFromW(w, p, c)
		var d dual
		if d, err = s.dewLimited(t, pw, c); err != nil {
			return o, err
		}
		o[2], o[3] = res{d: d}, res{d: m}
	case "calc_from_t_dew_point":
		pd := s.pwsD(m, c)
		w = wFromPw(pd, p, c)
		if o[1], err = s.wbInverse(t, w, p, c); err != nil {
			return o, err
		}
		o[2] = res{d: m}
		pw := pwFromW(w, p, c)
		o[3] = res{d: div(pw, pwsT)}
	default:
		w = s.wbForward(t, m, p, c)
		o[1] = res{d: m}
		pw := pwFromW(w, p, c)
		var d dual
		if d, err = s.dewLimited(t, pw, c); err != nil {
			return o, err
		}
		o[2], o[3] = res{d: d}, res{d: div(pw, pwsT)}
	}
	pw := pwFromW(w, p, c)
	ws := wFromPw(pwsT, p, c)
	wf := floorPlain(w)
	o[0], o[4] = res{d: w}, res{d: pw}
	o[5], o[6], o[7] = res{d: s.enthalpyD(t, wf)}, res{d: s.volumeD(t, wf, p)}, res{d: div(wf, ws)}
	return o, nil
}
