use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui;

use crate::tray::{self, Tray, TrayAction};
use crate::{json, storage, theme};

/// How long to wait after the last edit before saving.
const AUTOSAVE_DELAY: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Tab {
    #[default]
    Scratchpad,
    Json,
}

#[derive(Default)]
pub struct ScratchyApp {
    tab: Tab,
    always_on_top: bool,
    scratch: String,
    /// `None` turns saving off, so a pad that failed to load is never overwritten.
    save_path: Option<PathBuf>,
    /// Time of the last unsaved edit.
    edited_at: Option<Instant>,
    storage_error: Option<String>,
    json: String,
    /// Result of the last Prettify or Minify; `None` if the text changed since.
    json_check: Option<Result<(), String>>,
    /// `None` if the tray icon couldn't be created; closing the window then quits.
    tray: Option<Tray>,
    tray_error: Option<String>,
    hidden: bool,
    /// Both are used once, to hide the window after a `--hidden` start.
    starting_hidden: bool,
    first_frame_shown: bool,
    quitting: bool,
}

impl ScratchyApp {
    pub fn load(path: Option<PathBuf>) -> Self {
        let Some(path) = path else {
            return Self {
                storage_error: Some("Notes won't be saved: APPDATA is not set".to_owned()),
                ..Self::default()
            };
        };
        match storage::load(&path) {
            Ok(scratch) => Self {
                scratch,
                save_path: Some(path),
                ..Self::default()
            },
            Err(error) => Self {
                storage_error: Some(format!(
                    "Notes won't be saved: can't read {}: {error}",
                    path.display()
                )),
                ..Self::default()
            },
        }
    }

    /// Adds the tray icon. Without one the window always shows, so the app stays reachable.
    pub fn with_tray(mut self, ctx: &egui::Context, start_hidden: bool) -> Self {
        match Tray::new(ctx) {
            Ok(tray) => {
                self.tray = Some(tray);
                self.hidden = start_hidden;
                self.starting_hidden = start_hidden;
            }
            Err(error) => self.tray_error = Some(format!("No tray icon: {error}")),
        }
        self
    }

    fn handle_tray(&mut self, ctx: &egui::Context) {
        // Collected first, so `self.tray` isn't borrowed while the actions change `self`.
        let actions: Vec<_> = self
            .tray
            .iter()
            .flat_map(|tray| tray.actions.try_iter())
            .collect();
        for action in actions {
            match action {
                TrayAction::Toggle(icon) if self.hidden => self.show(ctx, icon),
                TrayAction::Toggle(_) => self.hide(ctx),
                TrayAction::ToggleAutostart => {
                    let result = self.tray.as_ref().map(Tray::toggle_autostart);
                    self.tray_error = match result {
                        Some(Err(error)) => Some(format!("Couldn't change startup: {error}")),
                        _ => None,
                    };
                }
                TrayAction::Quit => {
                    self.quitting = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    ctx.request_repaint();
                }
            }
        }
    }

    fn show(&mut self, ctx: &egui::Context, icon: egui::Rect) {
        let icon = icon / ctx.pixels_per_point();
        let (size, monitor) = ctx.input(|input| {
            let viewport = input.viewport();
            (
                viewport.outer_rect.map(|rect| rect.size()),
                viewport.monitor_size,
            )
        });
        if let (Some(size), Some(monitor)) = (size, monitor) {
            let position = tray::popup_position(icon, size, monitor.x);
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(position));
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        ctx.request_repaint();
        self.hidden = false;
    }

    fn hide(&mut self, ctx: &egui::Context) {
        self.save_scratch();
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        self.hidden = true;
    }

