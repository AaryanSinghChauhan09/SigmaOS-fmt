# SigmaOS-fmt Component Wiki

Reflows plain-text paragraphs with configurable width, indentation modes, and prefix filtering

## Overview

SigmaOS-fmt is a SigmaOS component. **Language:** rust · **Kind:** text_formatter · **Category:** system

**Provides:** `sigmaos-fmt`, `text-paragraph-formatting`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** Implemented

**Test evidence:** Faithful port of GNU fmt.c paragraph optimizer (Knuth cost model, crown/tagged/split/uniform modes, prefix handling, tab re-introduction). 12 integration tests pass; differential fuzz vs GNU fmt 9.4: 0 diffs across 4500+ generated cases plus prefix-mode, file-arg, and error-path checks

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** Evaluate optional Unicode display-column width while preserving the documented byte-width contract

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
