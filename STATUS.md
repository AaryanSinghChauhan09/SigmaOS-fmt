# SigmaOS-fmt — Current Working & Connection Status

## Component

- **Name:** SigmaOS-fmt
- **Description:** Reflows plain-text paragraphs with configurable width, indentation modes, and prefix filtering
- **Manifest:** `COMPONENT.toml`
- **Agent rules:** `AGENTS.md`

## Working status

- Implementation: Rust crate (`src/lib.rs` + `src/main.rs`), real working code — no stubs.
- Verification gates: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`.
- Tests: AAA-pattern integration tests under `tests/`; where the component mirrors a standard Unix tool, output is verified byte-identical against the reference implementation.

## Contract

- Provides:  `sigmaos-fmt`, `text-paragraph-formatting`
- Depends on:  
- Interconnect hook: `tools-sigmaos.sh`

## Connection status

- Part of the SigmaOS multi-repository component ecosystem; single `main` branch per repository.
- Cross-component wiring is declared in `COMPONENT.toml` ([contract] provides/depends_on) and exercised through `tools-sigmaos.sh`.
- Gaps and next milestones are tracked in `COMPONENT.toml` ([maturity]) and the project wiki.

## AI agent rules for future development

See `AGENTS.md` — it is the authoritative rule set (build/test gates, no-unsafe, AAA tests,
GPL-3.0-or-later, SigmaOS identity, no upstream references, fail-fast, secure defaults).

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Evaluate optional Unicode display-column width while preserving the documented byte-width contract
- **Test evidence:** Faithful port of GNU fmt.c paragraph optimizer (Knuth cost model, crown/tagged/split/uniform modes, prefix handling, tab re-introduction). 12 integration tests pass; differential fuzz vs GNU fmt 9.4: 0 diffs across 4500+ generated cases plus prefix-mode, file-arg, and error-path checks
- Declared next milestone: Evaluate optional Unicode display-column width while preserving the documented byte-width contract
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
