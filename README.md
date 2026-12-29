<div align="center">

# RightSidebar

**Native 480 KB Rust right-edge AppBar sidebar for Windows 11 with WebView2 keep-alive pooling, built-in ad blocking, and a local DPAPI password vault.**

[![Version](https://img.shields.io/badge/version-v2.0.0-141415?style=flat-square)](https://github.com/vupham2k7/RightSidebar/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-2021%20Edition-CE422B?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Windows-10%20%7C%2011%20(x64)-0078D4?style=flat-square&logo=windows&logoColor=white)](https://github.com/vupham2k7/RightSidebar/releases/latest)
[![WebView2](https://img.shields.io/badge/WebView2-Edge%20Runtime-0078D4?style=flat-square)](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)
[![License](https://img.shields.io/badge/license-MIT-22c55e?style=flat-square)](LICENSE)
[![Landing Page](https://img.shields.io/badge/site-vupham2k7.github.io%2FRightSidebar-141415?style=flat-square&logo=githubpages&logoColor=white)](https://vupham2k7.github.io/RightSidebar/)

[Overview](#overview) • [Visual Showcase](#visual-showcase) • [Features](#features) • [Performance](#performance) • [Architecture](#architecture) • [Getting Started](#getting-started) • [Documentation](#documentation)

</div>

---

## Overview

RightSidebar docks web apps, AI assistants, and local HTML tools to the right edge of Windows 10/11 as a native AppBar (`SHAppBarMessage`). Rewritten from C# (.NET 8 WPF) into a two-crate Rust workspace, it keeps all domain logic inside a 100% safe core crate (`#![forbid(unsafe_code)]`) and isolates Win32/WebView2 interop in the thin desktop shell crate.

- **Latest release:** [RightSidebar.exe](https://github.com/vupham2k7/RightSidebar/releases/latest/download/RightSidebar.exe) (checksums in `SHA256SUMS.txt` on each GitHub Release)
- **Live landing page:** [vupham2k7.github.io/RightSidebar](https://vupham2k7.github.io/RightSidebar/)
- **Runtime requirement:** Windows 10 or Windows 11 (x64) with the Microsoft Edge WebView2 Runtime (preinstalled on Windows 11).

---

## Visual Showcase

<table>
  <tr>
    <td width="45%" align="center">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/assets/app-dark.png" />
        <source media="(prefers-color-scheme: light)" srcset="docs/assets/app-light.png" />
        <img alt="RightSidebar docked on the right edge of Windows 11" src="docs/assets/app-dark.png" width="280" />
      </picture>
      <br /><sub><strong>Docked Sidebar</strong> — Adapts automatically to GitHub Dark/Light theme</sub>
    </td>
    <td width="55%" align="center">
      <img alt="RightSidebar Settings window" src="docs/assets/app-settings.png" width="460" />
      <br /><sub><strong>Settings Modal</strong> — Theme, backdrop, ad blocker &amp; DPAPI vault controls</sub>
    </td>
  </tr>
</table>

---

## Features

| Area | Capability |
| --- | --- |
| **AppBar Docking** | Registers via `SHAppBarMessage` so maximized windows shrink cleanly beside the sidebar when pinned, or floats as an overlay when unpinned |
| **WebView2 Keep-Alive Pool** | Retains up to `max_alive_pages` (default `5`) live WebView2 instances so switching tabs feels instant without reloading |
| **Built-in Ad Blocker** | Domain and YouTube ad-telemetry filtering in `rightsidebar-core` with per-domain whitelist and blocked counter |
| **Local DPAPI Password Vault** | Encrypts secrets with Windows `CryptProtectData` / `CryptUnprotectData` and custom entropy; imports Chrome, Edge, and Bitwarden CSV |
| **Themes & Backdrops** | Dark, Light, and System themes with Acrylic, Mica, Mica Alt, and Solid DWM backdrop options |
| **Portable Import / Export** | Atomic JSON `config.json` persistence plus Netscape Bookmarks HTML and CSV import/export |
| **Desktop Polish** | Per-Monitor V2 DPI aware, system tray integration, auto-hide on blur, yield to fullscreen, optional Windows startup, global hotkeys |

### Global Shortcuts

| Shortcut | Action |
| --- | --- |
| `Alt` + `S` | Toggle sidebar panel |
| `Alt` + `G` | Toggle the pinned top shortcut (Gemini) |

---

## Performance

Measured rewrite comparison from C# (.NET 8 WPF) to Rust `v2.0.0`:

| Metric | C# (.NET 8 WPF) | Rust `v2.0.0` |
| --- | --- | --- |
| Release binary output | 2.75 MB (+ ~55 MB .NET 8 runtime) | **480 KB** standalone `.exe` |
| Working set at launch | ~68 MB | **23.3 MB** |
| 100,000 AdBlock URL checks | — | **19.9 ms** |
| 5,000 CSV password rows parsed | — | **11.1 ms** |
| 1,000 JSON config exports | — | **7.4 ms** |
| `unsafe` blocks in `rightsidebar-core` | — | **0** (`#![forbid(unsafe_code)]`) |

---

## Architecture

```mermaid
flowchart LR
    subgraph App["rightsidebar-app (Win32 Shell Crate)"]
        Main["main.rs (Message Loop &amp; Coordination)"]
        Win32["win32/* (AppBar, Backdrop, Hotkeys, Tray, Startup)"]
        DPAPI["win32/dpapi.rs (CryptProtectData / CryptUnprotectData)"]
        WVHost["webview/host.rs (WebView2 Keep-Alive Pool)"]
        ShellUI["src/ui/* (rail.html, topbar.html, modal.html)"]
    end

    subgraph Core["rightsidebar-core (#![forbid(unsafe_code)])"]
        Config["config.rs (Schema, Atomic Persistence, Import/Export)"]
        AdBlock["adblock.rs (Domain &amp; Telemetry Filter)"]
        Vault["vault.rs (RFC-4180 CSV Parser &amp; VaultCipher Trait)"]
        Presets["presets.rs &amp; tokens.rs (Defaults &amp; Design Tokens)"]
    end

    Main --> Win32
    Main --> WVHost
    Main --> Config
    WVHost --> ShellUI
    WVHost --> AdBlock
    DPAPI -.->|"Implements VaultCipher"| Vault
    Config --> Presets
    WVHost -->|"External Web / Local HTML"| Disk["User App Config (config.json &amp; Vault)"]
```

---

## Tech Stack & Project Structure

| Component | Technology |
| --- | --- |
| Workspace | Rust 2021 edition (`resolver = "2"`), release LTO `fat` + `opt-level = 3` + `panic = "abort"` + `strip = true` |
| Core Engine | Pure safe Rust, `serde`, `serde_json` (`proptest` + `tempfile` for tests) |
| Windows Shell | `windows` `0.62`, `windows-core` `0.62`, `webview2-com` `0.39.1`, `dirs` `6`, `winres` `0.1` |
| Embedded Shell UI | Lightweight local HTML (`rail.html`, `topbar.html`, `modal.html`) |

```text
RightSidebar/
├── Cargo.toml                        # Workspace manifest & release profile
├── app.manifest                      # Per-Monitor V2 DPI & Windows manifest
├── Assets/app.ico                    # Application icon resource
├── crates/
│   ├── rightsidebar-core/            # 100% safe core engine
│   │   ├── src/
│   │   │   ├── lib.rs                # #![forbid(unsafe_code)] crate root
│   │   │   ├── adblock.rs            # Domain & YouTube ad-telemetry engine
│   │   │   ├── config.rs             # AppSettings, SidebarItem & persistence
│   │   │   ├── presets.rs            # Default shortcuts & folders
│   │   │   ├── tokens.rs             # Semantic design tokens
│   │   │   └── vault.rs              # PasswordEntry, CSV parser & VaultCipher
│   │   ├── examples/bench.rs         # Performance benchmark harness
│   │   └── tests/core_tests.rs       # Unit & property-based tests
│   └── rightsidebar-app/             # Native Windows 11 desktop shell
│       ├── build.rs                  # Embeds icon & manifest via winres
│       └── src/
│           ├── main.rs               # Entry point & window orchestration
│           ├── ui/                   # rail.html, topbar.html, modal.html
│           ├── webview/host.rs       # WebView2 controller & keep-alive pool
│           └── win32/                # appbar, backdrop, dpapi, hotkeys, startup, tray
└── docs/
    ├── ARCHITECTURE.md               # Deep-dive system & security architecture
    ├── DEVELOPMENT.md                # Build, test, benchmark & release guide
    ├── index.html                    # GitHub Pages landing page
    └── assets/                       # Dark, light & settings screenshots
```

---

## Getting Started

### Download Prebuilt Binary

1. Download [RightSidebar.exe](https://github.com/vupham2k7/RightSidebar/releases/latest/download/RightSidebar.exe).
2. Verify against `SHA256SUMS.txt` on the [latest release page](https://github.com/vupham2k7/RightSidebar/releases/latest) if desired.
3. Run `RightSidebar.exe`. Press `Alt` + `S` to toggle the sidebar panel.

### Build from Source

```powershell
git clone https://github.com/vupham2k7/RightSidebar.git
cd RightSidebar
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release
```

The standalone executable is emitted at `target/release/RightSidebar.exe`.

---

## Documentation

| Document | Contents |
| --- | --- |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Two-crate safety boundary, AppBar docking, WebView2 pool, AdBlock engine, DPAPI vault, and config schema |
| [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md) | Prerequisites, test/clippy/benchmark commands, release profile, and GitHub Pages showcase maintenance |

---

## Contributing & License

Issues and pull requests are welcome. Please run `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` before submitting changes.

Released under the [MIT License](LICENSE).
