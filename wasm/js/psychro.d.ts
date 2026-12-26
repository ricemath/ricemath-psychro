export declare const CODE: {
  readonly OK: 0;
  readonly OUT_OF_RANGE: 1;
  readonly INCONSISTENT_INPUTS: 2;
  readonly NO_CONVERGENCE: 3;
  readonly NON_FINITE: 4;
  readonly UNKNOWN_FUNCTION: 100;
  readonly UNKNOWN_VARIANT: 101;
};

export declare class PsychroError extends Error {
  name: "PsychroError";
  code: number;
  kind: string;
  input: string;
  fn: string;
  variant: string;
  constructor(code: number, kind: string, input: string, fn: string, variant: string);
}

/** With no argument, loads the psychro.wasm file packaged next to psychro.js. */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<Psychro>;

export type Variant = "si" | "ip";

export type FunctionName =
  | "calc_from_rel_hum"
  | "calc_from_t_dew_point"
  | "calc_from_t_wet_bulb"
  | "degree_of_saturation"
  | "dry_air_density"
  | "dry_air_enthalpy"
  | "dry_air_volume"
  | "hum_ratio_from_enthalpy_and_t_dry_bulb"
  | "hum_ratio_from_rel_hum"
  | "hum_ratio_from_specific_hum"
  | "hum_ratio_from_t_dew_point"
  | "hum_ratio_from_t_wet_bulb"
  | "hum_ratio_from_vap_pres"
  | "moist_air_density"
  | "moist_air_enthalpy"
  | "moist_air_volume"
  | "rel_hum_from_hum_ratio"
  | "rel_hum_from_t_dew_point"
  | "rel_hum_from_t_wet_bulb"
  | "rel_hum_from_vap_pres"
  | "sat_air_enthalpy"
  | "sat_hum_ratio"
  | "sat_vap_pres"
  | "sea_level_pressure"
  | "specific_hum_from_hum_ratio"
  | "standard_atm_pressure"
  | "standard_atm_temperature"
  | "station_pressure"
  | "t_celsius_from_t_kelvin"
  | "t_dew_point_from_hum_ratio"
  | "t_dew_point_from_rel_hum"
  | "t_dew_point_from_t_wet_bulb"
  | "t_dew_point_from_vap_pres"
  | "t_dry_bulb_from_enthalpy_and_hum_ratio"
  | "t_dry_bulb_from_moist_air_volume_and_hum_ratio"
  | "t_fahrenheit_from_t_rankine"
  | "t_kelvin_from_t_celsius"
  | "t_rankine_from_t_fahrenheit"
  | "t_wet_bulb_from_hum_ratio"
  | "t_wet_bulb_from_rel_hum"
  | "t_wet_bulb_from_t_dew_point"
  | "vap_pres_from_hum_ratio"
  | "vap_pres_from_rel_hum"
  | "vap_pres_from_t_dew_point"
  | "vapor_pressure_deficit";

export interface FunctionInfo {
  readonly index: number;
  readonly name: FunctionName;
  readonly inputs: readonly string[];
  readonly outputs: readonly string[];
  readonly variants: readonly Variant[];
}

export type Inputs = Readonly<Record<string, number>>;

export type Outputs = Readonly<Record<string, number>>;

export type F64Functions = {
  readonly [Name in FunctionName]: (...inputs: number[]) =>
    Name extends `calc_from_${string}` ? readonly number[] : number;
};

export type F64Engine = {
  readonly si: Omit<F64Functions, "t_rankine_from_t_fahrenheit" | "t_fahrenheit_from_t_rankine">;
  readonly ip: Omit<F64Functions, "t_kelvin_from_t_celsius" | "t_celsius_from_t_kelvin">;
};

export type ComfortName =
  | "heat_index_f"
  | "heat_index_c"
  | "heat_index_f_or_air"
  | "heat_index_c_or_air"
  | "heat_index_in_fitted_range"
  | "wind_chill_f"
  | "wind_chill_c"
  | "wind_chill_f_or_air"
  | "wind_chill_c_or_air"
  | "humidex"
  | "humidex_from_rh"
  | "humidex_band";

/** Comfort indices: positional f64 inputs, one number. No unit variant: the name tells the unit. */
export type ComfortFunctions = {
  readonly [Name in ComfortName]: (...inputs: number[]) => number;
};

