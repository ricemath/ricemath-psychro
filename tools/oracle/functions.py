"""The table of the 45 functions: names, inputs, ranges, citations, routes, grids.

This table is the source of two generated things: the spec files (tools/oracle/specgen.py) and
the fixture inputs (tools/oracle/gen_fixtures.py). Upstream = PsychroLib 2.5.0 at the commit in
UPSTREAM_COMMIT. Facts in the table come from reading its Python file on 2026-11-28.

Range kinds (the second item of each input):
  T   temperature range checked by PsychroLib GetSatVapPres (directly or through a call)
  N   no range stated by the source (the spec gives a tested range)
  RH  relative humidity in [0, 1]
  NN  zero or more (checked upstream)
  Q   specific humidity in [0, 1)
  PR  pressure: no range upstream; ricemath adds the physical limit pressure > 0
  VP  vapour pressure from GetSatVapPres at the temperature-range endpoints (GetTDewPointFromVapPres
      check)
"""

UPSTREAM_COMMIT = "3066345dc8cf91bf59134147cf917f982c1fce13"
UPSTREAM_FILE = "src/python/psychrolib/__init__.py"
UPSTREAM_TESTS = ("tests/test_psychrolib_si.py", "tests/test_psychrolib_ip.py")
READ_ON = "2026-11-28"
READ_BY = "Claude agent session (row PSY-1 author)"

# ---- quantities: unit text, description, conversion SI -> IP, scale for absolute floors ----
# conv: "t" degC->degF, "p" Pa->psi, "z" m->ft, "v" m3/kg->ft3/lb, "d" kg/m3->lb/ft3,
#       "h" no pure factor (zero points differ), None same number.
QTY = {
    "t_fahrenheit": ("degF", "degF", "Temperature in degrees Fahrenheit", None, 1.0),
    "t_rankine": ("degR", "degR", "Temperature in degrees Rankine", None, 1.0),
    "t_celsius": ("degC", "degC", "Temperature in degrees Celsius", None, 1.0),
    "t_kelvin": ("K", "K", "Temperature in kelvin", None, 1.0),
    "t_dry_bulb": ("degC", "degF", "Dry-bulb temperature", "t", 1.0),
    "t_dew_point": ("degC", "degF", "Dew-point temperature", "t", 1.0),
    "t_wet_bulb": ("degC", "degF", "Wet-bulb temperature", "t", 1.0),
    "rel_hum": ("1", "1", "Relative humidity, fraction", None, 1.0),
    "hum_ratio": (
        "kg/kg",
        "lb/lb",
        "Humidity ratio, mass of water per mass of dry air",
        None,
        1e-7,
    ),
    "specific_hum": (
        "kg/kg",
        "lb/lb",
        "Specific humidity, mass of water per mass of moist air",
        None,
        1e-7,
    ),
    "vap_pres": ("Pa", "psi", "Partial pressure of water vapour in moist air", "p", 0.0),
    "pressure": ("Pa", "psi", "Total (atmospheric) pressure", "p", 0.0),
    "sat_vap_pres": ("Pa", "psi", "Saturation vapour pressure", "p", 0.0),
    "sat_hum_ratio": ("kg/kg", "lb/lb", "Humidity ratio of saturated air", None, 1e-7),
    "sat_air_enthalpy": (
        "J/kg",
        "Btu/lb",
        "Enthalpy of saturated air per mass of dry air",
        "h",
        1.0,
    ),
    "degree_of_saturation": (
        "1",
        "1",
        "Degree of saturation, humidity ratio over saturated humidity ratio",
        None,
        1.0,
    ),
    "vapor_pressure_deficit": ("Pa", "psi", "Vapour pressure deficit", "p", 1e-9),
    "dry_air_enthalpy": ("J/kg", "Btu/lb", "Enthalpy of dry air", "h", 1.0),
    "dry_air_density": ("kg/m3", "lb/ft3", "Density of dry air", "d", 0.0),
    "dry_air_volume": ("m3/kg", "ft3/lb", "Specific volume of dry air", "v", 0.0),
    "moist_air_enthalpy": ("J/kg", "Btu/lb", "Enthalpy of moist air per mass of dry air", "h", 1.0),
    "enthalpy": ("J/kg", "Btu/lb", "Enthalpy of moist air per mass of dry air", "h", 1.0),
    "moist_air_volume": (
        "m3/kg",
        "ft3/lb",
        "Specific volume of moist air per mass of dry air",
        "v",
        0.0,
    ),
    "volume": ("m3/kg", "ft3/lb", "Specific volume of moist air per mass of dry air", "v", 0.0),
    "moist_air_density": (
        "kg/m3",
        "lb/ft3",
        "Density of moist air (mass of dry air plus water per volume)",
        "d",
        0.0,
    ),
    "altitude": ("m", "ft", "Altitude above sea level", "z", 0.0),
    "standard_atm_pressure": (
        "Pa",
        "psi",
        "Pressure of the standard atmosphere at the altitude",
        "p",
        0.0,
    ),
    "standard_atm_temperature": (
        "degC",
        "degF",
        "Temperature of the standard atmosphere at the altitude",
        "t",
        1.0,
    ),
    "station_pressure": ("Pa", "psi", "Observed pressure at the station altitude", "p", 0.0),
    "sea_level_pressure": ("Pa", "psi", "Pressure reduced to sea level", "p", 0.0),
}

# The last item of each QTY entry is a floor added to |value| when a relative difference is formed
# (0.0: plain relative). It keeps a value near zero from turning rounding noise into a large ratio.

# Tested ranges for inputs with no stated range (kind N / PR): (si_min, si_max, ip_min, ip_max).
TESTED = {
    "t_fahrenheit": (None, None, -148, 392),
    "t_rankine": (None, None, 311.67, 851.67),
    "t_celsius": (-100, 200, None, None),
    "t_kelvin": (173.15, 473.15, None, None),
    "t_dry_bulb": (-100, 200, -148, 392),
    "pressure": (1000, 1000000, 0.145, 145),
    "altitude": (-500, 10000, -1000, 30000),
    "enthalpy": (-60000, 2400000, -15, 1010),
    "volume": (0.5, 1.5, 8, 25),
    "station_pressure": (30000, 110000, 4.4, 16),
    "sea_level_pressure": (30000, 110000, 4.4, 16),
}

