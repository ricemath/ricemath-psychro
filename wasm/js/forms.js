/* The forms `name_f32` and `name_ratio` of the functions, added to the tables of the loaded module.
 * wasm/js/forms-table.js (written by tools/gen_wasm_forms.py from docs/number-forms.tsv) says which
 * function has which form; this file holds the rules, one time for all functions.
 */
"use strict";

import { PsychroError } from "./psychro.js";
import { FORMS } from "./forms-table.js";

const LIMIT = 2n ** 63n;
const OUT_OF_RANGE = 1;

/**
 * @param {string} fn
 * @param {string} text
 * @returns {PsychroError}
 */
function refuse(fn, text) {
  return new PsychroError(OUT_OF_RANGE, "out_of_range", "", fn, "", text);
}

/** @param {bigint} a @param {bigint} b @returns {bigint} */
function gcd(a, b) {
  a = a < 0n ? -a : a;
  b = b < 0n ? -b : b;
  while (b !== 0n) [a, b] = [b, a % b];
  return a;
}

/**
 * An exact fraction with a positive denominator, or null for a zero denominator.
 * @typedef {{ num: bigint, den: bigint } | null} Fraction
 * @param {bigint} num
 * @param {bigint} den
 * @returns {Fraction}
 */
function fraction(num, den) {
  if (den === 0n) return null;
  const g = gcd(num, den) * (den < 0n ? -1n : 1n);
  return { num: num / g, den: den / g };
}

/** @param {Fraction} x @param {Fraction} y @returns {Fraction} */
const add = (x, y) => (x && y ? fraction(x.num * y.den + y.num * x.den, x.den * y.den) : null);
/** @param {Fraction} x @param {Fraction} y @returns {Fraction} */
const sub = (x, y) => (x && y ? fraction(x.num * y.den - y.num * x.den, x.den * y.den) : null);
/** @param {Fraction} x @param {Fraction} y @returns {Fraction} */
const mul = (x, y) => (x && y ? fraction(x.num * y.num, x.den * y.den) : null);
/** @param {Fraction} x @param {Fraction} y @returns {Fraction} */
const div = (x, y) => (x && y ? fraction(x.num * y.den, x.den * y.num) : null);
/** @param {bigint} n @returns {Fraction} */
const whole = (n) => ({ num: n, den: 1n });

/**
 * One input as an exact fraction: a `bigint` or `{ num, den }` with `bigint` parts, in the range of 64-bit integers.
 * @param {unknown} value
 * @param {string} fn
 * @param {string} name
 * @returns {Fraction}
 */
function exactInput(value, fn, name) {
  /** @type {bigint} */
  let num;
  /** @type {bigint} */
  let den = 1n;
  if (typeof value === "bigint") {
    num = value;
  } else if (typeof value === "object" && value !== null && typeof Reflect.get(value, "num") === "bigint" && typeof Reflect.get(value, "den") === "bigint") {
    num = Reflect.get(value, "num");
    den = Reflect.get(value, "den");
  } else {
    throw new TypeError(`${fn}: input ${name} must be a bigint or { num, den } with bigint parts`);
  }
  for (const part of [num, den]) {
    if (part < -LIMIT || part >= LIMIT) throw refuse(fn, `input ${name} is not in the range of a 64-bit integer`);
  }
  if (den === 0n) throw refuse(fn, `input ${name} has a denominator of 0`);
  return fraction(num, den);
}

/**
 * The nearest `number` of an exact fraction. A whole number that `number` cannot hold is refused, not rounded.
 * @param {NonNullable<Fraction>} x
 * @param {string} fn
 * @param {string} name
 * @returns {number}
 */
