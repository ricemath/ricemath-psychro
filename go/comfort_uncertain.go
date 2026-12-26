package psychro

import (
	"math"

	"ricemath.com/psychro/internal/libm"
)

// The comfort indices and the air processes for numbers with an uncertainty. These functions port
// the _u functions of ricemath_psychro::comfort and ricemath_psychro::process. The inputs are
// independent. The value is the value of the plain function; the standard deviation is first order.

// fitCheck refuses a fit uncertainty that is negative or not finite.
func fitCheck(fit float64) error {
	if math.IsNaN(fit) || math.IsInf(fit, 0) || fit < 0 {
		return &StdDevError{Input: "fit_uncertainty"}
	}
	return nil
}

// packComfort builds the result: the standard deviation is the quadrature sum of the fit and of
// each (derivative * standard deviation).
func packComfort(value float64, grad [2]float64, sd [2]float64, fit float64) Result {
	variance := fit * fit
	for i := range grad {
		variance += float64(float64(grad[i]*grad[i])*sd[i]) * sd[i]
	}
	return Result{Value: value, StdDev: libm.Pow(variance, 0.5), Grad: grad[:]}
}

func heatIndexFGrad(t, rh float64) (dt, dh float64) {
	r := rh * 100.0
	dt = 2.049_015_23 - float64(0.224_755_41*r) - float64(2.0*0.006_837_83*t)
	dt += float64(float64(2.0*0.001_228_74*t) * r)
	dt += float64(float64(0.000_852_82*r) * r)
	dt -= float64(float64(float64(2.0*0.000_001_99*t)*r) * r)
	dr := 10.143_331_27 - float64(0.224_755_41*t) - float64(2.0*0.054_817_17*r)
	dr += float64(float64(0.001_228_74*t) * t)
	dr += float64(float64(2.0*0.000_852_82*t) * r)
	dr -= float64(float64(float64(2.0*0.000_001_99*t)*t) * r)
	return dt, dr * 100.0
}

func heatIndexCGrad(t, rh float64) (dt, dh float64) {
	const (
		c2 = 1.611_394_11
		c3 = 2.338_548_838_89
		c4 = -0.146_116_05
		c5 = -0.012_308_094
		c6 = -0.016_424_827_777_8
		c7 = 2.211_732e-3
		c8 = 7.2546e-4
		c9 = -3.582e-6
	)
	r := rh * 100.0
	dt = c2
	dt += float64(c4 * r)
	dt += float64(float64(2.0*c5) * t)
	dt += float64(float64(float64(2.0*c7)*t) * r)
	dt += float64(float64(c8*r) * r)
	dt += float64(float64(float64(float64(2.0*c9)*t)*r) * r)
	dr := c3
	dr += float64(c4 * t)
	dr += float64(float64(2.0*c6) * r)
	dr += float64(float64(c7*t) * t)
	dr += float64(float64(float64(2.0*c8)*t) * r)
	dr += float64(float64(float64(float64(2.0*c9)*t)*t) * r)
	return dt, dr * 100.0
}

// windChillRawGrad gives the partial derivatives of the degF wind chill formula.
func windChillRawGrad(t, v float64) (dt, dv float64) {
	p := libm.Pow(v, 0.16)
	dt = 0.6215 + float64(0.4275*p)
	dv = float64(float64(0.16*p)/v) * (float64(0.4275*t) - 35.75)
	return dt, dv
}

// HeatIndexFU is HeatIndexF with an uncertainty. fitUncertainty (degF, 0 for none) is added in quadrature.
// Errors: those of HeatIndexF; a *StdDevError for a bad fitUncertainty.
func HeatIndexFU(tF, relHum Measured, fitUncertainty float64) (Result, error) {
	if err := fitCheck(fitUncertainty); err != nil {
		return Result{}, err
	}
	v, err := HeatIndexF(tF.Value, relHum.Value)
	if err != nil {
		return Result{}, err
	}
	dt, dh := heatIndexFGrad(tF.Value, relHum.Value)
	return packComfort(v, [2]float64{dt, dh}, [2]float64{tF.StdDev, relHum.StdDev}, fitUncertainty), nil
}

