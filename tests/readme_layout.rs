//! The Rust blocks of README.md fit in 72 characters and break lines the rustfmt way.
//!
//! The calls of the examples are compared with the compiled calls in `doc_examples.rs`.

const README: &str = include_str!("../README.md");

/// The lines of each Rust block, with the indent of its fence removed.
fn rust_blocks() -> Vec<Vec<&'static str>> {
    let mut blocks = Vec::new();
    let mut lines = README.lines();
    while let Some(line) = lines.next() {
        let fence = line.trim_start();
        if !fence.starts_with("```") {
            continue;
        }
        let indent = &line[..line.len() - fence.len()];
        let block: Vec<_> = lines
            .by_ref()
            .take_while(|line| line.trim_start() != "```")
            .map(|line| line.strip_prefix(indent).unwrap_or(line))
            .collect();
        if fence.starts_with("```rust") {
            blocks.push(block);
        }
    }
    blocks
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

fn compact(source: &str) -> String {
    let packed: String = source.chars().filter(|c| !c.is_whitespace()).collect();
    packed.replace(",)", ")")
}

#[test]
fn rust_lines_are_at_most_72_characters() {
    // Given every fenced Rust block, when its lines are measured with the fence indent, then
    // no line is longer than 72 characters.
    let blocks = rust_blocks();
    assert!(!blocks.is_empty(), "no Rust blocks");
    let mut inside = false;
    for (number, line) in README.lines().enumerate() {
        let text = line.trim_start();
        if text.starts_with("```") {
            inside = text.starts_with("```rust");
        } else if inside {
            assert!(line.chars().count() <= 72, "line {}: {line}", number + 1);
        }
    }
}

#[test]
fn broken_lines_follow_rustfmt() {
    // Given a broken signature or call, when read, then each parameter has its own line, 4 more
    // spaces of indent and a trailing comma. A break after "=" also adds 4 spaces.
    for block in rust_blocks() {
        for (at, line) in block.iter().enumerate() {
            if line.ends_with('=') {
                assert_eq!(indent(block[at + 1]), indent(line) + 4, "{line}");
            }
            if !line.ends_with('(') {
                continue;
            }
            let arguments: Vec<_> = block[at + 1..]
                .iter()
                .take_while(|next| !next.trim_start().starts_with(')'))
                .collect();
            assert!(!arguments.is_empty(), "{line}");
            for argument in arguments {
                assert_eq!(indent(argument), indent(line) + 4, "{argument}");
                assert!(argument.ends_with(','), "{argument}");
                assert_eq!(argument.matches(',').count(), 1, "{argument}");
            }
        }
    }
}

#[test]
fn signatures_match_the_source() {
    // Given each signature in a Rust block, when white space and trailing commas are removed,
    // then it is a signature of the library.
    let source = compact(concat!(
        include_str!("../src/si.rs"),
        include_str!("../src/ip.rs")
    ));
    let mut count = 0;
    for block in rust_blocks() {
        let text = block.join("\n");
        if let Some(start) = text.find("pub fn ") {
            let signature = compact(&text[start..]);
            assert!(source.contains(&signature), "not in the source: {text}");
            count += 1;
        }
    }
    assert!(count > 0, "no signatures checked");
}
