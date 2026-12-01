# Building RustShot on Windows 11

**GitHub repository:** https://github.com/onecat/rustshot-win

## Download a portable ZIP

Download the Windows x64 portable ZIP from [GitHub Releases](https://github.com/onecat/rustshot-win/releases/latest). Extract the ZIP and run `RustShot.exe`.

For CI builds, open [Windows CI](https://github.com/onecat/rustshot-win/actions/workflows/windows-ci.yml) and download the artifact from a successful run. Extract the Actions archive and then the portable ZIP inside it.

## Build from the repository

```powershell
git clone https://github.com/onecat/rustshot-win.git
cd rustshot-win
cargo build --release --target x86_64-pc-windows-msvc
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
```

Requires a stable Rust MSVC toolchain, Visual Studio C++ Build Tools, and the Windows SDK. The build uses the SDK resource compiler to embed the EXE and tray icon. GNU builds use MinGW-w64's resource tools. Control selection uses the Windows UI Automation system APIs.

For screenshot testing, use Alt+A (or Ctrl+Shift+A when occupied), hover to select a window, drag to select an area, Enter to confirm, Esc to cancel. Files are saved in the `RustShot` folder next to `RustShot.exe`.

## Publishing

Update the Cargo version and add `docs/releases/v<version>.md` before publishing. Push a branch named `release/v<version>` at the commit to publish. After the Windows checks and build pass, the workflow creates the matching GitHub Release and attaches the portable ZIP.
