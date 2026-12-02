# 0002. gpui from crates.io and the Xcode toolchain

Status: accepted, 2026-12-01

## Context

The TRD picks gpui. gpui compiles Metal shaders at build time through `xcrun`, which needs Xcode and the
separately downloaded Metal Toolchain component. The machine had only Command Line Tools.

## Decisions

- **gpui 0.2.2 from crates.io**, not a git revision of Zed. It is versioned, cacheable by CI and avoids
  pulling the whole Zed workspace. Revisit if a needed API only exists on Zed's main branch.
- **Xcode via `DEVELOPER_DIR`**, set in `.cargo/config.toml` under `[env]`. This avoids `sudo xcode-select -s`,
  keeps the system default unchanged and makes CI configuration explicit. Setup on a new Mac:
  install Xcode, then `DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer xcodebuild -downloadComponent MetalToolchain`.
- **Verified:** a minimal gpui window crate builds cleanly in about 85 s with this setup (Xcode 27.2, Metal
  compiler 32023.922).

## Consequences

- CI on `macos-14` needs the Metal Toolchain component step before `cargo build -p talaria-ui`.
- Developer ID signing and notarization stay open (personal vs ICG enrollment); dev builds are ad-hoc signed.