// HeatIndexCU is HeatIndexC with an uncertainty. fitUncertainty is in degC.
// Errors: as HeatIndexFU, with the errors of HeatIndexC.
func HeatIndexCU(tC, relHum Measured, fitUncertainty float64) (Result, error) {
	if err := fitCheck(fitUncertainty); err != nil {
		return Result{}, err
	}
	v, err := HeatIndexC(tC.Value, relHum.Value)
	if err != nil {
		return Result{}, err
	}
	dt, dh := heatIndexCGrad(tC.Value, relHum.Value)
	return packComfort(v, [2]float64{dt, dh}, [2]float64{tC.StdDev, relHum.StdDev}, fitUncertainty), nil
}

// WindChillFU is WindChillF with an uncertainty (degF and mph). fitUncertainty is in degF.
// Errors: as HeatIndexFU, with the errors of WindChillF.
func WindChillFU(tF, vMph Measured, fitUncertainty float64) (Result, error) {
	if err := fitCheck(fitUncertainty); err != nil {
		return Result{}, err
	}
	v, err := WindChillF(tF.Value, vMph.Value)
	if err != nil {
		return Result{}, err
	}
	dt, dv := windChillRawGrad(tF.Value, vMph.Value)
	return packComfort(v, [2]float64{dt, dv}, [2]float64{tF.StdDev, vMph.StdDev}, fitUncertainty), nil
}

// WindChillCU is WindChillC with an uncertainty (degC and km/h). fitUncertainty is in degC.
// Errors: as HeatIndexFU, with the errors of WindChillC.
func WindChillCU(tC, vKmh Measured, fitUncertainty float64) (Result, error) {
	if err := fitCheck(fitUncertainty); err != nil {
		return Result{}, err
	}
	v, err := WindChillC(tC.Value, vKmh.Value)
	if err != nil {
		return Result{}, err
	}
	dt, dv := windChillRawGrad(cToF(tC.Value), vKmh.Value/mphInKmh)
	return packComfort(v, [2]float64{dt, dv / mphInKmh / 1.8}, [2]float64{tC.StdDev, vKmh.StdDev}, fitUncertainty), nil
}

// humidexVapourSlope gives the derivative of the humidex vapour pressure by the dew point.
func humidexVapourSlope(dewC float64) float64 {
	td := dewC + kelvinZero
	e := humidexVapour(dewC)
	return float64(e*5417.7530) / float64(td*td)
}

// HumidexU is Humidex with an uncertainty (air temperature and dew point in degC).
// fitUncertainty is in the unit of the humidex. Errors: as HeatIndexFU, with the errors of Humidex.
func HumidexU(tC, dewPointC Measured, fitUncertainty float64) (Result, error) {
	if err := fitCheck(fitUncertainty); err != nil {
		return Result{}, err
	}
	v, err := Humidex(tC.Value, dewPointC.Value)
	if err != nil {
		return Result{}, err
	}
	dd := 0.5555 * humidexVapourSlope(dewPointC.Value)
	return packComfort(v, [2]float64{1.0, dd}, [2]float64{tC.StdDev, dewPointC.StdDev}, fitUncertainty), nil
}

// HumidexFromRHU is HumidexFromRH with an uncertainty (degC and a fraction). The derivatives of the
// dew point come from the relation p_ws(Td) = relHum * p_ws(t).
// Errors: as HeatIndexFU, with the errors of HumidexFromRH.
func HumidexFromRHU(tC, relHum Measured, fitUncertainty float64) (Result, error) {
	if err := fitCheck(fitUncertainty); err != nil {
		return Result{}, err
	}
	v, err := HumidexFromRH(tC.Value, relHum.Value)
	if err != nil {
		return Result{}, err
	}
	dew, err := SI.TDewPointFromRelHum(tC.Value, relHum.Value)
	if err != nil {
		return Result{}, err
	}
	dew = math.Min(dew, tC.Value)
	const h = 1e-3
	slope := func(x float64) (float64, error) {
		r, e := SI.SatVapPresU(Measured{Value: x, StdDev: h})
		return r.StdDev / h, e
	}
	pT, err := slope(tC.Value)
	if err != nil {
		return Result{}, err
	}
	pDew, err := slope(dew)
	if err != nil {
		return Result{}, err
	}
	pwsT, err := SI.SatVapPres(tC.Value)
	if err != nil {
		return Result{}, err
	}
	dewByT := relHum.Value * pT / pDew
	dewByRH := pwsT / pDew
	de := 0.5555 * humidexVapourSlope(dew)
	return packComfort(v,
		[2]float64{1.0 + float64(de*dewByT), float64(de * dewByRH)},
		[2]float64{tC.StdDev, relHum.StdDev}, fitUncertainty), nil
}

