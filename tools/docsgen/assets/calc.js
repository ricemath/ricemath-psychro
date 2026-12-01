/* The calculator of a function page. The only script of the pages. No framework, no network:
 * the wasm module comes from assets/psychro-wasm.js (a base64 text), so a local folder works. */
(function () {
  "use strict";
  const element = document.getElementById("calc");
  const browser = /** @type {import("./psychro.js").DocsWindow} */ (window);
  if (!element || !browser.RicemathPsychro || !browser.RICEMATH_PSYCHRO_WASM_B64) return;
  const calc = element;
  var name = /** @type {string} */ (calc.getAttribute("data-function"));
  /** @type {Record<string, string>} */
  var messages = {
    out_of_range: "is outside the range the function accepts",
    inconsistent_inputs: "is not consistent with the other inputs",
    no_convergence: "gave no converged solution",
    non_finite: "is not a finite number"
  };

  /** @param {string} variant */
  function show(variant) {
    var sets = /** @type {NodeListOf<HTMLFieldSetElement>} */ (calc.querySelectorAll("fieldset[data-variant]"));
    var tables = /** @type {NodeListOf<HTMLElement>} */ (calc.querySelectorAll("[data-results]"));
    sets.forEach(function (s) { s.hidden = s.getAttribute("data-variant") !== variant; });
    tables.forEach(function (t) { t.hidden = t.getAttribute("data-results") !== variant; });
  }

  function currentVariant() {
    var picked = /** @type {HTMLInputElement | null} */ (calc.querySelector("input[name=system]:checked"));
    var first = /** @type {HTMLFieldSetElement} */ (calc.querySelector("fieldset[data-variant]"));
    return picked ? picked.value : /** @type {string} */ (first.getAttribute("data-variant"));
  }

  /** @param {number} v */
  function format(v) {
    if (!isFinite(v)) return String(v);
    return String(Number(v.toPrecision(12)));
  }

  browser.RicemathPsychro.fromBase64(browser.RICEMATH_PSYCHRO_WASM_B64).then(function (psy) {
    const form = /** @type {HTMLFormElement} */ (calc.querySelector("form"));
    const status = /** @type {HTMLElement} */ (document.getElementById("calc-status"));

    function run() {
      var variant = currentVariant();
      var set = /** @type {HTMLFieldSetElement} */ (calc.querySelector('fieldset[data-variant="' + variant + '"]'));
      /** @type {Record<string, number>} */
      var inputs = {};
      /** @type {string | null} */
      var bad = null;
      var fields = /** @type {NodeListOf<HTMLInputElement>} */ (set.querySelectorAll("input[data-name]"));
      fields.forEach(function (el) {
        var text = el.value.trim();
        var v = text === "" ? NaN : Number(text);
        if (text === "" && !bad) bad = el.getAttribute("data-name") + " is empty";
        inputs[/** @type {string} */ (el.getAttribute("data-name"))] = v;
      });
      var cells = calc.querySelectorAll('[data-results="' + variant + '"] [data-output]');
      cells.forEach(function (c) { c.textContent = ""; });
      status.className = "";
      if (bad) { status.className = "error"; status.textContent = "Input " + bad + "."; return; }
      var r = psy.call(name, variant, inputs);
      if (!r.ok) {
        status.className = "error";
        status.textContent = "Error " + r.kind + ": input " + r.input + " " + (messages[r.kind] || "was refused") + ".";
        return;
      }
      status.textContent = "Result computed.";
      var outputs = r.outputs;
      cells.forEach(function (c) {
        c.textContent = format(outputs[/** @type {string} */ (c.getAttribute("data-output"))]);
      });
    }

    form.addEventListener("submit", function (e) { e.preventDefault(); run(); });
    form.addEventListener("change", function (e) {
      if (e.target instanceof HTMLInputElement && e.target.name === "system") show(e.target.value);
      run();
    });
    calc.hidden = false;
    show(currentVariant());
    run();
  });
})();
