# Exact fractions round once; cited marks measured data, exact-ok marks limits or constant tables.
"""Check new Rust decimal literals without rounding their decimal values."""

from __future__ import annotations

import argparse
import re
from dataclasses import dataclass
from fractions import Fraction
from pathlib import Path

_NUMBER = re.compile(
    r"(?:0[xX][0-9a-fA-F_]+|0[oO][0-7_]+|0[bB][01_]+)[A-Za-z0-9_]*"
    r"|[0-9][0-9_]*(?:\.(?![.A-Za-z_])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9_]+)?(?:[A-Za-z_][A-Za-z0-9_]*)?"
)
_OPAQUE = re.compile(
    r'(?P<raw>(?:br|cr|r)(?P<hashes>\#*)")'
    r'|(?P<string>(?:b|c)?"(?:\\[\s\S]|[^"\\])*")'
    r"|(?P<char>b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])')"
)
_STOP = re.compile(r"(?m)^[ \t]*#\[cfg\(test\)\][ \t]*\r?$")
_IDENTIFIER = re.compile(r"[^\W\d]\w*", re.UNICODE)
_MARK = re.compile(r"(cited(?:-begin)?|exact-ok(?:-begin)?):\s*(.*)")


@dataclass(frozen=True)
class Token:
    """Keep the spelling and location of a relevant Rust token."""

    kind: str
    text: str
    line: int


def block_end(text: str, start: int) -> int:
    """Find the end of a possibly nested Rust block comment."""
    depth = 1
    cursor = start + 2
    while cursor < len(text) and depth:
        pair = text[cursor : cursor + 2]
        if pair in {"/*", "*/"}:
            depth += 1 if pair == "/*" else -1
            cursor += 2
        else:
            cursor += 1
    return cursor


def opaque_end(text: str, start: int) -> int:
    """Skip a string or character literal, retaining Rust lifetimes as code."""
    match = _OPAQUE.match(text, start)
    if match is None:
        return start
    if match.lastgroup != "raw":
        return match.end()
    terminator = '"' + match["hashes"]
    end = text.find(terminator, match.end())
    return len(text) if end < 0 else end + len(terminator)


def next_token(text: str, start: int) -> tuple[str, int]:
    """Classify one lexical unit, giving comments and strings priority."""
    if text.startswith("//", start):
        end = text.find("\n", start)
        return "comment", len(text) if end < 0 else end
    if text.startswith("/*", start):
        return "opaque", block_end(text, start)
    if text.startswith("..", start):
        return "punctuation", start + 2
    end = opaque_end(text, start)
    if end != start:
        return "opaque", end
    for kind, pattern in (("number", _NUMBER), ("identifier", _IDENTIFIER)):
        match = pattern.match(text, start)
        if match:
            return kind, match.end()
    return "punctuation", start + 1


def tuple_end(text: str, start: int) -> int:
    """Consume only the integer index following a field-access dot."""
    match = re.match(r"[0-9_]+", text[start:])
    return start + len(match[0]) if match else start + 1


def tokens(text: str) -> list[Token]:
    """Read code through the first standalone test attribute outside literals."""
    result = []
    cursor, line = 0, 1
    previous = ""
    while cursor < len(text):
        if _STOP.match(text, cursor):
            break
        kind, end = next_token(text, cursor)
        if kind == "number" and previous == ".":
            end = tuple_end(text, cursor)
        spelling = text[cursor:end]
        if kind in {"number", "comment"}:
            result.append(Token(kind, spelling, line))
        if kind not in {"opaque", "comment"} and spelling.strip():
            previous = spelling
        line += spelling.count("\n")
        cursor = end
    return result


def decimal(token: str) -> bool:
    """Distinguish decimal float tokens from radix and suffixed integers."""
    if token.lower().startswith(("0x", "0o", "0b")):
        return False
    if re.search(r"[ui](?:8|16|32|64|128|size)$", token):
        return False
    return any(char in token for char in ".eE") or token.endswith(("f32", "f64"))


