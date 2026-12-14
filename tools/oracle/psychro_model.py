"""High-precision oracle for the 45 psychrometric functions (validation route O).

Every function is written again from the cited equations with mpmath, 50 working digits.
It does not import, call or copy PsychroLib. What it shares with PsychroLib is the *data* that
the equations need (the coefficients and constants, listed in CONSTANTS with their source),
because those numbers are the published equations themselves.

Input values arrive as Python floats (exact binary64 values, converted to mpf without rounding).
Output values are mpf. Errors are OracleError with a kind and the name of the input, using the
error kinds of the spec format: out_of_range, inconsistent_inputs, no_convergence, non_finite.

Roots (dew point, wet bulb) are found by bisection to 1e-35 in temperature, so the 30 digits
that fixture files print are not limited by the solver.
"""

import math
from typing import Any, NoReturn

from mpmath import mp, mpf

mp.dps = 50
WORKING_DIGITS = 50
PRINTED_DIGITS = 30

Num = Any  # a float or an mpf input
Result = dict[str, Any]  # output name -> mpf

# Constants shared by both unit systems.
MIN_HUM_RATIO = mpf("1e-7")  # design point P4: the floor of the humidity ratio
EPS_RATIO = mpf("0.621945")  # ratio of molar masses of water and dry air, eqn 20
VOL_FACTOR = mpf("1.607858")  # the 1.607858 of eqn 26

# Per unit system. Strings are decimal and are converted without binary rounding.
CONSTANTS = {
    "si": {
        "zero_offset": mpf("273.15"),  # degC to K
        "r_da": mpf("287.042"),  # J kg^-1 K^-1
        "t_triple": mpf("0.01"),
        "t_freeze": mpf("0"),
        "t_min": mpf("-100"),
        "t_max": mpf("200"),
        # ln(pws) coefficients: power of T (-1 for 1/T, "ln" for ln T) -> value
        "ice": {
            -1: "-5.6745359E+03", 0: "6.3925247", 1: "-9.677843E-03", 2: "6.2215701E-07",
            3: "2.0747825E-09", 4: "-9.484024E-13", "ln": "4.1635019",
        },
        "water": {
            -1: "-5.8002206E+03", 0: "1.3914993", 1: "-4.8640239E-02", 2: "4.1764768E-05",
            3: "-1.4452093E-08", "ln": "6.5459673",
        },
        "wb_above": ("2501", "2.326", "1.006", "1.86", "4.186"),
        "wb_below": ("2830", "0.24", "1.006", "1.86", "2.1"),
        "h_dry": "1006",  # J kg^-1 per K
        "std_p0": "101325", "std_p_k": "2.25577e-05", "std_p_exp": "5.2559",
        "std_t0": "15", "std_t_k": "0.0065",
        "lapse_half": "0.0065", "h_r": "287.055", "h_g": "9.807",
    },
    "ip": {
        "zero_offset": mpf("459.67"),  # degF to degR
        "r_da": mpf("53.350"),  # ft lbf lb^-1 degR^-1
        "t_triple": mpf("32.018"),
        "t_freeze": mpf("32"),
        "t_min": mpf("-148"),
        "t_max": mpf("392"),
        "ice": {
            -1: "-1.0214165E+04", 0: "-4.8932428", 1: "-5.3765794E-03", 2: "1.9202377E-07",
            3: "3.5575832E-10", 4: "-9.0344688E-14", "ln": "4.1635019",
        },
        "water": {
            -1: "-1.0440397E+04", 0: "-1.1294650E+01", 1: "-2.7022355E-02", 2: "1.2890360E-05",
            3: "-2.4780681E-09", "ln": "6.5459673",
        },
        "wb_above": ("1093", "0.556", "0.240", "0.444", "1"),
        "wb_below": ("1220", "0.04", "0.240", "0.444", "0.48"),
        "h_dry": "0.240",
        "std_p0": "14.696", "std_p_k": "6.8754e-06", "std_p_exp": "5.2559",
        "std_t0": "59", "std_t_k": "0.00356620",
        "lapse_half": "0.0036", "h_r": "53.351", "h_g": None,
    },
}

# Exact unit conversion factors for the SI versus IP agreement route (route U).
LB = mpf("0.45359237")  # kg per lb (exact)
FT = mpf("0.3048")  # m per ft (exact)
INCH = mpf("0.0254")  # m per inch (exact)
G0 = mpf("9.80665")  # m s^-2 (exact)
PA_PER_PSI = LB * G0 / (INCH * INCH)


class OracleError(Exception):
    """An input error with its kind and the name of the input."""

    def __init__(self, kind: str, name: str) -> None:
        """Set up the model for one unit system."""
        super().__init__(f"{kind}: {name}")
        self.kind = kind
        self.name = name


