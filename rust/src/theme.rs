//! Half-Life dark theme and custom UI helpers.

use egui::{
    Color32, FontData, FontDefinitions, FontFamily, FontId, Pos2, Rect, Rounding, Sense, Stroke,
    Style, Vec2, Visuals,
};
use std::f32::consts::TAU;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

// Colours taken from the banner (matching the Go version).
pub const BANNER_BLACK: Color32 = Color32::from_rgb(0x00, 0x01, 0x05);
pub const ORANGE: Color32 = Color32::from_rgb(0xf5, 0x7a, 0x28);
pub const SILVER: Color32 = Color32::from_rgb(0xc8, 0xca, 0xd0);
pub const STEEL: Color32 = Color32::from_rgb(0x14, 0x15, 0x1b);
pub const EDGE: Color32 = Color32::from_rgb(0x2c, 0x2e, 0x38);
pub const MUTED: Color32 = Color32::from_rgb(0x74, 0x77, 0x84);
pub const ERROR_BG: Color32 = Color32::from_rgb(0x2b, 0x14, 0x12);
pub const ERROR_FG: Color32 = Color32::from_rgb(0xff, 0x8a, 0x65);

// Blended hover/pressed orange tints over steel.
pub const HOVER_FILL: Color32 = Color32::from_rgb(0x4e, 0x2f, 0x1e);
pub const PRESSED_FILL: Color32 = Color32::from_rgb(0x76, 0x41, 0x21);

pub fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub fn bold_font(size: f32) -> FontId {
    FontId::new(size, bold_family())
}

fn find_system_font(fc_pattern: &str, fallbacks: &[&str]) -> Option<Vec<u8>> {
    if let Ok(out) = Command::new("fc-match")
        .args(["-f", "%{file}", fc_pattern])
        .output()
    {
        if out.status.success() {
            let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !path.is_empty() {
                if let Ok(bytes) = fs::read(&path) {
                    return Some(bytes);
                }
            }
        }
    }
    for path in fallbacks {
        let p = PathBuf::from(path);
        if let Ok(bytes) = fs::read(&p) {
            return Some(bytes);
        }
    }
    None
}

/// Loads the system sans-serif Regular and Bold fonts (e.g. Noto Sans / DejaVu Sans)
/// so text matches native Linux apps instead of egui's thin built-in Ubuntu-Light.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let regular = find_system_font(
        "sans-serif:style=Regular",
        &[
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        ],
    );
    let bold = find_system_font(
        "sans-serif:style=Bold",
        &[
            "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
            "/usr/share/fonts/noto/NotoSans-Bold.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
        ],
    );

    if let Some(bytes) = regular {
        fonts
            .font_data
            .insert("sys_regular".to_owned(), FontData::from_owned(bytes));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "sys_regular".to_owned());
    }

    let mut bold_list = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    if let Some(bytes) = bold {
        fonts
            .font_data
            .insert("sys_bold".to_owned(), FontData::from_owned(bytes));
        bold_list.insert(0, "sys_bold".to_owned());
    }
    fonts.families.insert(bold_family(), bold_list);

    ctx.set_fonts(fonts);
}

/// Applies the Half-Life dark theme to an egui context.
pub fn apply_theme(ctx: &egui::Context) {
    let mut style = Style::default();
    let mut visuals = Visuals::dark();

    visuals.panel_fill = BANNER_BLACK;
    visuals.window_fill = BANNER_BLACK;
    visuals.extreme_bg_color = STEEL;
    visuals.faint_bg_color = STEEL;
    visuals.override_text_color = Some(SILVER);
    visuals.selection.bg_fill = ORANGE;
    visuals.selection.stroke = Stroke::new(1.0_f32, BANNER_BLACK);

    let rounding = Rounding::same(3.0);

    visuals.widgets.noninteractive.bg_fill = STEEL;
    visuals.widgets.noninteractive.weak_bg_fill = STEEL;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, EDGE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, SILVER);
    visuals.widgets.noninteractive.rounding = rounding;

    visuals.widgets.inactive.bg_fill = STEEL;
    visuals.widgets.inactive.weak_bg_fill = STEEL;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, EDGE);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, SILVER);
    visuals.widgets.inactive.rounding = rounding;

    visuals.widgets.hovered.bg_fill = HOVER_FILL;
    visuals.widgets.hovered.weak_bg_fill = HOVER_FILL;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ORANGE);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.hovered.rounding = rounding;

    visuals.widgets.active.bg_fill = PRESSED_FILL;
    visuals.widgets.active.weak_bg_fill = PRESSED_FILL;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ORANGE);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.active.rounding = rounding;

    visuals.widgets.open.bg_fill = STEEL;
    visuals.widgets.open.weak_bg_fill = STEEL;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, ORANGE);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, SILVER);
    visuals.widgets.open.rounding = rounding;

    style.visuals = visuals;
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 8.0);
    ctx.set_style(style);
}

