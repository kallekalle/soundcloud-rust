<p align="center">
  <img src="docs/icon.png" width="88" height="88" alt="">
</p>

<h1 align="center">SoundCloud Rust</h1>

<p align="center">
  An unofficial SoundCloud desktop player for macOS and Windows.<br>
  <a href="#build-from-source">Build from source</a> ·
  <a href="#controls">Controls</a> ·
  <a href="#testing">Testing</a>
</p>

SoundCloud Rust brings the SoundCloud website into a desktop window with a floating mini player, media controls and optional Discord Rich Presence. It's a Rust rewrite of [SoundCloud Electron](https://github.com/kallekalle/soundcloud-electron).

**v0.1.2 preview** · The app uses the system webview, so it ships without a separate Chromium installation or Node.js runtime. The sizes below cover the app files only. The web engine, website data and cache use additional space.

| Platform | Web engine | Unpacked size | Test status |
| --- | --- | ---: | --- |
| macOS 12+ · Apple Silicon | WKWebView | ~476 KiB | Playback and navigation tested |
| Windows · x64 | Microsoft Edge WebView2 | ~249 KiB | Cross-compiled, static checks only |

## Features

- **Floating mini player** keeps the current track and playback controls on top while you work.
- **Background playback** keeps music playing when you close the window. Choose **Quit** in the menu bar or system tray to exit.
- **Discord Rich Presence** shares the track title and artist with your local Discord client when enabled. It's off by default. Your Discord privacy settings control who can see it.
- **Genius search** opens the current artist and track in your browser.
- **Volume boost** goes up to 300% on supported streams. Start low, as higher gain can cause clipping.
- **Ad and promotion filtering** hides upsells and blocks requests to known ad endpoints, including some audio ads. Ads embedded in a music stream can still play.

## Controls

On macOS, click the waveform in the menu bar. On Windows, right-click the tray icon for controls or double-click it to show or hide the window.

| Action | macOS | Windows |
| --- | --- | --- |
| Back / forward | ⌘[ / ⌘] or toolbar arrows | Toolbar arrows |
| Reload | ⌘R or toolbar | Toolbar |
| Toggle mini player | ⌘⇧M | Tray → Mini player |
| Search Genius | ⌘⇧L | Ctrl+Shift+L |
| Quit | ⌘Q | Tray → Quit |

Media keys depend on Media Session support. Discord preferences persist on macOS and reset when the Windows app exits.

## Build from source

Clone the repository and run the commands below from its root. The build scripts use `rustc` directly with no third-party Rust crates. The preview was built with Rust 1.90.0.

```sh
git clone https://github.com/kallekalle/soundcloud-rust.git
cd soundcloud-rust
```

### macOS

Install [Rust](https://rustup.rs/) and the Xcode Command Line Tools, then run

```sh
./build-mac.sh
open dist/SoundCloud.app
```

Move `SoundCloud.app` to Applications to keep it. The script applies a local ad hoc signature and checks the content rules. The build is not notarized by Apple.

### Windows x64

Install [Rust](https://rustup.rs/), Python 3.9+ and the [WebView2 Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). The build uses Rust's bundled linker and the [WebView2 SDK](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.2903.40).

Run in PowerShell from the repository root.

```powershell
rustup target add x86_64-pc-windows-msvc
New-Item -ItemType Directory -Force -Path build
Invoke-WebRequest -Uri https://www.nuget.org/api/v2/package/Microsoft.Web.WebView2/1.0.2903.40 -OutFile build/webview2.zip
Expand-Archive -Path build/webview2.zip -DestinationPath build/sdk -Force
py -3 build-win.py build/sdk
py -3 tests/check_windows.py
.\dist\windows-x64\SoundCloud.exe
```

Keep `SoundCloud.exe`, `WebView2Loader.dll` and `WebView2-LICENSE.txt` together. The executable is unsigned. The PDB is only needed for debugging.

## Testing

On macOS, run the Rust tests for request filtering and Discord IPC with

```sh
mkdir -p build
rustc --edition 2021 --test src/mac.rs -o build/tests
./build/tests
```

The [Windows check](tests/check_windows.py) inspects the executable, icon resources, loader and bundled assets. A live Windows playback test is still needed. The Discord test uses a local socket pair. Memory usage has not been benchmarked against Electron.

## Project notes

- [src/mac.rs](src/mac.rs) and [src/app.m](src/app.m) handle the macOS app and WebKit integration.
- [src/win.rs](src/win.rs) and [src/win_bar.rs](src/win_bar.rs) implement the Windows host and toolbar.
- [src/player.js](src/player.js) connects the website to the mini player and media controls. SoundCloud can change its page structure, so selectors may need updates.
- [src/policy.rs](src/policy.rs) contains the network filters. References include [EasyList](https://easylist.to/easylist/easylist.txt) and [uAssets issue #6423](https://github.com/uBlockOrigin/uAssets/issues/6423).
- [src/rpc.rs](src/rpc.rs) builds Discord activity messages. Forks can use their own Discord application ID here.

This is an independent project. It is not affiliated with or endorsed by SoundCloud.