def _fail(kind: str, name: str) -> NoReturn:
    """Raise an OracleError (one place for the raise sites)."""
    raise OracleError(kind, name)


def _m(x: Num) -> mpf:
    return x if isinstance(x, mpf) else mpf(x)


def _poly(c: dict, T: Num) -> mpf:
    total = mpf(0)
    for power, coef in c.items():
        v = mpf(coef)
        if power == -1:
            total += v / T
        elif power == "ln":
            total += v * mp.log(T)
        else:
            total += v * T**power
    return total


class Model:
    """The 45 functions for one unit system ("si" or "ip")."""

    def __init__(self, unit: str) -> None:
        """Set up the model for one unit system."""
        self.u = unit
        self.k = CONSTANTS[unit]
        self.ip = unit == "ip"

    # ---- helpers -------------------------------------------------------------------------
    def _check_finite(self, **kw: Num) -> None:
        for name, v in kw.items():
            if not math.isfinite(float(v)):
                _fail("non_finite", name)

    def _t_abs(self, t: Num) -> mpf:
        return _m(t) + self.k["zero_offset"]

    def _check_pressure(self, p: Num) -> None:
        if _m(p) <= 0:
            _fail("out_of_range", "pressure")

    def _check_rel_hum(self, rh: Num) -> None:
        if rh < 0 or rh > 1:
            _fail("out_of_range", "rel_hum")

    def _check_nonneg(self, v: Num, name: str) -> None:
        if v < 0:
            _fail("out_of_range", name)

    def pws(self, t: Num, name: str = "t_dry_bulb") -> mpf:
        """Saturation vapour pressure: eqn 5 and 6, switched at the triple point (P3)."""
        t = _m(t)
        if t < self.k["t_min"] or t > self.k["t_max"]:
            _fail("out_of_range", name)
        T = self._t_abs(t)
        coef = self.k["ice"] if t <= self.k["t_triple"] else self.k["water"]
        return mp.exp(_poly(coef, T))

    def pws_branch(self, t: Num, branch: str) -> mpf:
        """Saturation vapour pressure on one named branch ("ice" or "water"), no range check."""
        return mp.exp(_poly(self.k[branch], self._t_abs(t)))

    def _hum_ratio_floor(self, w: Num) -> mpf:
        return max(w, MIN_HUM_RATIO)

    def _w_from_pw(self, pw: Num, p: Num) -> mpf:
        if pw >= p:
            _fail("inconsistent_inputs", "pressure")
        return self._hum_ratio_floor(EPS_RATIO * pw / (p - pw))

    def _solve_t_from_pw(self, pw: Num) -> mpf:
        """Smallest T in the valid range with pws(T) >= pw (the triple-point step is a gap)."""
        lo, hi = self.k["t_min"], self.k["t_max"]
        for _ in range(200):
            mid = (lo + hi) / 2
            if self.pws(mid) < pw:
                lo = mid
            else:
                hi = mid
            if hi - lo < mpf("1e-36"):
                break
        return (lo + hi) / 2

    # ---- 1 to 4: temperature conversions -------------------------------------------------
    def t_rankine_from_t_fahrenheit(self, t_fahrenheit: Num) -> Result:
        """Compute t rankine from t fahrenheit."""
        self._check_finite(t_fahrenheit=t_fahrenheit)
        return {"t_rankine": _m(t_fahrenheit) + mpf("459.67")}

    def t_fahrenheit_from_t_rankine(self, t_rankine: Num) -> Result:
        """Compute t fahrenheit from t rankine."""
        self._check_finite(t_rankine=t_rankine)
        return {"t_fahrenheit": _m(t_rankine) - mpf("459.67")}

    def t_kelvin_from_t_celsius(self, t_celsius: Num) -> Result:
        """Compute t kelvin from t celsius."""
        self._check_finite(t_celsius=t_celsius)
        return {"t_kelvin": _m(t_celsius) + mpf("273.15")}

    def t_celsius_from_t_kelvin(self, t_kelvin: Num) -> Result:
        """Compute t celsius from t kelvin."""
        self._check_finite(t_kelvin=t_kelvin)
        return {"t_celsius": _m(t_kelvin) - mpf("273.15")}

    # ---- 5 to 11: vapour pressure, relative humidity, dew point --------------------------
    def sat_vap_pres(self, t_dry_bulb: Num) -> Result:
        """Compute sat vap pres."""
        self._check_finite(t_dry_bulb=t_dry_bulb)
        return {"sat_vap_pres": self.pws(t_dry_bulb)}

    def vap_pres_from_rel_hum(self, t_dry_bulb: Num, rel_hum: Num) -> Result:
        """Compute vap pres from rel hum."""
        self._check_finite(t_dry_bulb=t_dry_bulb, rel_hum=rel_hum)
        rh = _m(rel_hum)
        self._check_rel_hum(rh)
        return {"vap_pres": rh * self.pws(t_dry_bulb)}

    def rel_hum_from_vap_pres(self, t_dry_bulb: Num, vap_pres: Num) -> Result:
        """Compute rel hum from vap pres."""
        self._check_finite(t_dry_bulb=t_dry_bulb, vap_pres=vap_pres)
        pw = _m(vap_pres)
        self._check_nonneg(pw, "vap_pres")
        return {"rel_hum": pw / self.pws(t_dry_bulb)}

    def vap_pres_from_t_dew_point(self, t_dew_point: Num) -> Result:
        """Compute vap pres from t dew point."""
        self._check_finite(t_dew_point=t_dew_point)
        return {"vap_pres": self.pws(t_dew_point, "t_dew_point")}

    def vap_pres_range(self) -> tuple[mpf, mpf]:
        """Range of vap_pres in which the dew point can be solved (the upstream check)."""
        return self.pws(self.k["t_min"]), self.pws(self.k["t_max"])

    def t_dew_point_from_vap_pres(

        self,

        t_dry_bulb: Num,

        vap_pres: Num,

        _name: str = "vap_pres",

    ) -> Result:
        """Compute t dew point from vap pres."""
        self._check_finite(t_dry_bulb=t_dry_bulb, vap_pres=vap_pres)
        pw = _m(vap_pres)
        lo_p, hi_p = self.vap_pres_range()
        if pw < lo_p or pw > hi_p:
            _fail("out_of_range", _name)
        # J1 (docs/psy-8-review.md): PsychroLib starts its Newton iteration at the dry bulb and
        # calls GetSatVapPres there, which raises for a temperature outside the range.
        db = _m(t_dry_bulb)
        if db < self.k["t_min"] or db > self.k["t_max"]:
            _fail("out_of_range", "t_dry_bulb")
        t_dew = self._solve_t_from_pw(pw)
        return {"t_dew_point": min(t_dew, _m(t_dry_bulb))}

    def rel_hum_from_t_dew_point(self, t_dry_bulb: Num, t_dew_point: Num) -> Result:
        """Compute rel hum from t dew point."""
        self._check_finite(t_dry_bulb=t_dry_bulb, t_dew_point=t_dew_point)
        if _m(t_dew_point) > _m(t_dry_bulb):
            _fail("inconsistent_inputs", "t_dew_point")
        pw = self.pws(t_dew_point, "t_dew_point")
        return {"rel_hum": pw / self.pws(t_dry_bulb)}

    def t_dew_point_from_rel_hum(self, t_dry_bulb: Num, rel_hum: Num) -> Result:
        """Compute t dew point from rel hum."""
        self._check_finite(t_dry_bulb=t_dry_bulb, rel_hum=rel_hum)
        rh = _m(rel_hum)
        self._check_rel_hum(rh)
        pw = rh * self.pws(t_dry_bulb)
        return self.t_dew_point_from_vap_pres(t_dry_bulb, pw, "rel_hum")

    # ---- 12 to 17: humidity ratio ---------------------------------------------------------
    def hum_ratio_from_vap_pres(self, vap_pres: Num, pressure: Num) -> Result:
        """Compute hum ratio from vap pres."""
        self._check_finite(vap_pres=vap_pres, pressure=pressure)
        pw, p = _m(vap_pres), _m(pressure)
        self._check_nonneg(pw, "vap_pres")
        self._check_pressure(p)
        return {"hum_ratio": self._w_from_pw(pw, p)}

    def vap_pres_from_hum_ratio(self, hum_ratio: Num, pressure: Num) -> Result:
        """Compute vap pres from hum ratio."""
        self._check_finite(hum_ratio=hum_ratio, pressure=pressure)
        w, p = _m(hum_ratio), _m(pressure)
        self._check_nonneg(w, "hum_ratio")
        self._check_pressure(p)
        wb = self._hum_ratio_floor(w)
        return {"vap_pres": p * wb / (EPS_RATIO + wb)}

    def hum_ratio_from_rel_hum(self, t_dry_bulb: Num, rel_hum: Num, pressure: Num) -> Result:
        """Compute hum ratio from rel hum."""
        self._check_finite(t_dry_bulb=t_dry_bulb, rel_hum=rel_hum, pressure=pressure)
        rh = _m(rel_hum)
        self._check_rel_hum(rh)
        self._check_pressure(_m(pressure))
        pw = rh * self.pws(t_dry_bulb)
        return {"hum_ratio": self._w_from_pw(pw, _m(pressure))}

    def rel_hum_from_hum_ratio(self, t_dry_bulb: Num, hum_ratio: Num, pressure: Num) -> Result:
        """Compute rel hum from hum ratio."""
        self._check_finite(t_dry_bulb=t_dry_bulb, hum_ratio=hum_ratio, pressure=pressure)
        w = _m(hum_ratio)
        self._check_nonneg(w, "hum_ratio")
        self._check_pressure(_m(pressure))
        pw = self.vap_pres_from_hum_ratio(w, pressure)["vap_pres"]
        return {"rel_hum": pw / self.pws(t_dry_bulb)}

    def hum_ratio_from_t_dew_point(self, t_dew_point: Num, pressure: Num) -> Result:
        """Compute hum ratio from t dew point."""
        self._check_finite(t_dew_point=t_dew_point, pressure=pressure)
        self._check_pressure(_m(pressure))
        pw = self.pws(t_dew_point, "t_dew_point")
        return {"hum_ratio": self._w_from_pw(pw, _m(pressure))}

    def t_dew_point_from_hum_ratio(self, t_dry_bulb: Num, hum_ratio: Num, pressure: Num) -> Result:
        """Compute t dew point from hum ratio."""
        self._check_finite(t_dry_bulb=t_dry_bulb, hum_ratio=hum_ratio, pressure=pressure)
        w = _m(hum_ratio)
        self._check_nonneg(w, "hum_ratio")
        self._check_pressure(_m(pressure))
        pw = self.vap_pres_from_hum_ratio(w, pressure)["vap_pres"]
        return self.t_dew_point_from_vap_pres(t_dry_bulb, pw, "hum_ratio")

    # ---- 18 to 23: wet bulb ----------------------------------------------------------------
    def _sat_hum_ratio_wb(self, t_wet_bulb: Num, pressure: Num) -> mpf:
        pws = self.pws(t_wet_bulb, "t_wet_bulb")
        return self._w_from_pw(pws, _m(pressure))

    def hum_ratio_from_t_wet_bulb(self, t_dry_bulb: Num, t_wet_bulb: Num, pressure: Num) -> Result:
        """Compute hum ratio from t wet bulb."""
        self._check_finite(t_dry_bulb=t_dry_bulb, t_wet_bulb=t_wet_bulb, pressure=pressure)
        db, wb, p = _m(t_dry_bulb), _m(t_wet_bulb), _m(pressure)
        self._check_pressure(p)
        if wb > db:
            _fail("inconsistent_inputs", "t_wet_bulb")
        ws = self._sat_hum_ratio_wb(wb, p)
        key = "wb_above" if wb >= self.k["t_freeze"] else "wb_below"
        a, b, c, d, e = (mpf(x) for x in self.k[key])
        w = ((a - b * wb) * ws - c * (db - wb)) / (a + d * db - e * wb)
        return {"hum_ratio": self._hum_ratio_floor(w)}

    def _wet_bulb_equation(self, db: Num, wb: Num, ws: Num) -> mpf:
        """Eqn 33 and 35: humidity ratio from both temperatures and the wet-bulb saturated ratio."""
        key = "wb_above" if wb >= self.k["t_freeze"] else "wb_below"
        a, b, c, d, e = (mpf(x) for x in self.k[key])
        return self._hum_ratio_floor(((a - b * wb) * ws - c * (db - wb)) / (a + d * db - e * wb))

    def _wet_bulb_probe_above(self, db: Num, wb: Num, p: Num, target: Num) -> bool:
        """Test one wet-bulb bisection step: is the ratio at `wb` above `target`.

        The probe lies between the dew point and the dry bulb. Where its saturation pressure is not
        below the total pressure (hot, humid states) the saturated humidity ratio is not defined.
        PsychroLib divides by the negative difference and floors the result, so the equation gives
        the floor ("not above"); this does the same. At equal pressures the ratio is infinite
        ("above"). A probe out of the temperature range names t_dry_bulb: the probe is out of range
        only when the dry bulb is.
        """
        pws = self.pws(wb, "t_dry_bulb")
        if pws > p:
            ws = MIN_HUM_RATIO
        elif pws == p:
            return True
        else:
            ws = self._w_from_pw(pws, p)
        return self._wet_bulb_equation(db, wb, ws) > target

    def t_wet_bulb_from_hum_ratio(

        self,

        t_dry_bulb: Num,

        hum_ratio: Num,

        pressure: Num,

        _name: str = "hum_ratio",

    ) -> Result:
        """Compute t wet bulb from hum ratio."""
        self._check_finite(t_dry_bulb=t_dry_bulb, hum_ratio=hum_ratio, pressure=pressure)
        w = _m(hum_ratio)
        self._check_nonneg(w, "hum_ratio")
        self._check_pressure(_m(pressure))
        wbound = self._hum_ratio_floor(w)
        db, p = _m(t_dry_bulb), _m(pressure)
        dew = self.t_dew_point_from_hum_ratio(t_dry_bulb, wbound, pressure)["t_dew_point"]
        lo, hi = dew, db
        for _ in range(200):
            if hi - lo < mpf("1e-36"):
                break
            mid = (lo + hi) / 2
            if self._wet_bulb_probe_above(db, mid, p, wbound):
                hi = mid
            else:
                lo = mid
        return {"t_wet_bulb": (lo + hi) / 2}

    def t_wet_bulb_from_t_dew_point(

        self,

        t_dry_bulb: Num,

        t_dew_point: Num,

        pressure: Num,

    ) -> Result:
        """Compute t wet bulb from t dew point."""
        self._check_finite(t_dry_bulb=t_dry_bulb, t_dew_point=t_dew_point, pressure=pressure)
        if _m(t_dew_point) > _m(t_dry_bulb):
            _fail("inconsistent_inputs", "t_dew_point")
        w = self.hum_ratio_from_t_dew_point(t_dew_point, pressure)["hum_ratio"]
        return self.t_wet_bulb_from_hum_ratio(t_dry_bulb, w, pressure)

    def t_wet_bulb_from_rel_hum(self, t_dry_bulb: Num, rel_hum: Num, pressure: Num) -> Result:
        """Compute t wet bulb from rel hum."""
        self._check_finite(t_dry_bulb=t_dry_bulb, rel_hum=rel_hum, pressure=pressure)
        self._check_rel_hum(_m(rel_hum))
        w = self.hum_ratio_from_rel_hum(t_dry_bulb, rel_hum, pressure)["hum_ratio"]
        return self.t_wet_bulb_from_hum_ratio(t_dry_bulb, w, pressure)

    def rel_hum_from_t_wet_bulb(self, t_dry_bulb: Num, t_wet_bulb: Num, pressure: Num) -> Result:
        """Compute rel hum from t wet bulb."""
        self._check_finite(t_dry_bulb=t_dry_bulb, t_wet_bulb=t_wet_bulb, pressure=pressure)
        if _m(t_wet_bulb) > _m(t_dry_bulb):
            _fail("inconsistent_inputs", "t_wet_bulb")
        w = self.hum_ratio_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure)["hum_ratio"]
        return self.rel_hum_from_hum_ratio(t_dry_bulb, w, pressure)

    def t_dew_point_from_t_wet_bulb(

        self,

        t_dry_bulb: Num,

        t_wet_bulb: Num,

        pressure: Num,

    ) -> Result:
        """Compute t dew point from t wet bulb."""
        self._check_finite(t_dry_bulb=t_dry_bulb, t_wet_bulb=t_wet_bulb, pressure=pressure)
        if _m(t_wet_bulb) > _m(t_dry_bulb):
            _fail("inconsistent_inputs", "t_wet_bulb")
        w = self.hum_ratio_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure)["hum_ratio"]
        return self.t_dew_point_from_hum_ratio(t_dry_bulb, w, pressure)

    # ---- 24 to 25: specific humidity -------------------------------------------------------
    def specific_hum_from_hum_ratio(self, hum_ratio: Num) -> Result:
        """Compute specific hum from hum ratio."""
        self._check_finite(hum_ratio=hum_ratio)
        w = _m(hum_ratio)
        self._check_nonneg(w, "hum_ratio")
        wb = self._hum_ratio_floor(w)
        return {"specific_hum": wb / (1 + wb)}

    def hum_ratio_from_specific_hum(self, specific_hum: Num) -> Result:
        """Compute hum ratio from specific hum."""
        self._check_finite(specific_hum=specific_hum)
        q = _m(specific_hum)
        if q < 0 or q >= 1:
            _fail("out_of_range", "specific_hum")
        return {"hum_ratio": self._hum_ratio_floor(q / (1 - q))}

    # ---- 26 to 29: saturated air, degree of saturation, deficit ---------------------------
    def sat_hum_ratio(self, t_dry_bulb: Num, pressure: Num) -> Result:
        """Compute sat hum ratio."""
        self._check_finite(t_dry_bulb=t_dry_bulb, pressure=pressure)
        self._check_pressure(_m(pressure))
        return {"sat_hum_ratio": self._w_from_pw(self.pws(t_dry_bulb), _m(pressure))}

    def sat_air_enthalpy(self, t_dry_bulb: Num, pressure: Num) -> Result:
        """Compute sat air enthalpy."""
        self._check_finite(t_dry_bulb=t_dry_bulb, pressure=pressure)
        ws = self.sat_hum_ratio(t_dry_bulb, pressure)["sat_hum_ratio"]
        return {"sat_air_enthalpy": self.moist_air_enthalpy(t_dry_bulb, ws)["moist_air_enthalpy"]}

    def degree_of_saturation(self, t_dry_bulb: Num, hum_ratio: Num, pressure: Num) -> Result:
        """Compute degree of saturation."""
        self._check_finite(t_dry_bulb=t_dry_bulb, hum_ratio=hum_ratio, pressure=pressure)
        w = _m(hum_ratio)
        self._check_nonneg(w, "hum_ratio")
        ws = self.sat_hum_ratio(t_dry_bulb, pressure)["sat_hum_ratio"]
        return {"degree_of_saturation": self._hum_ratio_floor(w) / ws}

    def vapor_pressure_deficit(self, t_dry_bulb: Num, hum_ratio: Num, pressure: Num) -> Result:
        """Compute vapor pressure deficit."""
        self._check_finite(t_dry_bulb=t_dry_bulb, hum_ratio=hum_ratio, pressure=pressure)
        w = _m(hum_ratio)
        self._check_nonneg(w, "hum_ratio")
        rh = self.rel_hum_from_hum_ratio(t_dry_bulb, w, pressure)["rel_hum"]
        return {"vapor_pressure_deficit": self.pws(t_dry_bulb) * (1 - rh)}

    # ---- 30 to 38: dry and moist air --------------------------------------------------------
    def dry_air_enthalpy(self, t_dry_bulb: Num) -> Result:
        """Compute dry air enthalpy."""
        self._check_finite(t_dry_bulb=t_dry_bulb)
        return {"dry_air_enthalpy": mpf(self.k["h_dry"]) * _m(t_dry_bulb)}

    def dry_air_density(self, t_dry_bulb: Num, pressure: Num) -> Result:
        """Compute dry air density."""
        self._check_finite(t_dry_bulb=t_dry_bulb, pressure=pressure)
        p = _m(pressure)
        self._check_pressure(p)
        T = self._t_abs(t_dry_bulb)
        if self.ip:
            return {"dry_air_density": 144 * p / self.k["r_da"] / T}
        return {"dry_air_density": p / self.k["r_da"] / T}

    def dry_air_volume(self, t_dry_bulb: Num, pressure: Num) -> Result:
        """Compute dry air volume."""
        self._check_finite(t_dry_bulb=t_dry_bulb, pressure=pressure)
        p = _m(pressure)
        self._check_pressure(p)
        T = self._t_abs(t_dry_bulb)
        if self.ip:
            return {"dry_air_volume": self.k["r_da"] * T / (144 * p)}
        return {"dry_air_volume": self.k["r_da"] * T / p}

    def moist_air_enthalpy(self, t_dry_bulb: Num, hum_ratio: Num) -> Result:
        """Compute moist air enthalpy."""
        self._check_finite(t_dry_bulb=t_dry_bulb, hum_ratio=hum_ratio)
        t, w = _m(t_dry_bulb), _m(hum_ratio)
        self._check_nonneg(w, "hum_ratio")
        wb = self._hum_ratio_floor(w)
        if self.ip:
            h = mpf("0.240") * t + wb * (1061 + mpf("0.444") * t)
        else:
            h = (mpf("1.006") * t + wb * (2501 + mpf("1.86") * t)) * 1000
        return {"moist_air_enthalpy": h}

    def t_dry_bulb_from_enthalpy_and_hum_ratio(self, enthalpy: Num, hum_ratio: Num) -> Result:
        """Compute t dry bulb from enthalpy and hum ratio."""
        self._check_finite(enthalpy=enthalpy, hum_ratio=hum_ratio)
        h, w = _m(enthalpy), _m(hum_ratio)
        self._check_nonneg(w, "hum_ratio")
        wb = self._hum_ratio_floor(w)
        if self.ip:
            t = (h - 1061 * wb) / (mpf("0.240") + mpf("0.444") * wb)
        else:
            t = (h / 1000 - 2501 * wb) / (mpf("1.006") + mpf("1.86") * wb)
        return {"t_dry_bulb": t}

    def hum_ratio_from_enthalpy_and_t_dry_bulb(self, enthalpy: Num, t_dry_bulb: Num) -> Result:
        """Compute hum ratio from enthalpy and t dry bulb."""
        self._check_finite(enthalpy=enthalpy, t_dry_bulb=t_dry_bulb)
        h, t = _m(enthalpy), _m(t_dry_bulb)
        if self.ip:
            w = (h - mpf("0.240") * t) / (1061 + mpf("0.444") * t)
        else:
            w = (h / 1000 - mpf("1.006") * t) / (2501 + mpf("1.86") * t)
        return {"hum_ratio": self._hum_ratio_floor(w)}

    def moist_air_volume(self, t_dry_bulb: Num, hum_ratio: Num, pressure: Num) -> Result:
        """Compute moist air volume."""
        self._check_finite(t_dry_bulb=t_dry_bulb, hum_ratio=hum_ratio, pressure=pressure)
        w, p = _m(hum_ratio), _m(pressure)
        self._check_nonneg(w, "hum_ratio")
        self._check_pressure(p)
        wb = self._hum_ratio_floor(w)
        T = self._t_abs(t_dry_bulb)
        denom = 144 * p if self.ip else p
        return {"moist_air_volume": self.k["r_da"] * T * (1 + VOL_FACTOR * wb) / denom}

    def t_dry_bulb_from_moist_air_volume_and_hum_ratio(

        self,

        volume: Num,

        hum_ratio: Num,

        pressure: Num,

    ) -> Result:
        """Compute t dry bulb from moist air volume and hum ratio."""
        self._check_finite(volume=volume, hum_ratio=hum_ratio, pressure=pressure)
        v, w, p = _m(volume), _m(hum_ratio), _m(pressure)
        self._check_nonneg(w, "hum_ratio")
        self._check_pressure(p)
        wb = self._hum_ratio_floor(w)
        denom = 144 * p if self.ip else p
        T = v * denom / (self.k["r_da"] * (1 + VOL_FACTOR * wb))
        return {"t_dry_bulb": T - self.k["zero_offset"]}

    def moist_air_density(self, t_dry_bulb: Num, hum_ratio: Num, pressure: Num) -> Result:
        """Compute moist air density."""
        self._check_finite(t_dry_bulb=t_dry_bulb, hum_ratio=hum_ratio, pressure=pressure)
        w = _m(hum_ratio)
        self._check_nonneg(w, "hum_ratio")
        self._check_pressure(_m(pressure))
        wb = self._hum_ratio_floor(w)
        v = self.moist_air_volume(t_dry_bulb, wb, pressure)["moist_air_volume"]
        return {"moist_air_density": (1 + wb) / v}

    # ---- 39 to 42: standard atmosphere, sea level pressure ----------------------------------
    def standard_atm_pressure(self, altitude: Num) -> Result:
        """Compute standard atm pressure."""
        self._check_finite(altitude=altitude)
        base = 1 - mpf(self.k["std_p_k"]) * _m(altitude)
        if base < 0:  # PsychroLib gives 0.0 where the base is 0 and fails below it
            _fail("out_of_range", "altitude")
        return {"standard_atm_pressure": mpf(self.k["std_p0"]) * base ** mpf(self.k["std_p_exp"])}

    def standard_atm_temperature(self, altitude: Num) -> Result:
        """Compute standard atm temperature."""
        self._check_finite(altitude=altitude)
        t0, rate = mpf(self.k["std_t0"]), mpf(self.k["std_t_k"])
        return {"standard_atm_temperature": t0 - rate * _m(altitude)}

    def _scale_height(self, altitude: Num, t_dry_bulb: Num) -> mpf:
        t_col = _m(t_dry_bulb) + mpf(self.k["lapse_half"]) * _m(altitude) / 2
        T = self._t_abs(t_col)
        if self.ip:
            return mpf(self.k["h_r"]) * T
        return mpf(self.k["h_r"]) * T / mpf(self.k["h_g"])

    def sea_level_pressure(self, station_pressure: Num, altitude: Num, t_dry_bulb: Num) -> Result:
        """Compute sea level pressure."""
        self._check_finite(
            station_pressure=station_pressure, altitude=altitude, t_dry_bulb=t_dry_bulb
        )
        h = self._scale_height(altitude, t_dry_bulb)
        return {"sea_level_pressure": _m(station_pressure) * mp.exp(_m(altitude) / h)}

    def station_pressure(self, sea_level_pressure: Num, altitude: Num, t_dry_bulb: Num) -> Result:
        """Compute station pressure."""
        self._check_finite(
            sea_level_pressure=sea_level_pressure, altitude=altitude, t_dry_bulb=t_dry_bulb
        )
        h = self._scale_height(altitude, t_dry_bulb)
        return {"station_pressure": _m(sea_level_pressure) / mp.exp(_m(altitude) / h)}

    # ---- 43 to 45: bundles ---------------------------------------------------------------------
    def _bundle_tail(self, t_dry_bulb: Num, w: Num, pressure: Num) -> Result:
        return {
            "vap_pres": self.vap_pres_from_hum_ratio(w, pressure)["vap_pres"],
            "moist_air_enthalpy": self.moist_air_enthalpy(t_dry_bulb, w)["moist_air_enthalpy"],
            "moist_air_volume": self.moist_air_volume(t_dry_bulb, w, pressure)["moist_air_volume"],
            "degree_of_saturation": self.degree_of_saturation(t_dry_bulb, w, pressure)[
                "degree_of_saturation"
            ],
        }

    def calc_from_t_wet_bulb(self, t_dry_bulb: Num, t_wet_bulb: Num, pressure: Num) -> Result:
        """Compute calc from t wet bulb."""
        self._check_finite(t_dry_bulb=t_dry_bulb, t_wet_bulb=t_wet_bulb, pressure=pressure)
        w = self.hum_ratio_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure)["hum_ratio"]
        out = {
            "hum_ratio": w,
            "t_dew_point": self.t_dew_point_from_hum_ratio(t_dry_bulb, w, pressure)["t_dew_point"],
            "rel_hum": self.rel_hum_from_hum_ratio(t_dry_bulb, w, pressure)["rel_hum"],
        }
        out.update(self._bundle_tail(t_dry_bulb, w, pressure))
        return out

    def calc_from_t_dew_point(self, t_dry_bulb: Num, t_dew_point: Num, pressure: Num) -> Result:
        """Compute calc from t dew point."""
        self._check_finite(t_dry_bulb=t_dry_bulb, t_dew_point=t_dew_point, pressure=pressure)
        if _m(t_dew_point) > _m(t_dry_bulb):
            _fail("inconsistent_inputs", "t_dew_point")
        w = self.hum_ratio_from_t_dew_point(t_dew_point, pressure)["hum_ratio"]
        out = {
            "hum_ratio": w,
            "t_wet_bulb": self.t_wet_bulb_from_hum_ratio(t_dry_bulb, w, pressure)["t_wet_bulb"],
            "rel_hum": self.rel_hum_from_hum_ratio(t_dry_bulb, w, pressure)["rel_hum"],
        }
        out.update(self._bundle_tail(t_dry_bulb, w, pressure))
        return out

    def calc_from_rel_hum(self, t_dry_bulb: Num, rel_hum: Num, pressure: Num) -> Result:
        """Compute calc from rel hum."""
        self._check_finite(t_dry_bulb=t_dry_bulb, rel_hum=rel_hum, pressure=pressure)
        w = self.hum_ratio_from_rel_hum(t_dry_bulb, rel_hum, pressure)["hum_ratio"]
        out = {
            "hum_ratio": w,
            "t_wet_bulb": self.t_wet_bulb_from_hum_ratio(t_dry_bulb, w, pressure)["t_wet_bulb"],
            "t_dew_point": self.t_dew_point_from_hum_ratio(t_dry_bulb, w, pressure)["t_dew_point"],
        }
        out.update(self._bundle_tail(t_dry_bulb, w, pressure))
        return out