/// Draws a small bold orange section title followed by a thin horizontal line.
pub fn section_heading(ui: &mut egui::Ui, title: &str) {
    let row_h = 18.0;
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), row_h),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.label(
                egui::RichText::new(title)
                    .color(ORANGE)
                    .font(bold_font(12.0)),
            );
            let available = ui.available_width().max(0.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::new(available, row_h), Sense::hover());
            let y = rect.center().y;
            ui.painter().line_segment(
                [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
                Stroke::new(1.0_f32, EDGE),
            );
        },
    );
}

/// Draws a crisp vector gear icon button for opening settings.
pub fn gear_button(ui: &mut egui::Ui) -> egui::Response {
    let size = Vec2::splat(30.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    if response.hovered() || response.is_pointer_button_down_on() {
        let fill = if response.is_pointer_button_down_on() {
            PRESSED_FILL
        } else {
            HOVER_FILL
        };
        ui.painter().rect_filled(rect, Rounding::same(4.0), fill);
    }

    let color = if response.hovered() {
        Color32::WHITE
    } else {
        SILVER
    };
    draw_gear_icon(ui.painter(), rect.center(), 8.0, color);
    response.on_hover_text("Configure games")
}

/// Draws a small stop/kill icon button for killing all running games.
pub fn kill_all_button(ui: &mut egui::Ui, running_count: usize) -> egui::Response {
    let enabled = running_count > 0;
    let size = Vec2::splat(30.0);
    let (rect, response) = ui.allocate_exact_size(
        size,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );

    if enabled && (response.hovered() || response.is_pointer_button_down_on()) {
        let fill = if response.is_pointer_button_down_on() {
            PRESSED_FILL
        } else {
            ERROR_BG
        };
        ui.painter().rect_filled(rect, Rounding::same(4.0), fill);
    }

    let color = if !enabled {
        EDGE
    } else if response.hovered() {
        Color32::WHITE
    } else {
        ERROR_FG
    };

    // Clean stop square icon (■) matching the gear button's visual weight.
    let sq = Rect::from_center_size(rect.center(), Vec2::splat(11.0));
    ui.painter().rect_filled(sq, Rounding::same(2.0), color);

    let tip = if running_count == 0 {
        "No running games".to_string()
    } else if running_count == 1 {
        "Kill all running games (1 running)".to_string()
    } else {
        format!("Kill all running games ({running_count} running)")
    };
    response.on_hover_text(tip)
}

/// Inline kill button shown next to an individual running game's button.
pub fn kill_game_button(ui: &mut egui::Ui, title: &str) -> egui::Response {
    let size = Vec2::splat(38.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let (fill, stroke_color, icon_color) = if response.is_pointer_button_down_on() {
        (PRESSED_FILL, ORANGE, Color32::WHITE)
    } else if response.hovered() {
        (ERROR_BG, ERROR_FG, Color32::WHITE)
    } else {
        (ERROR_BG, EDGE, ERROR_FG)
    };

    ui.painter().rect(
        rect,
        Rounding::same(4.0),
        fill,
        Stroke::new(1.0_f32, stroke_color),
    );

    let sq = Rect::from_center_size(rect.center(), Vec2::splat(11.0));
    ui.painter().rect_filled(sq, Rounding::same(2.0), icon_color);

    response.on_hover_text(format!("Kill {title}"))
}

fn draw_gear_icon(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32) {
    let teeth = 8;
    let inner_r = radius * 0.72;
    let outer_r = radius;
    let hole_r = radius * 0.34;

    // Draw outer teeth as short radial strokes around the ring.
    for i in 0..teeth {
        let angle = (i as f32 / teeth as f32) * TAU;
        let dir = Vec2::new(angle.cos(), angle.sin());
        let p1 = center + dir * (inner_r * 0.85);
        let p2 = center + dir * outer_r;
        painter.line_segment([p1, p2], Stroke::new(radius * 0.34, color));
    }
    // Main ring.
    painter.circle_filled(center, inner_r, color);
    // Center cutout.
    painter.circle_filled(center, hole_r, BANNER_BLACK);
}

/// Full-width left-aligned game launch button.
pub fn game_button(ui: &mut egui::Ui, label: &str, enabled: bool) -> egui::Response {
    let desired = Vec2::new(ui.available_width(), 38.0);
    let (rect, response) = ui.allocate_exact_size(
        desired,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );

    let (fill, stroke_color, text_color) = if !enabled {
        (STEEL, EDGE, MUTED)
    } else if response.is_pointer_button_down_on() {
        (PRESSED_FILL, ORANGE, Color32::WHITE)
    } else if response.hovered() {
        (HOVER_FILL, ORANGE, Color32::WHITE)
    } else {
        (STEEL, Color32::TRANSPARENT, SILVER)
    };

    ui.painter().rect(
        rect,
        Rounding::same(4.0),
        fill,
        Stroke::new(1.0_f32, stroke_color),
    );

    let text_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 12.0, rect.top()),
        Pos2::new(rect.right() - 12.0, rect.bottom()),
    );
    ui.painter().text(
        Pos2::new(text_rect.left(), text_rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        bold_font(14.5),
        text_color,
    );

    response
}
