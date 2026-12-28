# RightSidebar

Native Rust right-edge AppBar sidebar for Windows 11 with WebView2 keep-alive pooling, built-in ad blocking, and a local DPAPI password vault.

![RightSidebar docked in dark mode](docs/assets/app-dark.png)

## Download

- Latest Windows executable: [RightSidebar.exe](https://github.com/vupham2k7/RightSidebar/releases/latest/download/RightSidebar.exe)
- Landing page: [vupham2k7.github.io/RightSidebar](https://vupham2k7.github.io/RightSidebar/)
- Checksums: included in each GitHub Release as `SHA256SUMS.txt`

Requires Windows 10 or Windows 11 (x64) with the Microsoft Edge WebView2 Runtime (preinstalled on Windows 11).

## Measured performance

Migrated from C# (.NET 8 WPF) to a native Win32 Rust binary with a 100% safe core crate (`#![forbid(unsafe_code)]`):

| Metric | C# (.NET 8 WPF) | Rust v2.0.0 |
| --- | --- | --- |
| Release binary output | 2.75 MB (+ ~55 MB .NET 8 runtime) | 480 KB standalone `.exe` |
| Working set at launch | ~68 MB | 23.3 MB |
| 100,000 AdBlock URL checks | - | 19.9 ms |
| 5,000 CSV password rows parsed | - | 11.1 ms |
| 1,000 JSON config exports | - | 7.4 ms |
| Unsafe blocks in `rightsidebar-core` | - | 0 |

## Features

- Native Windows AppBar docking (`SHAppBarMessage`) that shrinks maximized windows when pinned
- WebView2 keep-alive pool that switches between open apps without reloading
- Built-in domain and YouTube ad-telemetry blocker with per-tab blocked counter
- Local Windows DPAPI password vault with Chrome, Edge, and Bitwarden CSV import
- Dark, Light, and System themes with Acrylic, Mica, Mica Alt, and Solid backdrop options
- Portable JSON, Netscape Bookmarks HTML, and CSV export and import
- Per-Monitor V2 DPI aware with global hotkeys (`Alt` `S` and `Alt` `G`)

![RightSidebar Settings window](docs/assets/app-settings.png)

## Shortcuts

- `Alt` `S`: toggle sidebar panel
- `Alt` `G`: toggle the pinned top shortcut (Gemini)

## Build from source

```bash
git clone https://github.com/vupham2k7/RightSidebar.git
cd RightSidebar
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release
```

The standalone binary is emitted at `target/release/RightSidebar.exe`.

## Contributing

Issues and pull requests are welcome. Run `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` before submitting changes.

## License

MIT
