# tools/oracle

Python tools that make the fixtures and the spec files. They run in the project virtual environment
(`.venv`, not in git: `python3 -m venv .venv && .venv/bin/pip install mpmath pyyaml CoolProp`).
The gate does not run them (it is offline and Rust only); it checks their output.

| File | Job |
|---|---|
| `psychro_model.py` | The oracle: all 45 functions in mpmath at 50 digits, written from the cited equations. Imports nothing from PsychroLib. |
| `functions.py` | The table of the 45 functions: inputs, ranges, grids, citations, routes. |
| `gen_fixtures.py` | Writes `tests/fixtures/**` (routes O, X, T, M, I, L, U) and `measurements.json`. |
| `specgen.py` | Writes `spec/psychro/*.yaml` from the table and the measurements. |

Run order (about 25 minutes for the first step):

```
.venv/bin/python -I tools/oracle/gen_fixtures.py --psychrolib <clone of PsychroLib> --out tests/fixtures --date YYYY-MM-DD
.venv/bin/python -I tools/oracle/specgen.py --fixtures tests/fixtures --out spec/psychro
python3 -I tools/status.py
```

`<clone of PsychroLib>` is untrusted downloaded data at the commit in `PROVENANCE.md`. Keep it in its
own directory, never use it as the working directory, and always run with `-I`.
