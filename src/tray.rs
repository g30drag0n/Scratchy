//! The tray icon by the clock, its menu, and where the popup goes.

use std::error::Error;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};

use eframe::egui::{self, Pos2, Rect, Vec2};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::{autostart, icon};

const AUTOSTART_ID: &str = "autostart";
const QUIT_ID: &str = "quit";

/// Gap in points between the popup and the tray icon or screen edge.
const MARGIN: f32 = 12.0;

pub enum TrayAction {
    /// The icon was clicked. Holds its position in physical pixels.
    Toggle(Rect),
    ToggleAutostart,
    Quit,
}

pub struct Tray {
    pub actions: Receiver<TrayAction>,
    autostart: CheckMenuItem,
    /// Dropping this removes the icon from the tray.
    _icon: TrayIcon,
}

impl Tray {
    /// Must be called on the UI thread, which delivers the icon's window messages.
    pub fn new(ctx: &egui::Context) -> Result<Self, Box<dyn Error>> {
        let autostart = CheckMenuItem::with_id(
            AUTOSTART_ID,
            "Start with Windows",
            true,
            autostart::is_enabled(),
            None,
        );
        let menu = Menu::new();
        menu.append(&autostart)?;
        menu.append(&MenuItem::with_id(QUIT_ID, "Quit", true, None))?;

        let icon = Icon::from_rgba(icon::rgba(64), 64, 64)?;
        let icon = TrayIconBuilder::new()
            .with_icon(icon)
            .with_tooltip("Scratchy")
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()?;

        // The callbacks can't borrow the app, so they send messages to it instead,
        // then wake it up, because a hidden window doesn't run on its own.
        let (sender, actions) = mpsc::channel();
        let (menu_sender, menu_ctx) = (sender.clone(), ctx.clone());
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            let action = match event.id.0.as_str() {
                AUTOSTART_ID => TrayAction::ToggleAutostart,
                QUIT_ID => TrayAction::Quit,
                _ => return,
            };
            let _ = menu_sender.send(action);
            menu_ctx.request_repaint();
        })));
        let icon_ctx = ctx.clone();
        TrayIconEvent::set_event_handler(Some(move |event| {
            if let TrayIconEvent::Click {
                rect,
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let min = Pos2::new(rect.position.x as f32, rect.position.y as f32);
                let size = Vec2::new(rect.size.width as f32, rect.size.height as f32);
                let _ = sender.send(TrayAction::Toggle(Rect::from_min_size(min, size)));
                icon_ctx.request_repaint();
            }
        }));

        Ok(Self {
            actions,
            autostart,
            _icon: icon,
        })
    }

    /// Flips "Start with Windows" and makes the checkmark match the registry.
    pub fn toggle_autostart(&self) -> std::io::Result<()> {
        let result = autostart::set_enabled(!autostart::is_enabled());
        self.autostart.set_checked(autostart::is_enabled());
        result
    }
}

/// Centers the popup on the tray icon, above it if there's room, otherwise below.
/// All values are in points.
pub fn popup_position(icon: Rect, popup: Vec2, monitor_width: f32) -> Pos2 {
    let mut x = icon.center().x - popup.x / 2.0;
    // Only the primary monitor starts at 0; leave icons on other monitors alone.
    if (0.0..=monitor_width).contains(&icon.center().x) {
        x = x.min(monitor_width - popup.x - MARGIN).max(MARGIN);
    }
    let above = icon.top() - popup.y - MARGIN;
    let y = if above >= 0.0 {
        above
    } else {
        icon.bottom() + MARGIN
    };
    Pos2::new(x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const POPUP: Vec2 = Vec2::new(400.0, 500.0);

    fn icon_at(x: f32, y: f32) -> Rect {
        Rect::from_min_size(Pos2::new(x, y), Vec2::splat(20.0))
    }

    #[test]
    fn popup_sits_above_the_icon_and_stays_on_screen() {
        let pos = popup_position(icon_at(1880.0, 1050.0), POPUP, 1920.0);
        assert_eq!(
            pos,
            Pos2::new(1920.0 - 400.0 - MARGIN, 1050.0 - 500.0 - MARGIN)
        );
    }

    #[test]
    fn popup_goes_below_a_taskbar_at_the_top() {
        let pos = popup_position(icon_at(1000.0, 10.0), POPUP, 1920.0);
        assert_eq!(pos, Pos2::new(810.0, 30.0 + MARGIN));
    }
}
