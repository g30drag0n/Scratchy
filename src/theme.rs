//! Pastel cat theme: colors, widget styling and the scratch decorations.

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Stroke, Vec2};

use crate::icon;

const INK: Color32 = rgb(icon::INK);
const BLUSH: Color32 = Color32::from_rgb(0xff, 0xf0, 0xf4);
const PINK: Color32 = rgb(icon::PINK);
const ROSE: Color32 = rgb(icon::ROSE);
const PEACH: Color32 = Color32::from_rgb(0xff, 0xd9, 0xb3);
const LILAC: Color32 = Color32::from_rgb(0xe5, 0xd8, 0xfa);
const CREAM: Color32 = rgb(icon::CREAM);
const ERROR: Color32 = Color32::from_rgb(0xb3, 0x2a, 0x55);

const fn rgb([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
}

pub fn apply(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = BLUSH;
    visuals.window_fill = BLUSH;
    visuals.extreme_bg_color = CREAM;
    visuals.text_edit_bg_color = Some(CREAM);
    visuals.error_fg_color = ERROR;
    visuals.selection.bg_fill = PEACH;
    visuals.selection.stroke = Stroke::new(1.0, INK);

    let widgets = &mut visuals.widgets;
    for (widget, fill, border) in [
        (&mut widgets.noninteractive, BLUSH, PINK),
        (&mut widgets.inactive, PINK, PINK),
        (&mut widgets.hovered, LILAC, ROSE),
        (&mut widgets.active, PEACH, ROSE),
        (&mut widgets.open, PINK, ROSE),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.bg_stroke = Stroke::new(1.0, border);
        widget.fg_stroke = Stroke::new(1.5, INK);
        widget.corner_radius = CornerRadius::same(12);
    }

    ctx.set_theme(egui::Theme::Light);
    ctx.set_visuals_of(egui::Theme::Light, visuals);
    ctx.all_styles_mut(|style| {
        style.spacing.button_padding = egui::vec2(10.0, 4.0);
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    });
}

/// Reserves a strip and paints cat ears in it, so the widget added next looks like it has them.
pub fn cat_ears(ui: &mut egui::Ui) {
    let size = Vec2::new(ui.available_width(), 12.0);
    let (strip, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    // Reach past the spacing, so the next widget covers the bottom of the ears.
    let base = strip.bottom() + ui.spacing().item_spacing.y + 2.0;
    for center in [strip.right() - 88.0, strip.right() - 36.0] {
        let ear = |half_width: f32, top: f32| {
            vec![
                Pos2::new(center - half_width, base),
                Pos2::new(center, top),
                Pos2::new(center + half_width, base),
            ]
        };
        let outer =
            egui::Shape::convex_polygon(ear(16.0, strip.top()), PINK, Stroke::new(1.0, ROSE));
        let inner = egui::Shape::convex_polygon(ear(8.0, strip.top() + 7.0), ROSE, Stroke::NONE);
        ui.painter().extend([outer, inner]);
    }
}

/// Three claw marks in the middle of `area`.
pub fn claw_marks(painter: &egui::Painter, area: Rect) {
    for (offset, length) in [(-30.0, 90.0), (0.0, 120.0), (30.0, 90.0)] {
        let center = area.center() + Vec2::new(offset, 0.0);
        let along = Vec2::new(-0.35, 1.0).normalized() * length / 2.0;
        let across = along.normalized().rot90() * 4.0;
        // Pointed at both ends, like a real scratch.
        let points = vec![
            center - along,
            center + across,
            center + along,
            center - across,
        ];
        painter.add(egui::Shape::convex_polygon(points, PINK, Stroke::NONE));
    }
}
