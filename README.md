# clerr

[![Crates.io](https://img.shields.io/crates/v/clerr.svg)](https://crates.io/crates/clerr)
[![Docs.rs](https://docs.rs/clerr/badge.svg)](https://docs.rs/clerr)
[![License: MIT](https://img.shields.io/crates/l/clerr.svg)](https://opensource.org/licenses/MIT)

This library aids in command-line error reporting.

```toml
clerr = "0.13.0"
```

## Examples

Output for each example includes ANSI color escapes when writing to a terminal.

### Simple Report

```rust
use clerr::*;

let code: Code = Code::error("E001", "file not found");
let report: Report = Report::from(code);
eprintln!("{report}");
```

```text
error[E001]: file not found
```

An empty identifier omits `[id]` and an empty message omits `: `.

### Plain and Styled Entries

Strings convert directly into plain entries. Custom styling uses [`Entry`] and [`Style`].

```rust
use clerr::*;

let code: Code = Code::error("E002", "connection failed");
let hint: Entry = Entry::new()
    .with(Style::severity(Severity::Info), "hint: ")
    .with_plain("check the server address");
let report: Report = Report::from(code)
    .with_entry("could not reach host")
    .with_entry(hint);
eprintln!("{report}");
```

```text
error[E002]: connection failed
could not reach host
hint: check the server address
```

### Token Info

Highlight a specific token in a source line with a message, similar to `rustc` output.

```rust
use clerr::*;

let code: Code = Code::warning("W012", "unused variable");
let info: TokenInfo = TokenInfo::new(
    Severity::Warning,
    "src/main.rs",
    8,
    9,
    "    let x = 42;",
    1,
    "consider prefixing with `_`",
);
let report: Report = Report::from(code).with_entry(info);
eprintln!("{report}");
```

```text
warning[W012]: unused variable
 --> src/main.rs:8:9
  |
8 |     let x = 42;
  |         ^ --- consider prefixing with `_`
  |
```

The line, column, line text, and token length can also be computed from the source text and the token's byte range.

```rust
use clerr::*;

let source: &str = "fn main() {\n    let x = 42;\n}";
let info: TokenInfo = TokenInfo::from_source(
    Severity::Warning,
    "src/main.rs",
    source,
    20..21,
    "consider prefixing with `_`",
);
assert_eq!(
    (info.line(), info.column(), info.line_text()),
    (2, 9, "    let x = 42;"),
);
```

### Properties

Display aligned key-value pairs under a report.

```rust
use clerr::*;

let props: Properties = Properties::new()
    .with_property("file", "/etc/config.yml")
    .with_property("expected", "utf-8")
    .with_property("found", "binary");
let code: Code = Code::error("E042", "invalid encoding");
let report: Report = Report::from(code).with_entry(props);
eprintln!("{report}");
```

```text
error[E042]: invalid encoding
    file:      /etc/config.yml
    expected:  utf-8
    found:     binary
```

### Severity Levels and Themes

Three severity levels are available and ordered from lowest to highest (`Info < Warning < Error`).

| Level     | Dark (Default) | Light (`CLERR_THEME=light`) |
|-----------|----------------|-----------------------------|
| `Error`   | `BrightRed`    | `Red`                       |
| `Warning` | `BrightYellow` | `Yellow`                    |
| `Info`    | `BrightBlue`   | `Blue`                      |

Color output is enabled automatically when `stderr` is a terminal. It honors `CLICOLOR_FORCE`, `NO_COLOR`, `CLICOLOR=0`, and `TERM=dumb`.

These colors are intentionally fixed for consistency and consideration for the colorblind.

## Issues and Contributing

See [ISSUES.md](https://github.com/nikdeapen/clerr/blob/master/ISSUES.md) for open issues and
[CONTRIBUTING.md](https://github.com/nikdeapen/clerr/blob/master/CONTRIBUTING.md) for guidelines.
