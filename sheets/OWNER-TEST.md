# Owner test: ricemath in Google Sheets (pilot, 15 minutes)

Goal: find out if Apps Script can start the wasm module, and how fast. Nothing is published.

1. Get the released module: `npm pack @ricemath/psychro@0.1.2`, then unpack the tarball. The file is `package/psychro.wasm`.
2. Build the script file: `node sheets/build.mjs package/psychro.wasm psychro-sheets.js`.
3. Make a new spreadsheet. Open Extensions, Apps Script. Paste the whole file. Save.
4. In a cell type `=RM_PSYCHRO_TEST()`. Allow the permission if asked. Write down the table.
5. In a cell type `=RM_HUM_RATIO_FROM_REL_HUM(25, 0.5, 101325)`. Expect 0.00988104369074959.
6. Fill 1,000 cells with one function each (for example `=RM_HUM_RATIO_FROM_REL_HUM(A1, B1, C1)` with values in A, B, C). Write down the time.
7. Try one call on a range of 1,000 cells: `=RM_HUM_RATIO_FROM_REL_HUM(A1:A1000, B1:B1000, C1:C1000)`. Write down the time.
8. Try a wrong input, for example relative humidity 1.5, an empty cell and a text. Each must show a plain error sentence.
9. Try the delay: `=RM_PSYCHRO_TEST_DELAY(1)`, then 5, 10, 30 and 60. Write which ones finish.

## Answers (fill in)

| Item | Answer |
| --- | --- |
| typeof WebAssembly | |
| typeof WebAssembly.Module | |
| typeof TextEncoder | |
| Milliseconds of the first call (engine start) | |
| Milliseconds of 1,000 values | |
| Cases of 200 that differ in a bit | |
| File size | |
| Total size of the project | |
| Does it save? | |
| 1,000 cells, one function each: time | |
| One call on 1,000 cells: time | |
| Longest delay that finishes (seconds) | |

## Decision rule

Go on when 1,000 cells in one call take less than 10 seconds and no case differs in a bit.
When the engine does not load, the next try is a form in plain JavaScript without wasm.