# Grids of nominal values for fixtures (SI first, IP second).
GRID = {
    "t_fahrenheit": ([], [-40, 0, 32, 70, 200]),
    "t_rankine": ([], [419.67, 459.67, 491.67, 529.67, 659.67]),
    "t_celsius": ([-40, 0, 20, 100], []),
    "t_kelvin": ([233.15, 273.15, 293.15, 373.15], []),
    "t_dry_bulb": ([-60, -20, -5, 5, 25, 50, 85, 120], [-76, -4, 23, 41, 77, 122, 185, 248]),
    "t_dew_point": ([-70, -25, -10, 0, 10, 20, 40], [-94, -13, 14, 32, 50, 68, 104]),
    "t_wet_bulb": ([-65, -22, -6, -1, 4, 15, 30, 45], [-85, -8, 21, 30, 39, 59, 86, 113]),
    "rel_hum": ([0.05, 0.2, 0.5, 0.8, 1.0], [0.05, 0.2, 0.5, 0.8, 1.0]),
    "hum_ratio": ([1e-5, 0.0006, 0.004, 0.01, 0.02], [1e-5, 0.0006, 0.004, 0.01, 0.02]),
    "specific_hum": ([0.0001, 0.005, 0.02], [0.0001, 0.005, 0.02]),
    "vap_pres": ([5, 100, 600, 1500, 3000, 6000], [0.001, 0.015, 0.09, 0.2, 0.45, 0.9]),
    "pressure": ([60000, 95461, 101325, 120000], [8.7, 13.846, 14.696, 17.4]),
    "enthalpy": ([-20000, 0, 25000, 50000, 81316], [-5, 0, 10, 20, 42.6168]),
    "volume": ([0.8, 0.9, 0.94], [13, 14.2, 15]),
    "altitude": ([-500, 0, 500, 1000, 4000, 10000], [-1000, 0, 1000, 3000, 10000, 30000]),
    "station_pressure": ([90000, 101325], [13.1, 14.696]),
    "sea_level_pressure": ([90000, 101325], [13.1, 14.696]),
}

# Nominal values used when one input moves to an edge and the others stay put.
NOMINAL = {
    "t_dry_bulb": (25, 77),
    "t_dew_point": (10, 50),
    "t_wet_bulb": (15, 59),
    "rel_hum": (0.5, 0.5),
    "hum_ratio": (0.01, 0.01),
    "specific_hum": (0.005, 0.005),
    "vap_pres": (1500, 0.2),
    "pressure": (101325, 14.696),
    "enthalpy": (50000, 20),
    "volume": (0.9, 14.2),
    "altitude": (500, 1000),
    "station_pressure": (101325, 14.696),
    "sea_level_pressure": (101325, 14.696),
    "t_fahrenheit": (None, 70),
    "t_rankine": (None, 529.67),
    "t_celsius": (20, None),
    "t_kelvin": (293.15, None),
}

# Citation locators as written in the PsychroLib docstrings (read 2026-11-28).
ASHRAE = "ASHRAE Handbook - Fundamentals (2017), ch. 1"


def F(*args: object, **kw: object) -> dict[str, object]:
    """Build one function record from nine positional fields and optional keyword fields."""
    keys = ("name", "upstream", "cls", "summary", "inputs", "outputs", "loc", "routes", "tags")
    d: dict[str, object] = dict(zip(keys, args, strict=True))
    d.update(kw)
    return d


T, N, RH, NN, Q, PR, VP = "T", "N", "RH", "NN", "Q", "PR", "VP"
# TD: a dry bulb that PsychroLib range-checks only through the dew point (its Newton start value).
# Fixture rows for its range are made last, so that the ids of the other rows do not move (J1).
TD = "TD"