    /// Saves pending edits. On failure they stay pending and are retried after the delay.
    fn save_scratch(&mut self) {
        let Some(path) = &self.save_path else { return };
        if self.edited_at.is_none() {
            return;
        }
        match storage::save(path, &self.scratch) {
            Ok(()) => {
                self.edited_at = None;
                self.storage_error = None;
            }
            Err(error) => {
                self.edited_at = Some(Instant::now());
                self.storage_error = Some(format!("Couldn't save notes: {error}"));
            }
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.tab, Tab::Scratchpad, "Scratchpad");
            ui.selectable_value(&mut self.tab, Tab::Json, "JSON");
            ui.separator();
            if ui.checkbox(&mut self.always_on_top, "On top").changed() {
                let level = if self.always_on_top {
                    egui::WindowLevel::AlwaysOnTop
                } else {
                    egui::WindowLevel::Normal
                };
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
            }
        });
    }

    fn status(&self) -> &'static str {
        match self.tab {
            Tab::Scratchpad if self.storage_error.is_some() => "(=x.x=) hiss! not saved",
            Tab::Scratchpad if self.edited_at.is_some() => "(=o.o=) scratching...",
            Tab::Scratchpad => "(=^.^=) purrfect, saved",
            Tab::Json => match &self.json_check {
                None => "(=o.o=) feed me JSON",
                Some(Ok(())) => "(=^.^=) purrfect JSON",
                Some(Err(_)) => "(=x.x=) hairball! bad JSON",
            },
        }
    }

    fn scratchpad_tab(&mut self, ui: &mut egui::Ui) {
        if let Some(error) = &self.storage_error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        let mut output = editor(
            ui,
            "scratch",
            &mut self.scratch,
            "Scratch something down...",
        );
        let changed = output.response.changed();
        if changed
            && ui.input(|input| input.key_pressed(egui::Key::Enter))
            && let Some(range) = output.cursor_range
            && let Some(cursor) = continue_list(&mut self.scratch, range.primary.index.0)
        {
            let cursor = egui::text::CCursor::new(cursor);
            output
                .state
                .cursor
                .set_char_range(Some(egui::text::CCursorRange::one(cursor)));
            output.state.store(ui.ctx(), output.response.id);
        }
        if changed && self.save_path.is_some() {
            self.edited_at = Some(Instant::now());
            ui.ctx().request_repaint_after(AUTOSAVE_DELAY);
        }
    }

    fn json_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Prettify").clicked() {
                self.apply_json(json::prettify);
            }
            if ui.button("Minify").clicked() {
                self.apply_json(json::minify);
            }
            if ui.button("Copy").clicked() {
                ui.ctx().copy_text(self.json.clone());
            }
        });
        if let Some(Err(error)) = &self.json_check {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        let output = editor(ui, "json", &mut self.json, "Drop your tangled JSON here...");
        if output.response.changed() {
            self.json_check = None;
        }
    }

    /// Replaces the JSON text on success; on failure keeps it and shows the error.
    fn apply_json(&mut self, format: fn(&str) -> Result<String, serde_json::Error>) {
        match format(&self.json) {
            Ok(formatted) => {
                self.json = formatted;
                self.json_check = Some(Ok(()));
            }
            Err(error) => self.json_check = Some(Err(error.to_string())),
        }
    }
}

impl eframe::App for ScratchyApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_tray(ctx);
        let close_requested = ctx.input(|input| input.viewport().close_requested());
        if close_requested && self.tray.is_some() && !self.quitting {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.hide(ctx);
        }
        if std::mem::take(&mut self.first_frame_shown) && self.hidden {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        let Some(edited_at) = self.edited_at else {
            return;
        };
        if edited_at.elapsed() >= AUTOSAVE_DELAY {
            self.save_scratch();
        }
        // Still pending: egui only redraws on input, so ask to be woken up.
        if let Some(edited_at) = self.edited_at {
            ctx.request_repaint_after(AUTOSAVE_DELAY.saturating_sub(edited_at.elapsed()));
        }
    }

    fn on_exit(&mut self) {
        self.save_scratch();
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if std::mem::take(&mut self.starting_hidden) {
            // eframe always shows the window after its first frame, so `logic` has to run
            // once more to hide it.
            self.first_frame_shown = true;
            ui.ctx().request_repaint();
        }
        egui::Panel::top("top_bar").show(ui, |ui| self.top_bar(ui));
        egui::Panel::bottom("status").show(ui, |ui| ui.monospace(self.status()));
        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(error) = &self.tray_error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            match self.tab {
                Tab::Scratchpad => self.scratchpad_tab(ui),
                Tab::Json => self.json_tab(ui),
            }
        });
    }
}

/// A scrolling monospace editor that fills the remaining space.
fn editor(
    ui: &mut egui::Ui,
    id: &str,
    text: &mut String,
    hint: &str,
) -> egui::text_edit::TextEditOutput {
    theme::cat_ears(ui);
    let size = ui.available_size();
    let response = egui::ScrollArea::vertical()
        .id_salt(id)
        .auto_shrink(false)
        .show(ui, |ui| {
            egui::TextEdit::multiline(text)
                .id_salt(id)
                .code_editor()
                .hint_text(hint)
                .desired_width(f32::INFINITY)
                .min_size(size)
                .show(ui)
        })
        .inner;
    if text.is_empty() {
        theme::claw_marks(ui.painter(), response.response.rect);
    }
    response
}