def exact(token: str) -> bool:
    """Test the reduced decimal denominator using integer arithmetic only."""
    value = re.sub(r"f(?:32|64)$", "", token).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def exemptions(items: list[Token], path: str) -> tuple[set[int], list[str]]:
    """Resolve inline and paired marks from actual line comments only."""
    allowed: set[int] = set()
    errors = []
    active: set[str] = set()
    for item in items:
        if active:
            allowed.add(item.line)
        if item.kind != "comment":
            continue
        comment = item.text[2:].strip()
        if comment in {"cited-end", "exact-ok-end"}:
            active.discard(comment.removesuffix("-end"))
        match = _MARK.fullmatch(comment)
        if match is None:
            continue
        mark, reason = match.groups()
        if not reason.strip():
            errors.append(f"{path}:{item.line}: empty {mark} mark")
        else:
            allowed.add(item.line)
            if mark.endswith("-begin"):
                active.add(mark.removesuffix("-begin"))
    return allowed, errors


def check_text(text: str, path: str) -> list[str]:
    """Return all unmarked inexact literals and malformed marks in Rust text."""
    items = tokens(text)
    allowed, errors = exemptions(items, path)
    for item in items:
        if item.kind != "number" or item.line in allowed or not decimal(item.text):
            continue
        if not exact(item.text):
            errors.append(
                f"{path}:{item.line}: literal {item.text} is not exact; use a fraction or mark"
            )
    return errors


def self_test() -> None:
    """Check accepted Rust forms, marks, and rejected rounded decimal text."""
    passing = (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000; 3u8; 0xff_u32; 0b10_i64; 0usize; 1_isize",
        "pair.0 + pair.1.0 + pair.1.1 + pair. /* gap */ 1.1; 1..2; 1.max(2)",
        '"0.1"; // 0.1\n/* 0.1 /* 0.1 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "  #[cfg(test)]  \n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'x'; '0'; '\\u{30}'; b'1'; 1.0",
        'r###"0.1 /*"###; br#"0.2"#; b"0.3"; c"0.4"',
    )
    failing = (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: source\n0.2\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "1..0.1",
        "// exact-ok-begin:",
        "1.0; // cited:   ",
        "// exact-ok-begin:   ",
        "// exact-ok-begin: formula\n0.1\n// exact-ok-end\n0.2",
        '"// cited-begin: fake"; 0.1',
        "/* // cited: fake */ 0.1",
        "/*\n#[cfg(test)]\n*/\n0.1",
        '"#[cfg(test)]"; 0.1',
    )
    for source in passing:
        require(not check_text(source, "sample.rs"), f"pass case rejected: {source}")
    for source in failing:
        require(bool(check_text(source, "sample.rs")), f"fail case accepted: {source}")
    expected = "sample.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    require(check_text("\n0.3333333333333333", "sample.rs") == [expected], "diagnostic")
    function = "fn f() -> f64 {\n    0.3333333333333333\n}\n"
    require(check_text(function, "sample.rs") == [expected], "function diagnostic")
    require(
        not check_text(function.replace("0.3333333333333333", "1.0 / 3.0"), "sample.rs"),
        "function fraction rejected",
    )
    print("check_exact_numbers self-test: ok")


def require(condition: object, message: str) -> None:
    """Fail a self-test even when Python assertions are disabled."""
    if not condition:
        raise AssertionError(message)


def check_scope(root: Path) -> list[str]:
    """Read each explicitly scoped file relative to the repository root."""
    errors = []
    scope = root / "tools/exact_scope.txt"
    for path in scope.read_text(encoding="utf-8").splitlines():
        if not path:
            continue
        source = root / path
        if not source.is_file():
            errors.append(f"{path}: not a file")
            continue
        errors.extend(check_text(source.read_text(encoding="utf-8"), path))
    return errors


def main() -> int:
    """Run the in-memory tests or validate every file in the exact scope."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope(Path(__file__).resolve().parent.parent)
    except OSError as error:
        print(f"check_exact_numbers: {error}")
        return 1
    if errors:
        for error in errors:
            print(error)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