FUNCTIONS = [
    F(
        "t_rankine_from_t_fahrenheit",
        "GetTRankineFromTFahrenheit",
        "exact",
        "Convert a temperature from degrees Fahrenheit to degrees Rankine.",
        [("t_fahrenheit", N)],
        ["t_rankine"],
        ("ASHRAE", "ch. 1 section 3"),
        ["O", "X", "I:t_fahrenheit_from_t_rankine"],
        ["temperature", "conversion"],
        single="ip",
        formula=r"T_R = T_F + 459.67",
        consts_ip=[
            (
                "zero_fahrenheit_as_rankine",
                "459.67",
                (
                    "PsychroLib temperature-conversion function and ZERO_CELSIUS_AS_KELVIN or "
                    "ZERO_FAHRENHEIT_AS_RANKINE"
                ),
            )
        ],
    ),
    F(
        "t_fahrenheit_from_t_rankine",
        "GetTFahrenheitFromTRankine",
        "exact",
        "Convert a temperature from degrees Rankine to degrees Fahrenheit.",
        [("t_rankine", N)],
        ["t_fahrenheit"],
        ("ASHRAE", "ch. 1 section 3"),
        ["O", "X", "I:t_rankine_from_t_fahrenheit"],
        ["temperature", "conversion"],
        oracle_tolerance=1.7e-14,
        tolerance_note=(
            "F2: The oracle subtracts the exact decimal 459.67, while binary64 holds a nearby "
            "value; the measured route O bound is relative to |value| plus the temperature floor "
            "of 1."
        ),
        single="ip",
        formula=r"T_F = T_R - 459.67",
        consts_ip=[
            (
                "zero_fahrenheit_as_rankine",
                "459.67",
                (
                    "PsychroLib temperature-conversion function and ZERO_CELSIUS_AS_KELVIN or "
                    "ZERO_FAHRENHEIT_AS_RANKINE"
                ),
            )
        ],
    ),
    F(
        "t_kelvin_from_t_celsius",
        "GetTKelvinFromTCelsius",
        "exact",
        "Convert a temperature from degrees Celsius to kelvin.",
        [("t_celsius", N)],
        ["t_kelvin"],
        ("ASHRAE", "ch. 1 section 3"),
        ["O", "X", "I:t_celsius_from_t_kelvin"],
        ["temperature", "conversion"],
        single="si",
        formula=r"T_K = T_C + 273.15",
        consts_si=[
            (
                "zero_celsius_as_kelvin",
                "273.15",
                (
                    "PsychroLib temperature-conversion function and ZERO_CELSIUS_AS_KELVIN or "
                    "ZERO_FAHRENHEIT_AS_RANKINE"
                ),
            )
        ],
    ),
    F(
        "t_celsius_from_t_kelvin",
        "GetTCelsiusFromTKelvin",
        "exact",
        "Convert a temperature from kelvin to degrees Celsius.",
        [("t_kelvin", N)],
        ["t_celsius"],
        ("ASHRAE", "ch. 1 section 3"),
        ["O", "X", "I:t_kelvin_from_t_celsius"],
        ["temperature", "conversion"],
        oracle_tolerance=2.3e-14,
        tolerance_note=(
            "F2: The oracle subtracts the exact decimal 273.15, while binary64 holds a nearby "
            "value; the measured route O bound is relative to |value| plus the temperature floor "
            "of 1."
        ),
        single="si",
        formula=r"T_C = T_K - 273.15",
        consts_si=[
            (
                "zero_celsius_as_kelvin",
                "273.15",
                (
                    "PsychroLib temperature-conversion function and ZERO_CELSIUS_AS_KELVIN or "
                    "ZERO_FAHRENHEIT_AS_RANKINE"
                ),
            )
        ],
    ),
    F(
        "sat_vap_pres",
        "GetSatVapPres",
        "closed",
        "Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature.",
        [("t_dry_bulb", T)],
        ["sat_vap_pres"],
        ("ASHRAE", "eqn 5 and 6"),
        ["O", "X", "T", "I:t_dew_point_from_vap_pres", "M"],
        ["saturation", "vapour-pressure"],
        formula=(
            r"\ln p_{ws} = c_{-1}/T + c_0 + c_1 T + c_2 T^2 + c_3 T^3 + c_4 T^4 + c_{\ln}\ln T "
            r"\quad(\text{ice, } t \le t_{tp});\ \text{second set of coefficients over liquid "
            r"water}"
        ),
    ),
    F(
        "vap_pres_from_rel_hum",
        "GetVapPresFromRelHum",
        "closed",
        "Partial pressure of water vapour from dry-bulb temperature and relative humidity.",
        [("t_dry_bulb", T), ("rel_hum", RH)],
        ["vap_pres"],
        ("ASHRAE", "eqn 12 and 22"),
        ["O", "X", "I:rel_hum_from_vap_pres", "L:rel_hum 1 gives sat_vap_pres"],
        ["vapour-pressure", "relative-humidity"],
        formula=r"p_w = \phi\, p_{ws}(t)",
    ),
    F(
        "rel_hum_from_vap_pres",
        "GetRelHumFromVapPres",
        "closed",
        "Relative humidity from dry-bulb temperature and vapour pressure.",
        [("t_dry_bulb", T), ("vap_pres", NN)],
        ["rel_hum"],
        ("ASHRAE", "eqn 12 and 22"),
        ["O", "X", "I:vap_pres_from_rel_hum"],
        ["relative-humidity", "vapour-pressure"],
        formula=r"\phi = p_w / p_{ws}(t)",
    ),
    F(
        "vap_pres_from_t_dew_point",
        "GetVapPresFromTDewPoint",
        "closed",
        "Vapour pressure from dew-point temperature (the saturation pressure at the dew point).",
        [("t_dew_point", T)],
        ["vap_pres"],
        ("ASHRAE", "eqn 36"),
        ["O", "X", "I:t_dew_point_from_vap_pres", "C:sat_vap_pres"],
        ["vapour-pressure", "dew-point"],
        formula=r"p_w = p_{ws}(t_{dp})",
    ),
    F(
        "t_dew_point_from_vap_pres",
        "GetTDewPointFromVapPres",
        "iterative",
        "Dew-point temperature from vapour pressure, by inverting eqn 5 and 6.",
        [("t_dry_bulb", TD), ("vap_pres", VP)],
        ["t_dew_point"],
        ("ASHRAE", "eqn 5 and 6 inverted"),
        ["O", "X", "I:vap_pres_from_t_dew_point", "L:saturated air gives t_dry_bulb"],
        ["dew-point", "solver"],
        solver="dew",
        formula=r"t_{dp} = \min(t, p_{ws}^{-1}(p_w))",
    ),
    F(
        "rel_hum_from_t_dew_point",
        "GetRelHumFromTDewPoint",
        "closed",
        "Relative humidity from dry-bulb and dew-point temperatures.",
        [("t_dry_bulb", T), ("t_dew_point", T)],
        ["rel_hum"],
        ("ASHRAE", "eqn 22"),
        ["O", "X", "I:t_dew_point_from_rel_hum", "L:equal temperatures give 1"],
        ["relative-humidity", "dew-point"],
        formula=r"\phi = p_{ws}(t_{dp}) / p_{ws}(t)",
    ),
    F(
        "t_dew_point_from_rel_hum",
        "GetTDewPointFromRelHum",
        "composite",
        "Dew-point temperature from dry-bulb temperature and relative humidity.",
        [("t_dry_bulb", T), ("rel_hum", RH)],
        ["t_dew_point"],
        ("ASHRAE", "ch. 1"),
        [
            "O",
            "X",
            "I:rel_hum_from_t_dew_point",
            "C:vap_pres_from_rel_hum,t_dew_point_from_vap_pres",
        ],
        ["dew-point", "relative-humidity", "solver"],
        solver="dew",
        depends=["vap_pres_from_rel_hum", "t_dew_point_from_vap_pres"],
        formula=r"t_{dp} = \operatorname{t\_dew\_point\_from\_vap\_pres}(t,\phi p_{ws}(t))",
    ),
    F(
        "hum_ratio_from_vap_pres",
        "GetHumRatioFromVapPres",
        "closed",
        "Humidity ratio from vapour pressure and total pressure.",
        [("vap_pres", NN), ("pressure", PR)],
        ["hum_ratio"],
        ("ASHRAE", "eqn 20"),
        ["O", "X", "I:vap_pres_from_hum_ratio"],
        ["humidity-ratio", "vapour-pressure"],
        formula=r"W = \max\!\left(0.621945\,\frac{p_w}{p - p_w},\ 10^{-7}\right)",
    ),
    F(
        "vap_pres_from_hum_ratio",
        "GetVapPresFromHumRatio",
        "closed",
        "Vapour pressure from humidity ratio and total pressure.",
        [("hum_ratio", NN), ("pressure", PR)],
        ["vap_pres"],
        ("ASHRAE", "eqn 20 solved for pw"),
        ["O", "X", "I:hum_ratio_from_vap_pres"],
        ["humidity-ratio", "vapour-pressure"],
        formula=r"p_w = p\,\frac{W'}{0.621945 + W'},\quad W' = \max(W, 10^{-7})",
    ),
    F(
        "hum_ratio_from_rel_hum",
        "GetHumRatioFromRelHum",
        "composite",
        "Humidity ratio from dry-bulb temperature, relative humidity and pressure.",
        [("t_dry_bulb", T), ("rel_hum", RH), ("pressure", PR)],
        ["hum_ratio"],
        ("ASHRAE", "ch. 1"),
        [
            "O",
            "X",
            "I:rel_hum_from_hum_ratio",
            "C:vap_pres_from_rel_hum,hum_ratio_from_vap_pres",
            "M",
        ],
        ["humidity-ratio", "relative-humidity"],
        depends=["vap_pres_from_rel_hum", "hum_ratio_from_vap_pres"],
        formula=r"W = \operatorname{hum\_ratio\_from\_vap\_pres}(\phi p_{ws}(t),p)",
    ),
    F(
        "rel_hum_from_hum_ratio",
        "GetRelHumFromHumRatio",
        "composite",
        "Relative humidity from dry-bulb temperature, humidity ratio and pressure.",
        [("t_dry_bulb", T), ("hum_ratio", NN), ("pressure", PR)],
        ["rel_hum"],
        ("ASHRAE", "ch. 1"),
        ["O", "X", "I:hum_ratio_from_rel_hum", "C:vap_pres_from_hum_ratio,rel_hum_from_vap_pres"],
        ["relative-humidity", "humidity-ratio"],
        depends=["vap_pres_from_hum_ratio", "rel_hum_from_vap_pres"],
        formula=r"\phi = \operatorname{vap\_pres\_from\_hum\_ratio}(W,p)/p_{ws}(t)",
    ),
    F(
        "hum_ratio_from_t_dew_point",
        "GetHumRatioFromTDewPoint",
        "composite",
        "Humidity ratio from dew-point temperature and pressure.",
        [("t_dew_point", T), ("pressure", PR)],
        ["hum_ratio"],
        ("ASHRAE", "eqn 13"),
        ["O", "X", "I:t_dew_point_from_hum_ratio", "C:sat_vap_pres,hum_ratio_from_vap_pres"],
        ["humidity-ratio", "dew-point"],
        depends=["sat_vap_pres", "hum_ratio_from_vap_pres"],
        formula=r"W = \operatorname{hum\_ratio\_from\_vap\_pres}(p_{ws}(t_{dp}),p)",
    ),
    F(
        "t_dew_point_from_hum_ratio",
        "GetTDewPointFromHumRatio",
        "composite",
        "Dew-point temperature from dry-bulb temperature, humidity ratio and pressure.",
        [("t_dry_bulb", TD), ("hum_ratio", NN), ("pressure", PR)],
        ["t_dew_point"],
        ("ASHRAE", "ch. 1"),
        [
            "O",
            "X",
            "I:hum_ratio_from_t_dew_point",
            "C:vap_pres_from_hum_ratio,t_dew_point_from_vap_pres",
        ],
        ["dew-point", "humidity-ratio", "solver"],
        solver="dew",
        depends=["vap_pres_from_hum_ratio", "t_dew_point_from_vap_pres"],
        formula=(
            r"t_{dp} = \operatorname{t\_dew\_point\_from\_vap\_pres}(t,"
            r"\operatorname{vap\_pres\_from\_hum\_ratio}(W,p))"
        ),
    ),
    F(
        "hum_ratio_from_t_wet_bulb",
        "GetHumRatioFromTWetBulb",
        "closed",
        "Humidity ratio from dry-bulb and wet-bulb temperatures and pressure.",
        [("t_dry_bulb", N), ("t_wet_bulb", T), ("pressure", PR)],
        ["hum_ratio"],
        ("ASHRAE", "eqn 33 and 35"),
        ["O", "X", "I:t_wet_bulb_from_hum_ratio", "L:equal temperatures give sat_hum_ratio"],
        ["humidity-ratio", "wet-bulb"],
        oracle_tolerance=2.5e-12,
        tolerance_note=(
            "F3: The wet-bulb equation amplifies saturation-pressure rounding about 400 times; the "
            "measured route O bound is relative to |value| plus the humidity-ratio floor of 1e-7."
        ),
        limit_note=(
            "F9: Equal wet- and dry-bulb temperatures give sat_hum_ratio only for liquid-water "
            "states (at or above 0 degC / 32 degF); below freezing, equation 35 differs by about "
            "2e-4 relative at -57 degC, so the direct limit test excludes those states and fixture "
            "rows check the equation instead."
        ),
        formula=(
            r"W = \frac{(a - b\,t^*)\,W_s^* - c\,(t - t^*)}{a + d\,t - e\,t^*}\quad\text{(two "
            r"coefficient sets, switched at the freezing point of } t^*)"
        ),
    ),
    F(
        "t_wet_bulb_from_hum_ratio",
        "GetTWetBulbFromHumRatio",
        "iterative",
        (
            "Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, by "
            "solving eqn 33 and 35."
        ),
        [("t_dry_bulb", TD), ("hum_ratio", NN), ("pressure", PR)],
        ["t_wet_bulb"],
        ("ASHRAE", "eqn 33 and 35 solved for t*"),
        ["O", "X", "I:hum_ratio_from_t_wet_bulb", "L:saturated air gives t_dry_bulb", "M"],
        ["wet-bulb", "humidity-ratio", "solver"],
        solver="wet",
        depends=["hum_ratio_from_t_wet_bulb", "t_dew_point_from_hum_ratio"],
        formula=(
            r"\operatorname{hum\_ratio\_from\_t\_wet\_bulb}(t,t^*,p)=\max(W,10^{-7}),\quad t^*\le t"
        ),
    ),
    F(
        "t_wet_bulb_from_t_dew_point",
        "GetTWetBulbFromTDewPoint",
        "composite",
        "Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure.",
        [("t_dry_bulb", TD), ("t_dew_point", T), ("pressure", PR)],
        ["t_wet_bulb"],
        ("ASHRAE", "ch. 1"),
        [
            "O",
            "X",
            "I:t_dew_point_from_t_wet_bulb",
            "C:hum_ratio_from_t_dew_point,t_wet_bulb_from_hum_ratio",
        ],
        ["wet-bulb", "dew-point", "solver"],
        solver="wet",
        depends=["hum_ratio_from_t_dew_point", "t_wet_bulb_from_hum_ratio"],
        formula=(
            r"t^* = \operatorname{t\_wet\_bulb\_from\_hum\_ratio}(t,"
            r"\operatorname{hum\_ratio\_from\_t\_dew\_point}(t_{dp},p),p)"
        ),
    ),
    F(
        "t_wet_bulb_from_rel_hum",
        "GetTWetBulbFromRelHum",
        "composite",
        "Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure.",
        [("t_dry_bulb", T), ("rel_hum", RH), ("pressure", PR)],
        ["t_wet_bulb"],
        ("ASHRAE", "ch. 1"),
        [
            "O",
            "X",
            "I:rel_hum_from_t_wet_bulb",
            "C:hum_ratio_from_rel_hum,t_wet_bulb_from_hum_ratio",
            "L:rel_hum 1 gives t_dry_bulb",
        ],
        ["wet-bulb", "relative-humidity", "solver"],
        solver="wet",
        depends=["hum_ratio_from_rel_hum", "t_wet_bulb_from_hum_ratio"],
        formula=(
            r"t^* = \operatorname{t\_wet\_bulb\_from\_hum\_ratio}(t,"
            r"\operatorname{hum\_ratio\_from\_rel\_hum}(t,\phi,p),p)"
        ),
    ),
    F(
        "rel_hum_from_t_wet_bulb",
        "GetRelHumFromTWetBulb",
        "composite",
        "Relative humidity from dry-bulb and wet-bulb temperatures and pressure.",
        [("t_dry_bulb", T), ("t_wet_bulb", T), ("pressure", PR)],
        ["rel_hum"],
        ("ASHRAE", "ch. 1"),
        [
            "O",
            "X",
            "I:t_wet_bulb_from_rel_hum",
            "C:hum_ratio_from_t_wet_bulb,rel_hum_from_hum_ratio",
        ],
        ["relative-humidity", "wet-bulb"],
        depends=["hum_ratio_from_t_wet_bulb", "rel_hum_from_hum_ratio"],
        formula=(
            r"\phi = \operatorname{rel\_hum\_from\_hum\_ratio}(t,"
            r"\operatorname{hum\_ratio\_from\_t\_wet\_bulb}(t,t^*,p),p)"
        ),
    ),
    F(
        "t_dew_point_from_t_wet_bulb",
        "GetTDewPointFromTWetBulb",
        "composite",
        "Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure.",
        [("t_dry_bulb", TD), ("t_wet_bulb", T), ("pressure", PR)],
        ["t_dew_point"],
        ("ASHRAE", "ch. 1"),
        [
            "O",
            "X",
            "I:t_wet_bulb_from_t_dew_point",
            "C:hum_ratio_from_t_wet_bulb,t_dew_point_from_hum_ratio",
        ],
        ["dew-point", "wet-bulb", "solver"],
        oracle_tolerance=1.1e-9,
        numerical_abs_si=1.1e-9,
        tolerance_note=(
            "F4: Tiny humidity ratios make the dew-point chain ill-conditioned, amplifying "
            "wet-bulb rounding; the measured route O bound is 1.1e-9 K (IP differences multiplied "
            "by 5/9)."
        ),
        solver="dew",
        depends=["hum_ratio_from_t_wet_bulb", "t_dew_point_from_hum_ratio"],
        formula=(
            r"t_{dp} = \operatorname{t\_dew\_point\_from\_hum\_ratio}(t,"
            r"\operatorname{hum\_ratio\_from\_t\_wet\_bulb}(t,t^*,p),p)"
        ),
    ),
    F(
        "specific_hum_from_hum_ratio",
        "GetSpecificHumFromHumRatio",
        "closed",
        "Specific humidity (water per mass of moist air) from humidity ratio.",
        [("hum_ratio", NN)],
        ["specific_hum"],
        ("ASHRAE", "eqn 9b"),
        ["O", "X", "I:hum_ratio_from_specific_hum"],
        ["humidity-ratio", "specific-humidity"],
        formula=r"q = \frac{W'}{1 + W'},\quad W' = \max(W, 10^{-7})",
    ),
    F(
        "hum_ratio_from_specific_hum",
        "GetHumRatioFromSpecificHum",
        "closed",
        "Humidity ratio from specific humidity.",
        [("specific_hum", Q)],
        ["hum_ratio"],
        ("ASHRAE", "eqn 9b solved for humidity ratio"),
        ["O", "X", "I:specific_hum_from_hum_ratio"],
        ["humidity-ratio", "specific-humidity"],
        formula=r"W = \max\!\left(\frac{q}{1 - q},\ 10^{-7}\right)",
    ),
    F(
        "sat_hum_ratio",
        "GetSatHumRatio",
        "closed",
        "Humidity ratio of saturated air from dry-bulb temperature and pressure.",
        [("t_dry_bulb", T), ("pressure", PR)],
        ["sat_hum_ratio"],
        ("ASHRAE", "eqn 36 solved for W"),
        ["O", "X", "T", "C:sat_vap_pres,hum_ratio_from_vap_pres"],
        ["saturation", "humidity-ratio"],
        formula=r"W_s = \max\!\left(0.621945\,\frac{p_{ws}}{p - p_{ws}},\ 10^{-7}\right)",
    ),
    F(
        "sat_air_enthalpy",
        "GetSatAirEnthalpy",
        "composite",
        "Enthalpy of saturated air from dry-bulb temperature and pressure.",
        [("t_dry_bulb", T), ("pressure", PR)],
        ["sat_air_enthalpy"],
        ("ASHRAE", "ch. 1"),
        ["O", "X", "T", "C:sat_hum_ratio,moist_air_enthalpy"],
        ["saturation", "enthalpy"],
        depends=["sat_hum_ratio", "moist_air_enthalpy"],
        formula=r"h_s = \operatorname{moist\_air\_enthalpy}(t,\operatorname{sat\_hum\_ratio}(t,p))",
    ),
    F(
        "degree_of_saturation",
        "GetDegreeOfSaturation",
        "closed",
        (
            "Degree of saturation: humidity ratio over the humidity ratio of saturated air at the "
            "same temperature and pressure."
        ),
        [("t_dry_bulb", T), ("hum_ratio", NN), ("pressure", PR)],
        ["degree_of_saturation"],
        ("ASHRAE2009", "ch. 1 eqn 12"),
        ["O", "X", "L:saturated air gives 1", "C:sat_hum_ratio"],
        ["saturation", "humidity-ratio"],
        formula=r"\mu = W' / W_s",
    ),
    F(
        "vapor_pressure_deficit",
        "GetVaporPressureDeficit",
        "closed",
        "Vapour pressure deficit: saturation pressure minus actual vapour pressure.",
        [("t_dry_bulb", T), ("hum_ratio", NN), ("pressure", PR)],
        ["vapor_pressure_deficit"],
        ("OKE", "eqn 2.13a"),
        ["O", "X", "L:saturated air gives 0", "C:sat_vap_pres,rel_hum_from_hum_ratio"],
        ["vapour-pressure", "deficit"],
        limit_tolerance=2.5e-6,
        limit_note=(
            "F5: Cancellation in pws - pw near saturation gives a measured route L bound of 2.5e-6 "
            "relative to |value| plus the pressure-deficit floor of 1e-9 (about 2.5e-15 absolute "
            "near zero)."
        ),
        formula=r"\mathrm{VPD} = p_{ws}(t)\,(1 - \phi) = p_{ws} - p_w",
    ),
    F(
        "dry_air_enthalpy",
        "GetDryAirEnthalpy",
        "closed",
        "Enthalpy of dry air from dry-bulb temperature.",
        [("t_dry_bulb", N)],
        ["dry_air_enthalpy"],
        ("ASHRAE", "eqn 28"),
        ["O", "X", "T"],
        ["enthalpy", "dry-air"],
        formula=(
            r"h_{da} = c\, t \quad (c = 1006\ \mathrm{J\,kg^{-1}K^{-1}}\ \text{SI},\ 0.240\ "
            r"\mathrm{Btu\,lb^{-1}\,^\circ F^{-1}}\ \text{IP})"
        ),
    ),
    F(
        "dry_air_density",
        "GetDryAirDensity",
        "closed",
        "Density of dry air from dry-bulb temperature and pressure.",
        [("t_dry_bulb", N), ("pressure", PR)],
        ["dry_air_density"],
        ("ASHRAE", "ch. 1 (notes eqn 14 and 1)"),
        ["O", "X", "T", "I:dry_air_volume"],
        ["density", "dry-air"],
        formula=r"\rho_{da} = p / (R_{da}\,T)\quad(\text{IP: } 144\,p / (R_{da}\,T))",
    ),
    F(
        "dry_air_volume",
        "GetDryAirVolume",
        "closed",
        "Specific volume of dry air from dry-bulb temperature and pressure.",
        [("t_dry_bulb", N), ("pressure", PR)],
        ["dry_air_volume"],
        ("ASHRAE", "ch. 1 (notes eqn 14 and 1)"),
        ["O", "X", "T", "I:dry_air_density"],
        ["volume", "dry-air"],
        formula=r"v_{da} = R_{da}\,T / p\quad(\text{IP: } R_{da}\,T / (144\,p))",
    ),
    F(
        "moist_air_enthalpy",
        "GetMoistAirEnthalpy",
        "closed",
        "Enthalpy of moist air per mass of dry air.",
        [("t_dry_bulb", N), ("hum_ratio", NN)],
        ["moist_air_enthalpy"],
        ("ASHRAE", "eqn 30"),
        [
            "O",
            "X",
            "I:t_dry_bulb_from_enthalpy_and_hum_ratio,hum_ratio_from_enthalpy_and_t_dry_bulb",
            "M",
        ],
        ["enthalpy", "moist-air"],
        formula=(
            r"h = 1.006\,t + W'\,(2501 + 1.86\,t)\ \text{(kJ/kg, then} \times 1000)\quad(\text{IP: "
            r"} 0.240\,t + W'(1061 + 0.444\,t))"
        ),
    ),
    F(
        "t_dry_bulb_from_enthalpy_and_hum_ratio",
        "GetTDryBulbFromEnthalpyAndHumRatio",
        "closed",
        "Dry-bulb temperature from moist-air enthalpy and humidity ratio.",
        [("enthalpy", N), ("hum_ratio", NN)],
        ["t_dry_bulb"],
        ("ASHRAE", "eqn 30 solved for temperature"),
        ["O", "X", "I:moist_air_enthalpy"],
        ["enthalpy", "moist-air", "temperature"],
        formula=(
            r"t = \frac{h/1000 - 2501\,W'}{1.006 + 1.86\,W'}\quad(\text{IP: } (h - 1061\,W')"
            r"/(0.240 + 0.444\,W'))"
        ),
    ),
    F(
        "hum_ratio_from_enthalpy_and_t_dry_bulb",
        "GetHumRatioFromEnthalpyAndTDryBulb",
        "closed",
        "Humidity ratio from moist-air enthalpy and dry-bulb temperature.",
        [("enthalpy", N), ("t_dry_bulb", N)],
        ["hum_ratio"],
        ("ASHRAE", "eqn 30 solved for humidity ratio"),
        ["O", "X", "I:moist_air_enthalpy"],
        ["enthalpy", "moist-air", "humidity-ratio"],
        formula=(
            r"W = \max\!\left(\frac{h/1000 - 1.006\,t}{2501 + 1.86\,t},\ 10^{-7}\right)"
            r"\quad(\text{IP: } (h - 0.240\,t)/(1061 + 0.444\,t))"
        ),
    ),
    F(
        "moist_air_volume",
        "GetMoistAirVolume",
        "closed",
        "Specific volume of moist air per mass of dry air.",
        [("t_dry_bulb", N), ("hum_ratio", NN), ("pressure", PR)],
        ["moist_air_volume"],
        ("ASHRAE", "eqn 26"),
        ["O", "X", "I:t_dry_bulb_from_moist_air_volume_and_hum_ratio", "M"],
        ["volume", "moist-air"],
        formula=r"v = R_{da}\,T\,(1 + 1.607858\,W') / p\quad(\text{IP: divide by } 144\,p)",
    ),
    F(
        "t_dry_bulb_from_moist_air_volume_and_hum_ratio",
        "GetTDryBulbFromMoistAirVolumeAndHumRatio",
        "closed",
        "Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure.",
        [("volume", N), ("hum_ratio", NN), ("pressure", PR)],
        ["t_dry_bulb"],
        ("ASHRAE", "eqn 26 solved for temperature"),
        ["O", "X", "I:moist_air_volume"],
        ["volume", "moist-air", "temperature"],
        formula=(
            r"T = \frac{v\,p}{R_{da}\,(1 + 1.607858\,W')},\quad t = T - 273.15\quad(\text{IP: } "
            r"144\,p\,v,\ T_F = T_R - 459.67)"
        ),
    ),
    F(
        "moist_air_density",
        "GetMoistAirDensity",
        "closed",
        "Density of moist air: mass of dry air plus water per volume.",
        [("t_dry_bulb", N), ("hum_ratio", NN), ("pressure", PR)],
        ["moist_air_density"],
        ("ASHRAE", "eqn 11"),
        ["O", "X", "C:moist_air_volume"],
        ["density", "moist-air"],
        formula=r"\rho = (1 + W') / v",
    ),
    F(
        "standard_atm_pressure",
        "GetStandardAtmPressure",
        "closed",
        "Pressure of the standard atmosphere at an altitude.",
        [("altitude", N)],
        ["standard_atm_pressure"],
        ("ASHRAE", "eqn 3"),
        ["O", "X", "T"],
        ["atmosphere", "pressure"],
        formula=(
            r"p = 101325\,(1 - 2.25577\times10^{-5} z)^{5.2559}\quad(\text{IP: } 14.696\,(1 - "
            r"6.8754\times10^{-6} z)^{5.2559})"
        ),
    ),
    F(
        "standard_atm_temperature",
        "GetStandardAtmTemperature",
        "closed",
        "Temperature of the standard atmosphere at an altitude.",
        [("altitude", N)],
        ["standard_atm_temperature"],
        ("ASHRAE", "eqn 4"),
        ["O", "X", "T"],
        ["atmosphere", "temperature"],
        formula=r"t = 15 - 0.0065\,z\quad(\text{IP: } 59 - 0.00356620\,z)",
    ),
    F(
        "sea_level_pressure",
        "GetSeaLevelPressure",
        "closed",
        "Sea-level pressure from station pressure, altitude and dry-bulb temperature.",
        [("station_pressure", N), ("altitude", N), ("t_dry_bulb", N)],
        ["sea_level_pressure"],
        ("HESS", "ch. 6.5; Stull ch. 1"),
        ["O", "X", "I:station_pressure"],
        ["atmosphere", "pressure"],
        formula=(
            r"p_0 = p_s \exp(z / H),\ H = 287.055\,T_{col}/9.807,\ t_{col} = t + 0.0065\,"
            r"z/2\quad(\text{IP: } H = 53.351\,T_{col},\ t_{col} = t + 0.0036\,z/2)"
        ),
    ),
    F(
        "station_pressure",
        "GetStationPressure",
        "closed",
        (
            "Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse "
            "of sea_level_pressure)."
        ),
        [("sea_level_pressure", N), ("altitude", N), ("t_dry_bulb", N)],
        ["station_pressure"],
        ("HESS", "see GetSeaLevelPressure"),
        ["O", "X", "I:sea_level_pressure"],
        ["atmosphere", "pressure"],
        formula=r"p_s = p_0 \exp(-z / H)",
    ),
    F(
        "calc_from_t_wet_bulb",
        "CalcPsychrometricsFromTWetBulb",
        "bundle",
        "All main properties from dry-bulb temperature, wet-bulb temperature and pressure.",
        [("t_dry_bulb", TD), ("t_wet_bulb", T), ("pressure", PR)],
        [
            "hum_ratio",
            "t_dew_point",
            "rel_hum",
            "vap_pres",
            "moist_air_enthalpy",
            "moist_air_volume",
            "degree_of_saturation",
        ],
        ("NONE", ""),
        [
            "O",
            "X",
            (
                "C:hum_ratio_from_t_wet_bulb,t_dew_point_from_hum_ratio,rel_hum_from_hum_ratio,"
                "vap_pres_from_hum_ratio,moist_air_enthalpy,moist_air_volume,degree_of_saturation"
            ),
        ],
        ["bundle"],
        solver="dew",
        depends=[
            "hum_ratio_from_t_wet_bulb",
            "t_dew_point_from_hum_ratio",
            "rel_hum_from_hum_ratio",
            "vap_pres_from_hum_ratio",
            "moist_air_enthalpy",
            "moist_air_volume",
            "degree_of_saturation",
        ],
        formula=(
            r"W=\operatorname{hum\_ratio\_from\_t\_wet\_bulb}(t,t^*,p);\quad "
            r"t\_dew\_point=\operatorname{t\_dew\_point\_from\_hum\_ratio}(t,W,p);\quad "
            r"rel\_hum=\operatorname{rel\_hum\_from\_hum\_ratio}(t,W,p);\quad "
            r"vap\_pres=\operatorname{vap\_pres\_from\_hum\_ratio}(W,p);\quad "
            r"moist\_air\_enthalpy=\operatorname{moist\_air\_enthalpy}(t,W);\quad "
            r"moist\_air\_volume=\operatorname{moist\_air\_volume}(t,W,p);\quad "
            r"degree\_of\_saturation=\operatorname{degree\_of\_saturation}(t,W,p)"
        ),
    ),
    F(
        "calc_from_t_dew_point",
        "CalcPsychrometricsFromTDewPoint",
        "bundle",
        "All main properties from dry-bulb temperature, dew-point temperature and pressure.",
        [("t_dry_bulb", T), ("t_dew_point", T), ("pressure", PR)],
        [
            "hum_ratio",
            "t_wet_bulb",
            "rel_hum",
            "vap_pres",
            "moist_air_enthalpy",
            "moist_air_volume",
            "degree_of_saturation",
        ],
        ("NONE", ""),
        [
            "O",
            "X",
            (
                "C:hum_ratio_from_t_dew_point,t_wet_bulb_from_hum_ratio,rel_hum_from_hum_ratio,"
                "vap_pres_from_hum_ratio,moist_air_enthalpy,moist_air_volume,degree_of_saturation"
            ),
        ],
        ["bundle"],
        solver="wet",
        depends=[
            "hum_ratio_from_t_dew_point",
            "t_wet_bulb_from_hum_ratio",
            "rel_hum_from_hum_ratio",
            "vap_pres_from_hum_ratio",
            "moist_air_enthalpy",
            "moist_air_volume",
            "degree_of_saturation",
        ],
        formula=(
            r"W=\operatorname{hum\_ratio\_from\_t\_dew\_point}(t,t_{dp},p);\quad "
            r"t\_wet\_bulb=\operatorname{t\_wet\_bulb\_from\_hum\_ratio}(t,W,p);\quad "
            r"rel\_hum=\operatorname{rel\_hum\_from\_hum\_ratio}(t,W,p);\quad "
            r"vap\_pres=\operatorname{vap\_pres\_from\_hum\_ratio}(W,p);\quad "
            r"moist\_air\_enthalpy=\operatorname{moist\_air\_enthalpy}(t,W);\quad "
            r"moist\_air\_volume=\operatorname{moist\_air\_volume}(t,W,p);\quad "
            r"degree\_of\_saturation=\operatorname{degree\_of\_saturation}(t,W,p)"
        ),
    ),
    F(
        "calc_from_rel_hum",
        "CalcPsychrometricsFromRelHum",
        "bundle",
        "All main properties from dry-bulb temperature, relative humidity and pressure.",
        [("t_dry_bulb", T), ("rel_hum", RH), ("pressure", PR)],
        [
            "hum_ratio",
            "t_wet_bulb",
            "t_dew_point",
            "vap_pres",
            "moist_air_enthalpy",
            "moist_air_volume",
            "degree_of_saturation",
        ],
        ("NONE", ""),
        [
            "O",
            "X",
            (
                "C:hum_ratio_from_rel_hum,t_wet_bulb_from_hum_ratio,t_dew_point_from_hum_ratio,"
                "vap_pres_from_hum_ratio,moist_air_enthalpy,moist_air_volume,degree_of_saturation"
            ),
        ],
        ["bundle"],
        solver="wet",
        depends=[
            "hum_ratio_from_rel_hum",
            "t_wet_bulb_from_hum_ratio",
            "t_dew_point_from_hum_ratio",
            "vap_pres_from_hum_ratio",
            "moist_air_enthalpy",
            "moist_air_volume",
            "degree_of_saturation",
        ],
        formula=(
            r"W=\operatorname{hum\_ratio\_from\_rel\_hum}(t,\phi,p);\quad "
            r"t\_wet\_bulb=\operatorname{t\_wet\_bulb\_from\_hum\_ratio}(t,W,p);\quad "
            r"t\_dew\_point=\operatorname{t\_dew\_point\_from\_hum\_ratio}(t,W,p);\quad "
            r"rel\_hum=\operatorname{rel\_hum\_from\_hum\_ratio}(t,W,p);\quad "
            r"vap\_pres=\operatorname{vap\_pres\_from\_hum\_ratio}(W,p);\quad "
            r"moist\_air\_enthalpy=\operatorname{moist\_air\_enthalpy}(t,W);\quad "
            r"moist\_air\_volume=\operatorname{moist\_air\_volume}(t,W,p);\quad "
            r"degree\_of\_saturation=\operatorname{degree\_of\_saturation}(t,W,p)"
        ),
    ),
]

