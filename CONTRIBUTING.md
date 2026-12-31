# Contributing to Smooth PRM

HD-Smooth-PRM is maintained and developed by [@duongdvh](https://github.com/duongdvh). For the current project, please direct contributions, issues and release coordination to this repository and its maintainer.

This project builds on [Smooth by fursonek](https://github.com/fursonek/smooth) and the subsequent [Smooth Pro by 100dayvibecoding](https://github.com/100dayvibecoding/smooth-pro). We credit fursonek as the author of the original project and 100dayvibecoding for their later development and contributions. Neither is identified here as the maintainer of HD-Smooth-PRM. Their contributions remain recorded in the repository's Git history and [Contributors](https://github.com/duongdvh/HD-Smooth-PRM/graphs/contributors).

Start with [docs/DESIGN.md](docs/DESIGN.md). The design document is short and says which rules must hold.

## Building

Use [Rust](https://rustup.rs) and the Visual Studio C++ build tools for development.
For a Windows Installer package, also install the .NET 10 SDK and run `.\build-msi.ps1` from PowerShell. The MSI goes to `out\`.

```
cargo build -p smooth-shell --profile fast     builds in seconds, runs like the release
target\fast\smooth.exe --try                   beside your taskbar, no keys taken
```

Please use `--try` while working. If you do hide the taskbar and something goes wrong, `smooth --restore` brings it back.

## Before you send a change

```
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

- Logic belongs in `core`, with a test. A bug that can be tested gets a test that failed before the fix.
- Check a changed view with `smooth --render home out.png` in dark and `light` themes. Check `pl` and `vi` for text that may wrap.
- Nothing may run while nothing happens. After a change to timers or animations, look at the processor time of an idle copy.
- Anything near the taskbar must survive `taskkill /F` at any moment.
- `unsafe` stays in `platform`, `compose` and the few window files of `shell`, close to the call that needs it.
- Interface text goes through `tr("…")`. Use the English string as the key and add one line per key to both
  `crates/core/src/pl.txt` and `crates/core/src/vi.txt`.
- New dependencies need a reason. There are few on purpose.

## Making a release

1. Write a section `## x.y.z` at the top of [CHANGELOG.md](CHANGELOG.md). It is the text of the release and what people read before they update.
   Use headings, lists and plain sentences; the program shows nothing else.
2. Set the same version in `Cargo.toml`, and run `cargo check` so that `Cargo.lock` follows.
3. After CI and installer verification, run the release workflow on main, or push an immutable `smooth-prm-vx.y.z` tag. Existing upstream tags must remain untouched.

[The workflow](.github/workflows/release.yml) compares the three, tests the MSI build, signs the update and verifies the
detached signature with the new executable before publishing the MSI and `.msi.sig` together.
The signing step reads `SMOOTH_PRM_UPDATE_SIGNING_KEY` (base64 PKCS#8, ECDSA P-256) from Actions secrets. Its public key must
match [the key embedded in the app](installer/prm-update-public-key.bin). Older installed versions need that same key to accept an update.
For the first release, the maintainer must run `.\installer\new-prm-signing-key.ps1` in PowerShell 7.2+ with authenticated GitHub CLI. It stores a DPAPI backup for the current Windows user, uploads only the private key to the Actions secret via stdin, and writes the public key to the repository. Commit only that public key; never commit the backup or private key. A zero-filled placeholder cannot sign or verify updates. Local builds only require the public key. A maintainer with the matching Windows DPAPI backup can sign a build with
`.\installer\sign-update.ps1 -Version x.y.z -LocalKey` in PowerShell 7.2+ and check it with
`target\release\smooth.exe --verify-update out\Smooth-PRM-x.y.z-x64.msi` (exit code 0 on success).
Try installing and upgrading with Windows Installer before tagging a release. Windows Installer blocks downgrades.

## Reporting a problem

Say which build of Windows you have (`winver`), how many screens and at what scaling, and whether it also happens with `--try`. If Smooth ended by itself,
add `%LOCALAPPDATA%\Smooth\crash.txt`.

## Licence

Contributions to `motion`, `shapes` and `compose` are under MIT or Apache-2.0, at the choice of whoever uses them; everything else is under GPL-3.0.
