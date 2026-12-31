# Instructions for AI contributors

Repository: HD-Smooth-PRM. Current maintainer and developer: [@duongdvh](https://github.com/duongdvh). Credit the original Smooth project to [fursonek](https://github.com/fursonek/smooth) and subsequent Smooth Pro work to [100dayvibecoding](https://github.com/100dayvibecoding/smooth-pro). Do not rewrite their Git history or attribute their work to this repository's maintainer.

Before changing code, read [docs/DESIGN.md](docs/DESIGN.md), [CONTRIBUTING.md](CONTRIBUTING.md), the relevant code and tests, and [CHANGELOG.md](CHANGELOG.md) for release conventions. Preserve existing behavior unless the task explicitly changes it.

## Project rules that every change must preserve

1. The Windows taskbar must be recoverable even if Smooth stops at any instruction. Verify `--try` and restoration paths when changing taskbar ownership.
2. Nothing should run when idle. Prefer event-driven behavior; poll only when needed and visible. Inspect idle CPU use after changes to timers or animations.
3. Animate through the Windows compositor rather than a continuous application render loop.
4. Put Windows-independent decisions in `crates/core` with tests. Keep `unsafe` near the required calls in platform, compose or the relevant shell window code.
5. Do not inject code into other processes, install hooks inside them, or change system files.
6. Localize new UI text with `tr("…")`, using the English text as the key, and add translations to both `crates/core/src/pl.txt` and `crates/core/src/vi.txt`. Check text wrapping in dark/light themes and Polish/Vietnamese.
7. Explain why a new dependency is required; respect the crate boundaries and existing licence terms in [CONTRIBUTING.md](CONTRIBUTING.md).
8. Keep update signing, the embedded public key and release/version rules intact. Do not tag or publish a release as part of a routine feature change.

## Work and verification

- Make the smallest coherent change, explain the reason, and document changed code and behavior in the relevant comments or docs. Comments should capture non-obvious decisions, invariants and recovery behavior; avoid comments that merely repeat code.
- Add or update meaningful tests for changed logic and regressions. Run `cargo fmt --all`, `cargo clippy --workspace --all-targets`, and `cargo test --workspace` where the Windows/MSVC toolchain is available. Use `smooth --render home out.png` for changed views and inspect both themes and translations. Record which checks ran and any that could not run; do not claim unexecuted checks passed.
- For each user-facing change, update [PROJECT_UPDATES.md](PROJECT_UPDATES.md) with a dated entry containing the main changes, why they matter, important behavior or compatibility notes, affected areas, tests performed and limitations. Link relevant PRs or commits when available. If a release is prepared, also follow the existing [CHANGELOG.md](CHANGELOG.md) version and signing process.
- Keep [README.md](README.md) (Vietnamese) and [README.en.md](README.en.md) (English) consistent for changed user-facing instructions, capabilities, downloads and authorship. The detailed English README and Vietnamese overview have different scopes; translate new shared claims accurately.
- Do not fabricate features, test results, release artifacts or authorship. If a request conflicts with a project rule, explain the impact and resolve it before changing that rule.
