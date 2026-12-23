# SigmaOS-fmt development rules

- Keep the component identity SigmaOS-native and GPL-3.0-or-later.
- Preserve `#![forbid(unsafe_code)]`; do not add hardcoded secrets.
- Keep formatting policy in the library and argument/file handling in the CLI.
- Add deterministic tests for observable formatting and CLI behavior.
- Run `cargo fmt --check`, `cargo build`, `cargo test`, and
  `cargo clippy -- -D warnings` before publishing.
- Keep `COMPONENT.toml`, README, Wiki, and `tools-sigmaos.sh` in sync.
- Use one `main` branch. Create a feature branch only when the change needs
  tests before integration; merge it after the checks pass.
- Keep user data read-only and report file errors without silently skipping
  inputs.

## Repository Skill

- Read `.agents/skills/sigmaos-fmt-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-cli-coreutils-maintenance/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
