package psychro

import "math"

// This file ports the seam analysis of src/uncertain.rs: nearby seams, the step of the value across
// each seam, the corner (warning, std_dev u + s) and the jump (output not available).

// outcome is the analysed result of one output.
type outcome struct {
	stdDev   float64
	gradient [3]float64
	warning  *Warning
	reason   string // not empty: the output is not available
}

type analysis [8]outcome

func covFrom(sd []float64, corr [][]float64) covariance {
	var cov covariance
	for i, si := range sd {
		for j, sj := range sd {
			r := 0.0
			switch {
			case corr != nil:
				r = corr[i][j]
			case i == j:
				r = 1.0
			}
			cov[i][j] = float64(si*sj) * r
		}
	}
	return cov
}

// checkCorrelation refuses a matrix that is not symmetric, has a diagonal other than 1, or is not
// positive semidefinite (every principal minor is at least 0, within 1e-12).
func checkCorrelation(r [][]float64, n int) error {
	const tol = 1e-12
	if len(r) != n {
		return &CorrelationError{Reason: "is not square (one row for each input)"}
	}
	for i, row := range r {
		if len(row) != n {
			return &CorrelationError{Reason: "is not square (one column for each input)"}
		}
		if math.IsNaN(row[i]) || math.IsInf(row[i], 0) || math.Abs(row[i]-1.0) > tol {
			return &CorrelationError{Reason: "has a diagonal other than 1"}
		}
		for j := range i {
			if math.IsNaN(row[j]) || math.IsInf(row[j], 0) || math.IsNaN(r[j][i]) || math.IsInf(r[j][i], 0) ||
				math.Abs(row[j]-r[j][i]) > tol {
				return &CorrelationError{Reason: "is not symmetric"}
			}
			if 1.0-float64(row[j]*row[j]) < -tol {
				return &CorrelationError{Reason: "is not positive semidefinite"}
			}
		}
	}
	if n == 3 {
		det := float64(r[0][0]*(float64(r[1][1]*r[2][2])-float64(r[1][2]*r[2][1]))) -
			float64(r[0][1]*(float64(r[1][0]*r[2][2])-float64(r[1][2]*r[2][0]))) +
			float64(r[0][2]*(float64(r[1][0]*r[2][1])-float64(r[1][1]*r[2][0])))
		if det < -tol {
			return &CorrelationError{Reason: "is not positive semidefinite"}
		}
	}
	return nil
}

type indexedSite struct {
	k int
	s site
}

// nearbySites lists the seams that lie within 2 standard deviations of the nominal point; they keep
// their evaluation index so that each side can be forced on its own.
func nearbySites(c *evalCtx) []indexedSite {
	var near []indexedSite
	for k := range c.n {
		st := c.sites[k]
		if sg := c.sigma(st.q); sg > 0.0 && math.Abs(st.q.v-st.th) <= 2.0*sg {
			near = append(near, indexedSite{k, st})
		}
	}
	return near
}

type sides struct {
	stdDev   float64
	gradient [3]float64
	changed  bool
}

// combinations folds all combinations of sides into the largest full-gradient uncertainty of each output.
func (s *System) combinations(name string, x [3]float64, cov covariance, nominal *outs, near []indexedSite) [8]sides {
	var sd [8]sides
	for i, r := range nominal {
		if r.reason == "" {
			sd[i] = sides{stdDev: sigma(&cov, &r.d.g), gradient: r.d.g}
		}
	}
	for mask := 1; mask < 1<<len(near); mask++ {
		c := &evalCtx{cov: cov}
		for bit, ns := range near {
			natural := ns.s.q.v >= ns.s.th
			c.forcedSet[ns.k] = true
			c.forcedVal[ns.k] = natural
			if mask>>bit&1 == 1 {
				c.forcedVal[ns.k] = !natural
			}
		}
		combo, err := s.eval(name, x, c)
		if err != nil {
			continue
		}
		for i := range combo {
			if combo[i].reason != "" || nominal[i].reason != "" {
				continue
			}
			d, r0 := combo[i].d, nominal[i].d
			for j := range d.g {
				if d.g[j] != r0.g[j] {
					sd[i].changed = true
				}
			}
			if u := sigma(&cov, &d.g); u > sd[i].stdDev {
				sd[i].stdDev, sd[i].gradient = u, d.g
			}
		}
	}
	return sd
}

type step struct {
	value float64
	bad   bool
}

// atSeam projects the nominal point onto the seam using the covariance of the deciding quantity.
func atSeam(x [3]float64, cov *covariance, st site) [3]float64 {
	v := sigma(cov, &st.q.g)
	shift := (st.th - st.q.v) / float64(v*v)
	xs := x
	for i := range xs {
		cg := 0.0
		for j := range st.q.g {
			cg += float64(cov[i][j] * st.q.g[j])
		}
		xs[i] += float64(cg * shift)
	}
	return xs
}

