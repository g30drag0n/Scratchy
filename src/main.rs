// Release builds are GUI-only. Debug builds keep the console for panics and logs.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod autostart;
mod icon;
mod instance;
mod json;
mod storage;
mod theme;
mod tray;

use app::ScratchyApp;
use eframe::egui;

fn main() -> eframe::Result {
    let notes = storage::default_path();

    // Must stay alive until the app exits: dropping it releases the lock.
    let _lock = match notes
        .as_deref()
        .map(|path| instance::lock(&path.with_extension("lock")))
    {
        Some(Ok(None)) => return Ok(()), // Already running.
        Some(Ok(lock)) => lock,
        // If locking itself fails, a usable app beats none.
        Some(Err(_)) | None => None,
    };

    let icon = egui::IconData {
        rgba: icon::rgba(64),
        width: 64,
        height: 64,
    };
    let start_hidden = std::env::args().any(|arg| arg == autostart::HIDDEN_ARG);
    let mut viewport = egui::ViewportBuilder::default()
        .with_icon(icon)
        .with_taskbar(false)
        .with_minimize_button(false) // No taskbar button to restore it from.
        .with_inner_size([420.0, 480.0])
        .with_min_inner_size([300.0, 200.0]);
    if start_hidden {
        // eframe shows the window for its first frame; keep that off-screen and unfocused.
        viewport = viewport
            .with_position([-10_000.0, -10_000.0])
            .with_active(false);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Scratchy",
        options,
        Box::new(|cc| {
            theme::apply(&cc.egui_ctx);
            let app = ScratchyApp::load(notes).with_tray(&cc.egui_ctx, start_hidden);
            Ok(Box::new(app))
        }),
    )
}