// MixResultU is MixResult with an uncertainty for each number.
type MixResultU struct {
	DryAirFlow, TDryBulb, HumRatio, Enthalpy, RelHum Result
	Fog                                              bool
}

// CoilLoadsU is CoilLoads with an uncertainty for each number.
type CoilLoadsU struct {
	CondensateFlow, Total, Sensible, Latent, SensibleHeatRatio Result
}

// propagateCentral gives the centre and the standard deviations of k outputs from the inputs by
// central differences of f (step 1e-6 of the input, at least 1e-8). The inputs are independent.
func propagateCentral(x []Measured, k int, f func(v []float64) ([]float64, error)) (centre, sd []float64, err error) {
	v := make([]float64, len(x))
	for i, m := range x {
		if err = checkStdDev("", m.StdDev); err != nil {
			return nil, nil, err
		}
		v[i] = m.Value
	}
	if centre, err = f(v); err != nil {
		return nil, nil, err
	}
	variance := make([]float64, k)
	for i, m := range x {
		if m.StdDev <= 0 {
			continue
		}
		step := math.Max(math.Abs(m.Value)*1e-6, 1e-8)
		up, down := append([]float64(nil), v...), append([]float64(nil), v...)
		up[i] += step
		down[i] -= step
		a, errA := f(up)
		if errA != nil {
			return nil, nil, errA
		}
		b, errB := f(down)
		if errB != nil {
			return nil, nil, errB
		}
		for j := 0; j < k; j++ {
			d := float64((a[j]-b[j])/(2.0*step)) * m.StdDev
			variance[j] += float64(d * d)
		}
	}
	sd = make([]float64, k)
	for j := range sd {
		sd[j] = math.Sqrt(variance[j])
	}
	return centre, sd, nil
}

func uncertainResult(value, sd float64) Result { return Result{Value: value, StdDev: sd} }

// MixStreamsU is MixStreams with a standard uncertainty for each input (first order, central
// differences). The pressure is exact. Errors: those of MixStreams; a *StdDevError.
func (s *System) MixStreamsU(m1, t1, w1, m2, t2, w2 Measured, pressure float64) (MixResultU, error) {
	f := func(v []float64) ([]float64, error) {
		r, err := s.MixStreams(v[0], v[1], v[2], v[3], v[4], v[5], pressure)
		if err != nil {
			return nil, err
		}
		return []float64{r.DryAirFlow, r.TDryBulb, r.HumRatio, r.Enthalpy, r.RelHum}, nil
	}
	c, sd, err := propagateCentral([]Measured{m1, t1, w1, m2, t2, w2}, 5, f)
	if err != nil {
		return MixResultU{}, err
	}
	plain, err := s.MixStreams(m1.Value, t1.Value, w1.Value, m2.Value, t2.Value, w2.Value, pressure)
	if err != nil {
		return MixResultU{}, err
	}
	return MixResultU{
		DryAirFlow: uncertainResult(c[0], sd[0]), TDryBulb: uncertainResult(c[1], sd[1]),
		HumRatio: uncertainResult(c[2], sd[2]), Enthalpy: uncertainResult(c[3], sd[3]),
		RelHum: uncertainResult(c[4], sd[4]), Fog: plain.Fog,
	}, nil
}

// CoilLoadsU is CoilLoads with a standard uncertainty for each input (first order, central
// differences). Errors: those of CoilLoads; a *StdDevError.
func (s *System) CoilLoadsU(m, tIn, wIn, tOut, wOut, tCondensate Measured) (CoilLoadsU, error) {
	f := func(v []float64) ([]float64, error) {
		c, err := s.CoilLoads(v[0], v[1], v[2], v[3], v[4], v[5])
		if err != nil {
			return nil, err
		}
		return []float64{c.CondensateFlow, c.Total, c.Sensible, c.Latent, c.SensibleHeatRatio}, nil
	}
	c, sd, err := propagateCentral([]Measured{m, tIn, wIn, tOut, wOut, tCondensate}, 5, f)
	if err != nil {
		return CoilLoadsU{}, err
	}
	return CoilLoadsU{
		CondensateFlow: uncertainResult(c[0], sd[0]), Total: uncertainResult(c[1], sd[1]),
		Sensible: uncertainResult(c[2], sd[2]), Latent: uncertainResult(c[3], sd[3]),
		SensibleHeatRatio: uncertainResult(c[4], sd[4]),
	}, nil
}
