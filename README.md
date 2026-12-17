# Scratchy

A pastel cat scratchpad and JSON formatter that lives in the Windows tray. `(=^.^=)`

## Features

- **Scratchpad:** saves one second after you stop typing, and when you hide or quit.
- **JSON tab:** Prettify, Minify and Copy. Keeps key order and number precision, and shows the line and column of errors.
- **Tray popup:** click the cat to show or hide the window. Closing the window hides it.
- **Start with Windows:** turn it on or off from the tray icon's right-click menu. No admin rights needed.
- **On top:** keeps the window above others.
- **One copy at a time**, so two windows can't overwrite each other's notes.

## Install

There are no prebuilt downloads yet. You need Windows and [Rust](https://rustup.rs) 1.95 or newer.

In PowerShell, from the project folder:

```powershell
cargo build --release
mkdir -Force $env:LOCALAPPDATA\Scratchy
copy target\release\scratchy.exe $env:LOCALAPPDATA\Scratchy\
& $env:LOCALAPPDATA\Scratchy\scratchy.exe
```

Then right-click the cat in the tray and choose **Start with Windows**. The startup entry points to the exe you turned it on from, so do this from the installed copy.

To update, choose **Quit** from the tray menu and run the same commands again.

## Your data

Notes are saved as plain, unencrypted text in `%APPDATA%\Scratchy\scratch.txt`, so don't keep secrets there. Text in the JSON tab isn't saved.

## Development

```powershell
cargo check
cargo clippy --all-targets
cargo test
```

Only one copy can run per notes folder, so `cargo run` exits right away if Scratchy is already open. To run a development copy with its own notes:

```powershell
$env:APPDATA = "$PWD\target\dev"; cargo run
```

| File | What it does |
|---|---|
| `src/main.rs` | Entry point and window setup |
| `src/app.rs` | App state, tabs, autosave, show and hide |
| `src/json.rs` | Prettify and minify |
| `src/storage.rs` | Loads and saves notes |
| `src/tray.rs` | Tray icon, menu and popup position |
| `src/autostart.rs` | Start with Windows |
| `src/instance.rs` | Single-copy lock |
| `src/theme.rs` | Colors, cat ears and claw marks |
| `src/icon.rs` | Draws the cat logo |
| `build.rs` | Embeds the logo in the exe |

Built with [egui](https://github.com/emilk/egui).

## License

[MIT](LICENSE): free to use, change and share.