def evaluate(unit: str, function: str, inputs: dict[str, float]) -> tuple:
    """Run one function on `inputs` (names to floats).

    Return ("ok", outputs) or ("error", kind, name).
    """
    model = Model(unit)
    try:
        return "ok", getattr(model, function)(**inputs)
    except OracleError as err:
        name = err.name
        if name not in inputs:
            # A function names one of its own inputs (finding H1 of docs/psy-6-review.md). An error
            # about the humidity ratio between two steps names the input that carried the moisture.
            name = MOISTURE_INPUT.get(function)
            if err.name != "hum_ratio" or name is None:
                msg = f"{function}: error names {err.name!r}, which is no input"
                raise RuntimeError(msg) from err
        return "error", err.kind, name


# The input that carried the moisture, for the functions that pass a humidity ratio between steps.
MOISTURE_INPUT = {
    "calc_from_rel_hum": "rel_hum",
    "calc_from_t_dew_point": "t_dew_point",
    "calc_from_t_wet_bulb": "t_wet_bulb",
    "t_dew_point_from_t_wet_bulb": "t_wet_bulb",
    "rel_hum_from_t_wet_bulb": "t_wet_bulb",
    "t_wet_bulb_from_rel_hum": "rel_hum",
    "t_wet_bulb_from_t_dew_point": "t_dew_point",
}


def fmt(x: Num, digits: int = PRINTED_DIGITS) -> str:
    """Decimal text of an mpf with `digits` significant digits (scientific notation when needed)."""
    return mp.nstr(x, digits, min_fixed=-6, max_fixed=15, strip_zeros=False)