function nearest(x, fn, name) {
  if (x.den === 1n) {
    const n = Number(x.num);
    if (BigInt(n) !== x.num) throw refuse(fn, `input ${name} is a whole number that f64 cannot hold`);
    return n;
  }
  const negative = x.num < 0n;
  const top = negative ? -x.num : x.num;
  // 130 more bits than the denominator keep 64 or more bits of the quotient; a sticky bit keeps the rounding right.
  const shift = BigInt(Math.max(0, 130 + x.den.toString(2).length - top.toString(2).length));
  const q = (top << shift) / x.den;
  const sticky = (top << shift) % x.den === 0n ? 0n : 1n;
  const value = Number((q << 1n) | sticky) * 2 ** -(Number(shift) + 1);
  return negative ? -value : value;
}

/**
 * @param {number | readonly number[]} result
 * @param {string} fn
 * @returns {number | readonly number[]}
 */
function single(result, fn) {
  /** @param {number} x @returns {number} */
  const narrow = (x) => {
    const y = Math.fround(x);
    if (!Number.isFinite(y) && Number.isFinite(x)) throw refuse(fn, "the result does not fit in f32");
    return y;
  };
  return typeof result === "number" ? narrow(result) : Object.freeze(result.map(narrow));
}

/**
 * @param {Record<string, any>} entry
 * @param {(...args: any[]) => any} plain
 * @returns {Record<string, (...args: any[]) => any>}
 */
function formsOf(entry, plain) {
  /** @type {Record<string, (...args: any[]) => any>} */
  const made = {};
  const fn = entry.name;
  if (entry.f32) {
    made[fn + "_f32"] = (/** @type {number[]} */ ...args) => {
      for (const a of args) if (typeof a !== "number") throw new TypeError(`${fn}_f32: input is not a number`);
      const narrowed = args.map(Math.fround);
      if (narrowed.some((x, i) => !Number.isFinite(x) && Number.isFinite(args[i]))) {
        throw refuse(fn, "an input does not fit in f32");
      }
      return single(plain(...narrowed), fn);
    };
  }
  if (entry.ratio !== "") {
    made[fn + "_ratio"] = (...args) => {
      const names = entry.params ?? args.map((_, i) => "#" + (i + 1));
      const parts = args.map((a, i) => exactInput(a, fn, names[i]));
      if (entry.ratio === "exact") {
        const a = Object.fromEntries(names.map((/** @type {string} */ n, /** @type {number} */ i) => [n, parts[i]]));
        const x = entry.exact(a);
        if (x === null) throw refuse(fn, "division by 0 in the exact result");
        if (x.num < -LIMIT || x.num >= LIMIT || x.den >= LIMIT) throw refuse(fn, "the exact result does not fit in 64-bit parts");
        return Object.freeze({ num: x.num, den: x.den });
      }
      return plain(...parts.map((p, i) => nearest(/** @type {NonNullable<Fraction>} */ (p), fn, String(names[i]))));
    };
  }
  return made;
}

/**
 * @param {Readonly<Record<string, any>>} table
 * @param {string} group
 * @param {string} variant
 * @returns {Readonly<Record<string, any>>}
 */
function extend(table, group, variant) {
  const list = FORMS(add, sub, mul, div, whole).filter(
    (/** @type {any} */ e) => e.group === group && (e.variant === "" || e.variant === variant),
  );
  const out = { ...table };
  for (const entry of list) {
    if (typeof table[entry.name] === "function") Object.assign(out, formsOf(entry, table[entry.name]));
  }
  return Object.freeze(out);
}

/**
 * The loaded module with the forms added to `f64.si`, `f64.ip`, `comfort`, `process.si` and `process.ip`.
 * @param {any} psychro
 * @returns {any}
 */
export function withForms(psychro) {
  return Object.freeze({
    ...psychro,
    f64: Object.freeze({ si: extend(psychro.f64.si, "f64", "si"), ip: extend(psychro.f64.ip, "f64", "ip") }),
    comfort: extend(psychro.comfort, "comfort", ""),
    process: Object.freeze({ si: extend(psychro.process.si, "process", "si"), ip: extend(psychro.process.ip, "process", "ip") }),
  });
}

/** The entries of the table, for the coverage test. */
export const FORM_LIST = FORMS(add, sub, mul, div, whole);
