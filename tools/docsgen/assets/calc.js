/* The calculator of a function page. The only script of the pages. No framework, no network:
 * the wasm module comes from assets/psychro-wasm.js (a base64 text), so a local folder works. */
(function () {
  "use strict";
  var calc = document.getElementById("calc");
  if (!calc || !window.RicemathPsychro || !window.RICEMATH_PSYCHRO_WASM_B64) return;
  var name = calc.getAttribute("data-function");
  var messages = {
    out_of_range: "is outside the range the function accepts",
    inconsistent_inputs: "is not consistent with the other inputs",
    no_convergence: "gave no converged solution",
    non_finite: "is not a finite number"
  };

  function show(variant) {
    var sets = calc.querySelectorAll("fieldset[data-variant]");
    var tables = calc.querySelectorAll("[data-results]");
    Array.prototype.forEach.call(sets, function (s) { s.hidden = s.getAttribute("data-variant") !== variant; });
    Array.prototype.forEach.call(tables, function (t) { t.hidden = t.getAttribute("data-results") !== variant; });
  }

  function currentVariant() {
    var picked = calc.querySelector("input[name=system]:checked");
    return picked ? picked.value : calc.querySelector("fieldset[data-variant]").getAttribute("data-variant");
  }

  function format(v) {
    if (!isFinite(v)) return String(v);
    return String(Number(v.toPrecision(12)));
  }

  window.RicemathPsychro.fromBase64(window.RICEMATH_PSYCHRO_WASM_B64).then(function (psy) {
    var form = calc.querySelector("form");
    var status = document.getElementById("calc-status");

    function run() {
      var variant = currentVariant();
      var set = calc.querySelector('fieldset[data-variant="' + variant + '"]');
      var inputs = {};
      var bad = null;
      Array.prototype.forEach.call(set.querySelectorAll("input[data-name]"), function (el) {
        var text = el.value.trim();
        var v = text === "" ? NaN : Number(text);
        if (text === "" && !bad) bad = el.getAttribute("data-name") + " is empty";
        inputs[el.getAttribute("data-name")] = v;
      });
      var cells = calc.querySelectorAll('[data-results="' + variant + '"] [data-output]');
      Array.prototype.forEach.call(cells, function (c) { c.textContent = ""; });
      status.className = "";
      if (bad) { status.className = "error"; status.textContent = "Input " + bad + "."; return; }
      var r = psy.call(name, variant, inputs);
      if (!r.ok) {
        status.className = "error";
        status.textContent = "Error " + r.kind + ": input " + r.input + " " + (messages[r.kind] || "was refused") + ".";
        return;
      }
      status.textContent = "Result computed.";
      Array.prototype.forEach.call(cells, function (c) {
        c.textContent = format(r.outputs[c.getAttribute("data-output")]);
      });
    }

    form.addEventListener("submit", function (e) { e.preventDefault(); run(); });
    form.addEventListener("change", function (e) {
      if (e.target && e.target.name === "system") show(e.target.value);
      run();
    });
    calc.hidden = false;
    show(currentVariant());
    run();
  });
})();
