# SigmaOS-fmt

Reflows plain-text paragraphs with configurable width, indentation modes, and prefix filtering

**Status:** Implemented · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `sigmaos-fmt`, `text-paragraph-formatting`
- **Depends on:** none declared
- **Test evidence:** `Faithful port of GNU fmt.c paragraph optimizer (Knuth cost model, crown/tagged/split/uniform modes, prefix handling, tab re-introduction). 12 integration tests pass; differential fuzz vs GNU fmt 9.4: 0 diffs across 4500+ generated cases plus prefix-mode, file-arg, and error-path checks`
- **Next milestone:** Evaluate optional Unicode display-column width while preserving the documented byte-width contract

## Overview

SigmaOS-fmt reflows plain-text paragraphs while preserving words, paragraph
breaks, indentation, and optional line prefixes. It is provided as both a Rust
library and the `sigmaos-fmt` command-line tool.

## Usage

```sh
sigmaos-fmt -w 72 document.txt
cat document.txt | sigmaos-fmt -u
sigmaos-fmt --prefix='> ' notes.txt
```

With no file arguments, the command reads standard input. Use `-` to read
standard input alongside file arguments. Each file is formatted independently.

Supported options:

- `-w`, `--width`: maximum line width (default 75; accepted range 1–5000).
- `-g`, `--goal`: preferred width; defaults the maximum to goal plus ten unless
  `-w` is also supplied.
- `-c`, `--crown`: preserve the first line's indentation pattern.
- `-t`, `--tagged`: preserve a distinct first-line indentation.
- `-s`, `--split-only`: treat each input line as its own paragraph.
- `-u`, `--uniform-spacing`: normalize runs of inter-word spaces.
- `-p`, `--prefix`: reflow only paragraphs with the given prefix.
- `-h`, `--help` and `--version`.

Line width is measured in bytes. Tabs expand to eight-column stops. Unbroken
words are retained and may exceed the selected line width.

## Development

The crate forbids unsafe Rust and uses GPL-3.0-or-later. Run the formatter,
build, test, and Clippy checks before publishing changes:

```sh
cargo fmt --check
cargo build
cargo test
cargo clippy -- -D warnings
```

## Component contract

`COMPONENT.toml` declares the component boundary and maturity evidence.
`tools-sigmaos.sh` connects the repository to SigmaOS command tooling. Component
documentation and the development roadmap live in the [GitHub Wiki](https://github.com/AaryanSinghChauhan09/SigmaOS-fmt/wiki).

## What's next

- Declared next milestone: Evaluate optional Unicode display-column width while preserving the documented byte-width contract
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS component registry](https://github.com/AaryanSinghChauhan09/SigmaOS-meta/blob/main/COMPONENTS.toml)
- [SigmaOS development and integration repository](https://github.com/AaryanSinghChauhan09/SigmaOS)

## License

GPL-3.0-or-later. See [LICENSE](../LICENSE).

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-fmt)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
