import { load } from "../../wasm/js/psychro.js";
import { setEngine, setErrorFactory, type ExcelErrorCode } from "./engine.ts";
import * as comfort from "./comfort.ts";
import * as comfortU from "./comfort_uncertain.ts";
import * as plain from "./functions.ts";
import * as proc from "./process.ts";
import * as uncertain from "./uncertain.ts";
const functions = { ...plain, ...uncertain, ...comfort, ...comfortU, ...proc };

// The few Office.js names this page uses; no typings package is needed.
type ErrorCode = "invalidNumber" | "notAvailable" | "invalidValue";
declare const Office: { onReady: (callback: () => void) => Promise<unknown> };
declare const CustomFunctions: {
  associate: (id: string, fn: (...args: number[]) => unknown) => void;
  Error: new (code: ErrorCode, message?: string) => Error;
};

const codes: Record<ExcelErrorCode, ErrorCode> = {
  "#NUM!": "invalidNumber",
  "#N/A": "notAvailable",
  "#VALUE!": "invalidValue",
};

// One map: custom function id (upper case) to the exported function of the same name.
export const functionMap: Readonly<Record<string, (...args: number[]) => unknown>> =
  Object.fromEntries(
    Object.entries(functions).map(([name, fn]) => [
      name.toUpperCase(),
      fn as (...args: number[]) => unknown,
    ]),
  );

async function start(): Promise<void> {
  // The module sits next to the page.
  const response = await fetch("ricemath_psychro_wasm.wasm");
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory((code, message) => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(functionMap)) CustomFunctions.associate(id, fn);
}

// Outside Excel (tests) there is no Office object, so nothing starts.
if (typeof Office !== "undefined") void Office.onReady(() => void start());
