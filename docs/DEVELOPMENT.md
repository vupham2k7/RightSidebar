# Development Guide — RightSidebar

This guide covers building, testing, benchmarking, and releasing RightSidebar from source on Windows.

## Prerequisites

- **OS:** Windows 10 or Windows 11 (x64)
- **Rust:** Stable toolchain (`rustup` with MSVC target `x86_64-pc-windows-msvc`)
- **Build Tools:** Visual Studio Build Tools with C++ desktop workload (for MSVC linker and Windows SDK)
- **Runtime:** Microsoft Edge WebView2 Runtime (preinstalled on Windows 11)

## Environment Variables

RightSidebar requires **no environment variables**, API keys, or `.env` files to build or run.

## Common Cargo Commands

```powershell
# Clone the repository
git clone https://github.com/vupham2k7/RightSidebar.git
cd RightSidebar

# Run all workspace tests (including proptest property tests in rightsidebar-core)
cargo test --workspace

# Strict lint check (matches CI/contribution standards)
cargo clippy --workspace --all-targets -- -D warnings

# Run safe-core benchmarks (AdBlock URL checks, CSV parsing, JSON config exports)
cargo run -p rightsidebar-core --example bench --release

# Build debug binary
cargo build

# Build optimized standalone release binary (480 KB target)
cargo build --release
```

The release binary is written to `target/release/RightSidebar.exe`.

## Release Profile

The workspace root `Cargo.toml` configures aggressive size and performance optimizations:

```toml
[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
panic = "abort"
strip = true
```

Combined with `winres` embedding `Assets/app.ico` and `app.manifest` during `crates/rightsidebar-app/build.rs`, this produces a single self-contained executable with no external sidecar DLLs required (aside from the system WebView2 Runtime).

## Generating Release Checksums

Before publishing a GitHub Release, generate `SHA256SUMS.txt` alongside `RightSidebar.exe`:

```powershell
$hash = (Get-FileHash target\release\RightSidebar.exe -Algorithm SHA256).Hash.ToLower()
"$hash  RightSidebar.exe" | Set-Content -Encoding ascii SHA256SUMS.txt
```

## Working on the Embedded UI

The sidebar shell surfaces live in:
- `crates/rightsidebar-app/src/ui/rail.html` — right-edge icon rail
- `crates/rightsidebar-app/src/ui/topbar.html` — active tab toolbar & controls
- `crates/rightsidebar-app/src/ui/modal.html` — settings, import/export, and vault modal

Changes to these files are picked up when rebuilding `rightsidebar-app`.

## GitHub Pages Showcase (`docs/`)

The `docs/` directory hosts the public landing page at [vupham2k7.github.io/RightSidebar](https://vupham2k7.github.io/RightSidebar/) using plain static files (`index.html`, `styles.css`, `app.js`, `.nojekyll`, `assets/`). Do not introduce a Jekyll config or rename `docs/assets/*.png` without updating both `README.md` and `docs/index.html`.