/// Call after Enter put a newline just before `cursor` (a char index, not a byte index).
/// If the line above is a `- ` or `1. ` item, starts the next item with the same indent.
/// If that item is empty, removes it instead, which ends the list.
/// Returns the new cursor, or `None` if the line above isn't a list item.
fn continue_list(text: &mut String, cursor: usize) -> Option<usize> {
    let end = text
        .char_indices()
        .nth(cursor)
        .map_or(text.len(), |(index, _)| index);
    let above = text[..end].strip_suffix('\n')?;
    let line_start = above.rfind('\n').map_or(0, |index| index + 1);
    let line = &above[line_start..];
    let body = line.trim_start_matches([' ', '\t']);
    let indent = &line[..line.len() - body.len()];

    let (next_marker, content) = if let Some(content) = body.strip_prefix("- ") {
        ("- ".to_owned(), content)
    } else {
        let (number, content) = body.split_once(". ")?;
        if number.is_empty() || !number.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let next = number.parse::<u64>().ok()?.checked_add(1)?;
        (format!("{next}. "), content)
    };

    if content.trim().is_empty() {
        let removed = line.chars().count() + 1;
        text.replace_range(line_start..end, "");
        return Some(cursor - removed);
    }
    let marker = format!("{indent}{next_marker}");
    text.insert_str(end, &marker);
    Some(cursor + marker.chars().count())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs `continue_list` with the cursor at `|`, returning the text with `|` at the new cursor.
    fn enter(text: &str) -> Option<String> {
        let cursor = text.chars().position(|c| c == '|').unwrap();
        let mut text = text.replace('|', "");
        let cursor = continue_list(&mut text, cursor)?;
        let byte = text.char_indices().nth(cursor).map_or(text.len(), |(i, _)| i);
        text.insert(byte, '|');
        Some(text)
    }

    #[test]
    fn bullets_continue_with_the_same_indent() {
        assert_eq!(enter("- a\n|").unwrap(), "- a\n- |");
        assert_eq!(enter("x\n  - a\n|").unwrap(), "x\n  - a\n  - |");
    }

    #[test]
    fn numbers_count_up() {
        assert_eq!(enter("9. a\n|").unwrap(), "9. a\n10. |");
    }

    #[test]
    fn enter_mid_item_splits_it_into_two_items() {
        assert_eq!(enter("1. ab\n|cd").unwrap(), "1. ab\n2. |cd");
    }

    #[test]
    fn enter_on_an_empty_item_ends_the_list() {
        assert_eq!(enter("- a\n- \n|").unwrap(), "- a\n|");
        assert_eq!(enter("1. a\n  2. \n|").unwrap(), "1. a\n|");
    }

    #[test]
    fn non_list_lines_are_left_alone() {
        assert_eq!(enter("plain\n|"), None);
        assert_eq!(enter("-no space\n|"), None);
        assert_eq!(enter("v1. x\n|"), None);
        assert_eq!(enter("no newline|"), None);
    }

    #[test]
    fn cursor_is_counted_in_chars_not_bytes() {
        assert_eq!(enter("- ü\n|ö").unwrap(), "- ü\n- |ö");
    }

    #[test]
    fn invalid_json_keeps_the_text_and_reports_position() {
        let mut app = ScratchyApp {
            json: "{\n oops".to_owned(),
            ..Default::default()
        };
        app.apply_json(json::prettify);
        assert_eq!(app.json, "{\n oops");
        assert!(
            app.json_check
                .unwrap()
                .unwrap_err()
                .contains("line 2 column")
        );
    }

    #[test]
    fn valid_json_replaces_the_text_and_clears_the_error() {
        let mut app = ScratchyApp {
            json: "[ 1 ]".to_owned(),
            json_check: Some(Err("old".to_owned())),
            ..Default::default()
        };
        app.apply_json(json::minify);
        assert_eq!(app.json, "[1]");
        assert_eq!(app.json_check, Some(Ok(())));
    }

    #[test]
    fn edits_are_saved_on_exit_and_restored() {
        let dir = std::env::temp_dir().join(format!("scratchy-{}-app", std::process::id()));
        let path = dir.join("scratch.txt");
        let mut app = ScratchyApp::load(Some(path.clone()));
        app.scratch = "note".to_owned();
        app.edited_at = Some(Instant::now());
        eframe::App::on_exit(&mut app);
        let restored = ScratchyApp::load(Some(path)).scratch;
        let _ = std::fs::remove_dir_all(dir);
        assert_eq!(restored, "note");
    }

    #[test]
    fn a_pad_that_fails_to_load_is_never_saved() {
        let dir = std::env::temp_dir().join(format!("scratchy-{}-bad", std::process::id()));
        let path = dir.join("scratch.txt");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, [0xff, 0xfe]).unwrap();

        let mut app = ScratchyApp::load(Some(path.clone()));
        app.edited_at = Some(Instant::now());
        app.save_scratch();
        let on_disk = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_dir_all(dir);

        assert!(app.storage_error.is_some());
        assert_eq!(on_disk, [0xff, 0xfe]);
    }
}