BY_NAME = {f["name"]: f for f in FUNCTIONS}
assert len(FUNCTIONS) == 45
assert len(BY_NAME) == 45

# Flags from reading the upstream code (not derived automatically).
FLOOR = {  # the humidity ratio is floored at 1e-7 (design point P4)
    "hum_ratio_from_vap_pres",
    "vap_pres_from_hum_ratio",
    "hum_ratio_from_rel_hum",
    "rel_hum_from_hum_ratio",
    "hum_ratio_from_t_dew_point",
    "t_dew_point_from_hum_ratio",
    "hum_ratio_from_t_wet_bulb",
    "t_wet_bulb_from_hum_ratio",
    "t_wet_bulb_from_t_dew_point",
    "t_wet_bulb_from_rel_hum",
    "rel_hum_from_t_wet_bulb",
    "t_dew_point_from_t_wet_bulb",
    "specific_hum_from_hum_ratio",
    "hum_ratio_from_specific_hum",
    "sat_hum_ratio",
    "sat_air_enthalpy",
    "degree_of_saturation",
    "vapor_pressure_deficit",
    "moist_air_enthalpy",
    "t_dry_bulb_from_enthalpy_and_hum_ratio",
    "hum_ratio_from_enthalpy_and_t_dry_bulb",
    "moist_air_volume",
    "t_dry_bulb_from_moist_air_volume_and_hum_ratio",
    "moist_air_density",
    "calc_from_t_wet_bulb",
    "calc_from_t_dew_point",
    "calc_from_rel_hum",
}
USES_PWS = {
    "sat_vap_pres",
    "vap_pres_from_rel_hum",
    "rel_hum_from_vap_pres",
    "vap_pres_from_t_dew_point",
    "t_dew_point_from_vap_pres",
    "rel_hum_from_t_dew_point",
    "t_dew_point_from_rel_hum",
    "hum_ratio_from_rel_hum",
    "rel_hum_from_hum_ratio",
    "hum_ratio_from_t_dew_point",
    "t_dew_point_from_hum_ratio",
    "hum_ratio_from_t_wet_bulb",
    "t_wet_bulb_from_hum_ratio",
    "t_wet_bulb_from_t_dew_point",
    "t_wet_bulb_from_rel_hum",
    "rel_hum_from_t_wet_bulb",
    "t_dew_point_from_t_wet_bulb",
    "sat_hum_ratio",
    "sat_air_enthalpy",
    "degree_of_saturation",
    "vapor_pressure_deficit",
    "calc_from_t_wet_bulb",
    "calc_from_t_dew_point",
    "calc_from_rel_hum",
}
USES_WB_BRANCH = {
    "hum_ratio_from_t_wet_bulb",
    "t_wet_bulb_from_hum_ratio",
    "t_wet_bulb_from_t_dew_point",
    "t_wet_bulb_from_rel_hum",
    "rel_hum_from_t_wet_bulb",
    "t_dew_point_from_t_wet_bulb",
    "calc_from_t_wet_bulb",
    "calc_from_t_dew_point",
    "calc_from_rel_hum",
}
# Functions that carry the table values of the PsychroLib tests (route T).
TABLE_FUNCS = {
    "sat_vap_pres",
    "sat_hum_ratio",
    "sat_air_enthalpy",
    "dry_air_enthalpy",
    "dry_air_density",
    "dry_air_volume",
    "standard_atm_pressure",
    "standard_atm_temperature",
}
# Origin text per (test function, upstream function) is set in gen_fixtures.py from the comments
# that PsychroLib puts above its tests.
TABLE_ORIGINS = {
    "GetSatVapPres": "ASHRAE Handbook (2017) ch. 1, table 3, as carried by the PsychroLib tests",
    "GetSatHumRatio": "ASHRAE Handbook (2017) ch. 1, table 2, as carried by the PsychroLib tests",
    ("GetSatAirEnthalpy"): (
        "ASHRAE Handbook (2017) ch. 1, table 2, as carried by the PsychroLib tests"
    ),
    ("GetDryAirEnthalpy"): (
        "ASHRAE Handbook (2017) ch. 1, table 2, as carried by the PsychroLib tests"
    ),
    "GetDryAirVolume": "ASHRAE Handbook (2017) ch. 1, table 2, as carried by the PsychroLib tests",
    ("GetDryAirDensity"): (
        "ASHRAE Handbook (2017) ch. 1, table 2, as carried by the PsychroLib tests (reciprocal of "
        "the volume)"
    ),
    ("GetStandardAtmPressure"): (
        "ASHRAE Handbook (2017) ch. 1, table 1, as carried by the PsychroLib tests"
    ),
    ("GetStandardAtmTemperature"): (
        "ASHRAE Handbook (2017) ch. 1, table 1, as carried by the PsychroLib tests"
    ),
}
