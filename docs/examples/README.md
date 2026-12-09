# Examples of the site pages

This folder has one examples file for each public function.
The site page of a function shows the examples of its file.
The gate runs each example and compares its output with the text of the file.

## Format of an examples file

The name of the file is `<name>.md`, where `<name>` is the name of the function.
The file has these parts, in this order:

1. The heading `# <name>`.
2. Two to four sentences. They tell what the function is and what it does. They give its inputs with their units and its result.
3. One section for each language of the crate, with the heading `## <Language>`.

Use the language sections in this order. Use the tag of the language for each run block.

| Section heading | Run block tag |
|---|---|
| `## Rust` | `rust run` |
| `## C` | `c run` |
| `## Python` | `python run` |
| `## JavaScript` | `js run` |
| `## Go` | `go run` |
| `## Perl` | `perl run` |
| `## MATLAB` | `matlab run` (Octave runs it) |
| `## Excel` | `excel run` (the cell formula and the cell values) |
| `## Excel XLL` | `xll run` (the cell formula and the cell values) |
| `## Ada` | `ada run` |

Each language section has these subsections, in this order:

1. `### Get a result`: one sentence, a run block and a `text output` block. The run block is a complete program with simple, realistic inputs. It prints the result.
2. `### Read an error`: one sentence that names the wrong input, a run block and a `text output` block. The program gives the wrong input and prints the error kind and the input that the error names.
3. `### Use f32`: only for a function that accepts f32 and f64. Write the f32 call, a run block and a `text output` block.

Put the `text output` block immediately after its run block.
The `text output` block holds the exact standard output of the program.
Do not type an output by hand. Run the program and paste its output.

Write all text in ASD-STE100. Write one idea in each sentence. Use the active voice and the simple present tense.
Use inputs that a user knows, for example 20 degC, 0.5 relative humidity and 101325 Pa.

## Error form of each language

- Rust: print the `Err` value, its kind and its input.
- C: print the status code, the error kind name and the input that the code names.
- Python: print the exception class and its fields.
- JavaScript: print the `PsychroError` and its fields.
- Go: print the `*psychro.Error` and its fields.

## How to run the checker

Run the checker from the root of the repository:

```text
python3 -I tools/check_examples.py
```

The checker writes each run block to a folder under `target/examples-check/`.
It builds and runs the program with the toolchain of `tools/gate.sh` and the built library of the crate.
It compares the standard output with the `text output` block. It ignores spaces at the line ends.
The gate has no runtime for Excel and Excel XLL. For these blocks, the checker reads the function name and the inputs of the formula. It runs the same call in Rust and compares the values.
The checker prints one line for each block, with PASS or FAIL. A FAIL line shows the first line that is different.
The checker exits with 1 when a block fails or when a file does not follow the format.

Run the self test of the checker:

```text
python3 -I tools/check_examples.py --self-test
```

The self test shows that a wrong output block fails and that a missing output block fails.
