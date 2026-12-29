# Architecture — RightSidebar

RightSidebar is a native Windows 10/11 right-edge AppBar sidebar structured as a two-crate Rust workspace. The core design principle is strict separation between **100% safe domain logic** and **minimal Win32 / WebView2 FFI**.

## Workspace Boundary

| Crate | Safety Policy | Responsibility |
| --- | --- | --- |
| `rightsidebar-core` | `#![forbid(unsafe_code)]` | Config schema & atomic I/O, AdBlock engine, RFC-4180 password CSV parser, `VaultCipher` trait, default presets, semantic design tokens |
| `rightsidebar-app` | Scoped `unsafe` in `win32/*` & `webview/*` | Win32 window loop, `SHAppBarMessage` docking, DWM backdrops, DPAPI implementation, global hotkeys, tray icon, startup registry, WebView2 host & keep-alive pool |

This split enables unit tests, property-based tests (`proptest`), and benchmarks (`cargo run --example bench`) to run purely in safe Rust without instantiating Win32 windows or WebView2.

## System Diagram

```mermaid
flowchart TD
    User["User Input (Alt+S / Alt+G / Mouse / Tray)"] --> Main["rightsidebar-app::main.rs"]

    subgraph Win32Layer["Win32 Native Layer (src/win32/)"]
        AppBar["appbar.rs (SHAppBarMessage)"]
        Backdrop["backdrop.rs (Acrylic / Mica / Mica Alt / Solid)"]
        Hotkeys["hotkeys.rs (Global Alt+S, Alt+G)"]
        Tray["tray.rs (System Tray Menu)"]
        Startup["startup.rs (Run Registry Toggle)"]
        DPAPI["dpapi.rs (DpapiCipher -> VaultCipher)"]
    end

    subgraph WebViewLayer["WebView2 Layer (src/webview/host.rs)"]
        Pool["Keep-Alive Page Pool (max_alive_pages)"]
        ShellUI["Embedded UI: rail.html, topbar.html, modal.html"]
        AdHook["Request Filter Hook"]
    end

    subgraph CoreLayer["rightsidebar-core (Safe Rust)"]
        Config["config.rs (AppSettings, SidebarConfig, SidebarItem)"]
        AdBlock["adblock.rs (AdBlockEngine)"]
        Vault["vault.rs (PasswordEntry, VaultCipher)"]
        Presets["presets.rs &amp; tokens.rs"]
    end

    Main --> AppBar
    Main --> Backdrop
    Main --> Hotkeys
    Main --> Tray
    Main --> Startup
    Main --> Pool
    Main --> Config
    Pool --> ShellUI
    Pool --> AdHook
    AdHook --> AdBlock
    DPAPI --> Vault
    Config --> Presets
```

## Module Deep Dive

### 1. Configuration & Persistence (`rightsidebar-core/src/config.rs`)

- **`SidebarItemKind`**: `Shortcut` or `Folder` (serialized in lowercase).
- **`AppSettings`**: Persisted in `config.json` with sensible defaults:
  - `theme`: `"dark"` (supports Dark, Light, System)
  - `backdrop`: `"acrylic"` (supports Acrylic, Mica, Mica Alt, Solid)
  - `panel_width_dip`: `440`
  - `is_pinned`: `false`
  - `auto_hide_on_blur`: `true`
  - `yield_to_fullscreen`: `true`
  - `max_alive_pages`: `5`
  - `start_with_windows`: `false`
  - `enable_autofill_banner`: `true`
  - `global_zoom_factor`: `1.0`
  - `enable_adblocker`: `true`
  - `adblock_whitelist`: `[]`
- **`SidebarItem`**: Supports nested folders, custom color, `mobile_view`, `muted`, per-item `zoom_factor`, `is_system_pinned`, and local HTML files (`is_local_html`, `local_file_path`).
- **Import / Export**: Portable JSON, Netscape Bookmarks HTML, and CSV support. Writes are performed atomically to prevent config corruption on crash.

### 2. Ad Blocker (`rightsidebar-core/src/adblock.rs`)

`AdBlockEngine` evaluates outgoing WebView2 URLs against built-in ad domains and YouTube ad-telemetry patterns while respecting `adblock_whitelist`. Because matching is pure string/domain logic in safe Rust, 100,000 URL checks complete in `19.9 ms` on the reference benchmark.

### 3. Password Vault & DPAPI Boundary (`vault.rs` + `win32/dpapi.rs`)

- `rightsidebar-core/src/vault.rs` defines the `VaultCipher` trait (`encrypt` / `decrypt`), `PasswordEntry`, `VaultError`, and RFC-4180 CSV parser (supporting Chrome, Edge, and Bitwarden exports).
- `rightsidebar-app/src/win32/dpapi.rs` implements `DpapiCipher` using Windows Data Protection API (`CryptProtectData` / `CryptUnprotectData`) with `CRYPTPROTECT_UI_FORBIDDEN` and application-scoped entropy (`b"RightSidebar.Win11.DPAPI.Vault.v1"`).
- Decrypted buffers are allocated and freed strictly using `LocalFree` after copying out to Rust `Vec<u8>`.
- Credentials never leave the user's Windows account boundary.

### 4. AppBar Docking & DWM Backdrops (`src/win32/`)

- `appbar.rs`: Registers the sidebar window as a right-edge AppBar using `SHAppBarMessage` when pinned, reserving screen work area so maximized Windows apps resize beside it instead of being covered.
- `backdrop.rs`: Applies Windows 11 DWM materials (Acrylic, Mica, Mica Alt, or Solid) synchronized with the active Dark/Light/System theme.
- `hotkeys.rs`: Registers system-wide `Alt+S` (toggle sidebar) and `Alt+G` (toggle pinned top shortcut).
- `app.manifest`: Declares Per-Monitor V2 DPI awareness for crisp scaling across mixed-DPI monitor setups.

### 5. WebView2 Keep-Alive Pool (`src/webview/host.rs`)

Switching between shortcuts keeps recently visited WebView2 controllers alive in memory up to `max_alive_pages` (default `5`), hiding inactive surfaces instead of destroying and reloading them. Shell chrome (`rail.html`, `topbar.html`, `modal.html`) lives in `crates/rightsidebar-app/src/ui/`.

## Security & Privacy Model

- **Zero cloud backend:** Config, bookmarks, ad-block whitelist, and encrypted password vault live locally.
- **OS-bound encryption:** DPAPI binds vault ciphertext to the current Windows user profile.
- **Safe core guarantee:** `#![forbid(unsafe_code)]` prevents memory-safety defects in parsers, config handling, and URL filtering.
- **No telemetry:** No analytics, crash reporting, or outbound tracking requests.
