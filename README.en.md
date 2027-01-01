<div align="right">
  <a href="README.md"><img src="https://img.shields.io/badge/Tiếng_Việt-red" alt="Tiếng Việt"></a>
  <a href="README.en.md"><img src="https://img.shields.io/badge/English-blue" alt="English"></a>
</div>

# Smooth PRM

Custom desktop shell for Windows 11 and Windows 10 (preview).


## Demo

<p align="center"><img src="docs/images/banner.webp" width="880" alt="Smooth PRM"></p>

Existing preview; see [dark UI](docs/images/dark.jpg).

[Open demo / view releases](https://github.com/duongdvh/HD-Smooth-PRM/releases)

## Table of contents

- [Introduction](#introduction)
- [Features](#features)
- [Technology](#technology)
- [System requirements and installation](#system-requirements-and-installation)
- [Usage](#usage)
- [Configuration](#configuration)
- [Directory structure](#directory-structure)
- [Testing](#testing)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [FAQ](#faq)
- [License and contact](#license-and-contact)

## Introduction

Community development building on fursonek’s [Smooth](https://github.com/fursonek/smooth) and [Smooth Pro](https://github.com/100dayvibecoding/smooth-pro), maintained by @duongdvh; replaces Taskbar, Start, Alt+Tab and quick settings.

## Features

- Custom taskbar, Home/pill, music, focus, notifications, tasks and calendar.
- Win+V clipboard, QR, OCR and Vietnamese text tools; offline VietQR.
- Start/search, Alt+Tab, quick settings, Vietnamese lunar calendar, workspaces and Presentation mode.
- Vietnamese/English/Polish UI, taskbar recovery guard.

## Technology

Rust 1.90+, Windows Direct2D/DirectComposition, Win32, MSVC, .NET 10 SDK (MSI).

## System requirements and installation

Windows x64; Windows 11 or Windows 10 1909/build 18363+ (preview). Download MSI from Releases if available. Source build requires Rust MSVC x64, Visual Studio C++ Build Tools and .NET 10 SDK:

```powershell
git clone https://github.com/duongdvh/HD-Smooth-PRM.git
cd HD-Smooth-PRM
cargo build -p smooth-shell --profile fast
.\target\fast\smooth.exe --try
.\build-msi.ps1
```

MSI in `out/`; use `--try` before replacing taskbar.

## Usage

Win opens Start, Win+V clipboard, Win+A quick settings, Win+N calendar. Right-click pill for VietQR and Presentation mode; Settings → General → Language for Vietnamese. See [PROJECT_UPDATES.md](PROJECT_UPDATES.md) and [CHANGELOG.md](CHANGELOG.md).

## Configuration

Configure via Settings; clipboard/VietQR and workspaces use local DPAPI as documented. Do not change update signing keys; read [DESIGN.md](docs/DESIGN.md). VietQR does not confirm transactions; verify recipient/amount in banking app.

## Directory structure

- `crates/core/`
- `crates/platform/`
- `crates/compose/`
- `crates/motion/`
- `docs/`
- `Cargo.toml`
- `build-msi.ps1`
- `CHANGELOG.md`
- `PROJECT_UPDATES.md`

## Testing

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets
cargo test --workspace
```

## Roadmap

[PROJECT_UPDATES.md](PROJECT_UPDATES.md) · [CHANGELOG.md](CHANGELOG.md)

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md). Open an issue or PR, keep the scope focused, verify changes and do not commit tokens or private data.

## FAQ

**Restore taskbar?** Guard process restores it, or run `smooth --restore`. **Linux/macOS?** No; uses Windows APIs.

## License and contact

See the [existing LICENSE](LICENSE); the project and crate terms remain unchanged.

Credit fursonek and 100dayvibecoding; preserve history. `motion`, `shapes`, `compose` have separate MIT/Apache terms.

Repository owner / contact: [@duongdvh](https://github.com/duongdvh). Report issues via [Issues](https://github.com/duongdvh/HD-Smooth-PRM/issues).

**Detailed documentation before standardization:** [README.en.md](https://github.com/duongdvh/HD-Smooth-PRM/blob/9e153efadca1d50cd0526b15f06ede43896e873f/README.en.md). Retained for advanced instructions and prior conventions; recheck against current source.