func (s *System) seamSteps(name string, x [3]float64, cov covariance, near []indexedSite) [8]step {
	var steps [8]step
	for _, ns := range near {
		xs := atSeam(x, &cov, ns.s)
		at := func(upper bool) (outs, bool) {
			c := &evalCtx{cov: cov}
			c.forcedSet[ns.k], c.forcedVal[ns.k] = true, upper
			o, err := s.eval(name, xs, c)
			return o, err == nil
		}
		hi, okHi := at(true)
		lo, okLo := at(false)
		if !okHi || !okLo {
			continue
		}
		for i := range steps {
			if hi[i].reason != "" || lo[i].reason != "" {
				continue
			}
			a, b := hi[i].d, lo[i].d
			st := math.Abs(a.v - b.v)
			if st <= float64(1e-13*math.Max(math.Abs(a.v), math.Abs(b.v))) {
				st = 0.0
			}
			if math.IsNaN(st) || math.IsInf(st, 0) {
				steps[i].bad = true
			} else {
				steps[i].value = math.Max(steps[i].value, st)
			}
		}
	}
	return steps
}

// inputWarning names the first input whose nominal +/- 2 standard deviations leaves its range.
func (s *System) inputWarning(names []string, values, sd []float64) *Warning {
	for i, name := range names {
		lo, hi := s.inputRange(name)
		if sd[i] > 0.0 && (values[i]-2.0*sd[i] < lo || values[i]+2.0*sd[i] > hi) {
			return &Warning{Kind: NearLimit, Input: name}
		}
	}
	return nil
}

func (s *System) inputRange(name string) (lo, hi float64) {
	switch name {
	case "t_dry_bulb", "t_dew_point", "t_wet_bulb":
		return s.tMin, s.tMax
	case "rel_hum", "specific_hum":
		return 0.0, 1.0
	case "hum_ratio", "vap_pres", "pressure", "station_pressure", "sea_level_pressure":
		return 0.0, math.Inf(1)
	}
	return math.Inf(-1), math.Inf(1)
}

func noteWarning(c *evalCtx) *Warning {
	var w *Warning
	for _, n := range c.notes[:c.nn] {
		if sg := c.sigma(n.q); sg > 0.0 && math.Abs(n.q.v-n.th) <= 2.0*sg {
			w = &Warning{Kind: NearLimit, Input: n.name}
		}
	}
	return w
}

func outputAnalysis(r0 dual, sd sides, cov *covariance, st step, warning, seamWarning *Warning) outcome {
	u := sd.stdDev
	o := outcome{stdDev: sigma(cov, &r0.g), gradient: r0.g, warning: warning}
	if seamWarning != nil && (sd.changed || st.value > 0.0) {
		if st.bad || st.value > 0.01*u {
			o.reason = "jump: the formula changes by a step at a seam within 2 standard deviations"
			return o
		}
		o.stdDev = u + st.value
		f := 0.0
		if u > 0.0 {
			f = o.stdDev / u
		}
		for i, g := range sd.gradient {
			o.gradient[i] = g * f
		}
		if warning == nil {
			o.warning = seamWarning
		}
	}
	return o
}

// analyze propagates the uncertainty through one function after the plain call has succeeded.
func (s *System) analyze(name string, names []string, values, sd []float64, corr [][]float64) (analysis, error) {
	var out analysis
	for i, n := range names {
		if err := checkStdDev(n, sd[i]); err != nil {
			return out, err
		}
	}
	if corr != nil {
		if err := checkCorrelation(corr, len(values)); err != nil {
			return out, err
		}
	}
	cov := covFrom(sd, corr)
	var x [3]float64
	copy(x[:], values)
	c := &evalCtx{cov: cov}
	nominal, err := s.eval(name, x, c)
	if err != nil {
		return out, err
	}
	near := nearbySites(c)
	warning := s.inputWarning(names, values, sd)
	if warning == nil {
		warning = noteWarning(c)
	}
	var seamWarning *Warning
	if len(near) > 0 {
		seamWarning = &Warning{Kind: NearLimit, Input: near[0].s.name}
	}
	sidesOf := s.combinations(name, x, cov, &nominal, near)
	steps := s.seamSteps(name, x, cov, near)
	for i := range out {
		if nominal[i].reason != "" {
			out[i] = outcome{reason: nominal[i].reason}
			continue
		}
		out[i] = outputAnalysis(nominal[i].d, sidesOf[i], &cov, steps[i], warning, seamWarning)
	}
	return out, nil
}