export type ProcessRowName = "mix_streams" | "coil_loads" | "humidify_steam" | "humidify_adiabatic" | "coil_bypass";

export type ProcessNumberName =
  | "mix_fraction_for_temperature"
  | "mix_fraction_for_humidity"
  | "sensible_heat"
  | "bypass_factor_of"
  | "dry_air_mass_flow";

/** Air processes by unit system, named as the C functions without the `_si` or `_ip` suffix. A process with several outputs gives an array in output order (`mix_streams`: the last value `fog` is 1 or 0). */
export type ProcessFunctions = {
  readonly [Name in ProcessNumberName]: (...inputs: number[]) => number;
} & {
  readonly [Name in ProcessRowName]: (...inputs: number[]) => readonly number[];
};

/** A measured number: a value and its standard deviation (0 when omitted). */
export type MeasuredInput = number | { readonly value: number; readonly stdDev?: number };

/** One output with its standard deviation. */
export interface UncertainValue {
  readonly value: number;
  readonly stdDev: number;
}

/** The comfort indices with an uncertainty: two measured inputs and a plain `fit_uncertainty`. */
export type ComfortUncertainFunctions = {
  readonly [Name in "heat_index_f_u" | "heat_index_c_u" | "wind_chill_f_u" | "wind_chill_c_u" | "humidex_u" | "humidex_from_rh_u"]: (
    a: MeasuredInput,
    b: MeasuredInput,
    fitUncertainty: number,
  ) => UncertainValue;
};

/** The two air processes with an uncertainty. `fog` is 1 or 0 with a standard deviation of 0. */
export interface ProcessUncertainFunctions {
  mix_streams_u(
    m1: MeasuredInput, t1: MeasuredInput, w1: MeasuredInput,
    m2: MeasuredInput, t2: MeasuredInput, w2: MeasuredInput,
    pressure: number,
  ): Readonly<Record<"dry_air_flow" | "t_dry_bulb" | "hum_ratio" | "enthalpy" | "rel_hum" | "fog", UncertainValue>>;
  coil_loads_u(
    m: MeasuredInput, tIn: MeasuredInput, wIn: MeasuredInput,
    tOut: MeasuredInput, wOut: MeasuredInput, tCondensate: MeasuredInput,
  ): Readonly<Record<"condensate_flow" | "total" | "sensible" | "latent" | "sensible_heat_ratio", UncertainValue>>;
}

/** The state of moist air from `air_state`. SI units: degC, Pa, kg, m3 and J. */
export interface AirState {
  readonly t_dry_bulb: number;
  readonly pressure: number;
  readonly rel_hum: number;
  readonly hum_ratio: number;
  readonly specific_hum: number;
  readonly t_wet_bulb: number;
  readonly t_dew_point: number;
  readonly vap_pres: number;
  readonly vapor_pressure_deficit: number;
  readonly enthalpy: number;
  readonly volume: number;
  readonly density: number;
  readonly degree_of_saturation: number;
}

/** The input of `air_state`: exactly one of `rel_hum` (fraction), `t_dew_point` or `t_wet_bulb` (degC). */
export type AirStateInput = {
  readonly t_dry_bulb: number;
  readonly pressure: number;
} & (
  | { readonly rel_hum: number; readonly t_dew_point?: never; readonly t_wet_bulb?: never }
  | { readonly t_dew_point: number; readonly rel_hum?: never; readonly t_wet_bulb?: never }
  | { readonly t_wet_bulb: number; readonly rel_hum?: never; readonly t_dew_point?: never }
);

export interface Psychro {
  /** The whole state of moist air in one call. Throws `PsychroError` for a value out of range and `TypeError` when not exactly one second value is given. */
  air_state(input: AirStateInput): AirState;
  readonly f64: F64Engine;
  readonly comfort: ComfortFunctions;
  readonly process: { readonly si: ProcessFunctions; readonly ip: ProcessFunctions };
  readonly uncertain: ComfortUncertainFunctions & ProcessUncertainFunctions;
  readonly exports: WebAssembly.Exports;
  readonly names: readonly FunctionName[];
  readonly functions: Readonly<Record<FunctionName, FunctionInfo>>;
  has(name: string, variant: string): boolean;
  call(name: FunctionName, variant: Variant, inputs: Inputs): Outputs;
  call32(name: FunctionName, variant: Variant, inputs: Inputs): Outputs;
}
