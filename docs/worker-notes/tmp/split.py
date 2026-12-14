p = 'tests/doc_examples.rs'
s = open(p).read()
s = '\n'.join(l for l in s.split('\n') if not l.startswith('#[expect(clippy::too_many_lines'))
s = s.replace('''fn readme_function_examples_run_and_print_the_block_after_them() {
    // Given each function section of the README, when its example call is run, then the printed
    // result is the text block after the example.
    let readme = readme_text();
    let cases = [''', '''fn readme_function_examples_run_and_print_the_block_after_them() {
    // Given each function section of the README, when its example call is run, then the printed
    // result is the text block after the example.
    check_function_examples(&function_cases());
}

fn function_cases() -> Vec<(&'static str, String, String)> {
    vec![''', 1)
s = s.replace('''        case!(ip, t_rankine_from_t_fahrenheit(77.0)),
    ];
''', '''        case!(ip, t_rankine_from_t_fahrenheit(77.0)),
    ]
}

fn check_function_examples(cases: &[(&'static str, String, String)]) {
    let readme = readme_text();
''', 1)
s = s.replace('for (name, call, printed) in cases {', 'for (name, call, printed) in cases.iter().map(|c| (c.0, &c.1, &c.2)) {', 1)
open(p, 'w').write(s)
