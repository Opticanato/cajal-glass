//! Cajal Glass (`HUD-01`) — Minimalist scientific HUD helpers for `egui 0.29`.
//!
//! Pioneered in Inotation v0.4.4 by Juan Alejandro Oliva Trejo and refined through
//! cross-app adoption in ALEPH v0.7.

use egui::{
    Align, Align2, Color32, Context, FontFamily, FontId, Frame, Margin, Pos2, Rect, Rounding,
    Sense, Stroke, Vec2, Visuals,
};

/// Standard 5 categorical Cajal colors (`1..=5`), plus `6` White and `7` Black.
pub const NUM_CAJAL_COLORS: usize = 5;
pub const TOTAL_COLORS: usize = 7;

pub const CAJAL_COLORS: [[u8; 3]; NUM_CAJAL_COLORS] = [
    [0, 229, 255],   // 1: Cyan
    [255, 107, 187], // 2: Pink
    [57, 255, 20],   // 3: Lime
    [124, 77, 255],  // 4: Purple
    [255, 179, 0],   // 5: Amber
];

pub const COLOR_NAMES: [&str; NUM_CAJAL_COLORS] = ["Cyan", "Pink", "Lime", "Purple", "Amber"];

pub fn cajal_color_rgb(channel: u8) -> [u8; 3] {
    match channel {
        1..=5 => CAJAL_COLORS[(channel - 1) as usize],
        6 => [245, 245, 245], // White
        7 => [18, 20, 26],    // Black
        _ => CAJAL_COLORS[0],
    }
}

pub fn cajal_color_name(channel: u8) -> &'static str {
    match channel {
        1..=5 => COLOR_NAMES[(channel - 1) as usize],
        6 => "White",
        7 => "Black",
        _ => COLOR_NAMES[0],
    }
}

#[inline]
pub fn with_alpha(col: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha)
}

/// Returns `(raw_ink_color, visible_ui_accent)` so pure White/Black ink stays legible on UI rims.
pub fn ui_accent(channel: u8, light_mode: bool) -> (Color32, Color32) {
    let [r, g, b] = cajal_color_rgb(channel);
    let raw = Color32::from_rgb(r, g, b);
    let ui = if !light_mode && channel == 7 {
        Color32::from_rgb(226, 232, 240)
    } else if light_mode && channel == 6 {
        Color32::from_rgb(24, 26, 32)
    } else {
        raw
    };
    (raw, ui)
}

/// High-contrast foreground ink for active filled buttons/pills.
pub fn contrast_ink(col: Color32) -> Color32 {
    let luma = 0.299 * col.r() as f32 + 0.587 * col.g() as f32 + 0.114 * col.b() as f32;
    if luma > 140.0 {
        Color32::from_rgb(16, 18, 24)
    } else {
        Color32::from_rgb(248, 250, 252)
    }
}

/// Standard Dark Void / Light Archival surface palette.
pub struct CajalSurfaceTokens {
    pub canvas_bg: Color32,
    pub pod_bg: Color32,
    pub pod_border: Color32,
    pub win_border: Color32,
    pub text_fg: Color32,
    pub shadow: egui::epaint::Shadow,
}

pub fn surface_tokens(accent: Color32, light_mode: bool) -> CajalSurfaceTokens {
    if light_mode {
        CajalSurfaceTokens {
            canvas_bg: Color32::from_rgb(242, 239, 233),
            pod_bg: Color32::from_rgb(252, 247, 246),
            pod_border: with_alpha(accent, 110),
            win_border: with_alpha(accent, 90),
            text_fg: Color32::from_rgb(24, 26, 32),
            shadow: egui::epaint::Shadow {
                offset: Vec2::new(0.0, 4.0),
                blur: 14.0,
                spread: 0.0,
                color: Color32::from_black_alpha(26),
            },
        }
    } else {
        CajalSurfaceTokens {
            canvas_bg: Color32::from_rgb(8, 9, 12),
            pod_bg: Color32::from_rgb(12, 14, 20),
            pod_border: with_alpha(accent, 155),
            win_border: with_alpha(accent, 125),
            text_fg: Color32::from_rgb(238, 242, 248),
            shadow: egui::epaint::Shadow {
                offset: Vec2::ZERO,
                blur: 18.0,
                spread: 1.0,
                color: with_alpha(accent, 42),
            },
        }
    }
}

/// Companion tokens for non-HUD content surfaces (cards, plots, tables, subtle wells).
pub struct CajalContentTokens {
    pub card_bg: Color32,
    pub subtle_bg: Color32,
    pub border: Color32,
    pub muted_fg: Color32,
}

pub fn content_tokens(light_mode: bool) -> CajalContentTokens {
    if light_mode {
        CajalContentTokens {
            card_bg: Color32::from_rgb(252, 248, 246),
            subtle_bg: Color32::from_rgb(243, 239, 234),
            border: Color32::from_rgb(208, 202, 196),
            muted_fg: Color32::from_rgb(92, 98, 112),
        }
    } else {
        CajalContentTokens {
            card_bg: Color32::from_rgb(14, 17, 24),
            subtle_bg: Color32::from_rgb(22, 26, 35),
            border: Color32::from_rgb(38, 44, 58),
            muted_fg: Color32::from_rgb(156, 166, 184),
        }
    }
}

/// Harmonizes `egui::Visuals` so standard widgets (checkboxes, combos, text inputs,
/// scrollbars, popups) inside content panels match Dark Void or Light Archival cleanly.
pub fn apply_cajal_visuals(ctx: &Context, accent: Color32, light_mode: bool) {
    let surf = surface_tokens(accent, light_mode);
    let cont = content_tokens(light_mode);
    let mut visuals = if light_mode {
        Visuals::light()
    } else {
        Visuals::dark()
    };

    visuals.panel_fill = surf.canvas_bg;
    visuals.window_fill = surf.pod_bg;
    visuals.extreme_bg_color = if light_mode {
        Color32::from_rgb(246, 242, 237)
    } else {
        Color32::from_rgb(10, 12, 17)
    };
    visuals.faint_bg_color = cont.subtle_bg;
    visuals.override_text_color = Some(surf.text_fg);

    visuals.selection.bg_fill = with_alpha(accent, if light_mode { 58 } else { 66 });
    visuals.selection.stroke = Stroke::new(1.3_f32, accent);
    visuals.hyperlink_color = accent;

    visuals.widgets.noninteractive.bg_fill = cont.card_bg;
    visuals.widgets.noninteractive.weak_bg_fill = cont.card_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, cont.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, surf.text_fg);
    visuals.widgets.noninteractive.rounding = Rounding::same(8.0_f32);

    let (idle_fill, idle_stroke) = chip_style(false, false, true, accent, light_mode);
    let (hov_fill, hov_stroke) = chip_style(false, true, true, accent, light_mode);

    visuals.widgets.inactive.bg_fill = idle_fill;
    visuals.widgets.inactive.weak_bg_fill = idle_fill;
    visuals.widgets.inactive.bg_stroke = idle_stroke;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.1_f32, surf.text_fg);
    visuals.widgets.inactive.rounding = Rounding::same(7.0_f32);

    visuals.widgets.hovered.bg_fill = hov_fill;
    visuals.widgets.hovered.weak_bg_fill = hov_fill;
    visuals.widgets.hovered.bg_stroke = hov_stroke;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.3_f32, surf.text_fg);
    visuals.widgets.hovered.rounding = Rounding::same(7.0_f32);

    visuals.widgets.active.bg_fill = with_alpha(accent, if light_mode { 220 } else { 235 });
    visuals.widgets.active.weak_bg_fill = with_alpha(accent, if light_mode { 220 } else { 235 });
    visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, contrast_ink(accent));
    visuals.widgets.active.rounding = Rounding::same(7.0_f32);

    visuals.widgets.open.bg_fill = hov_fill;
    visuals.widgets.open.weak_bg_fill = hov_fill;
    visuals.widgets.open.bg_stroke = Stroke::new(1.3_f32, with_alpha(accent, 180));
    visuals.widgets.open.fg_stroke = Stroke::new(1.2_f32, surf.text_fg);
    visuals.widgets.open.rounding = Rounding::same(7.0_f32);

    visuals.window_rounding = Rounding::same(13.0_f32);
    visuals.window_stroke = Stroke::new(1.15_f32, surf.pod_border);
    visuals.menu_rounding = Rounding::same(11.0_f32);
    visuals.popup_shadow = egui::epaint::Shadow {
        offset: Vec2::new(0.0, 8.0),
        blur: 20.0,
        spread: 0.0,
        color: Color32::from_black_alpha(if light_mode { 34 } else { 130 }),
    };

    ctx.set_visuals(visuals);
}

pub fn chip_style(
    active: bool,
    hovered: bool,
    enabled: bool,
    accent: Color32,
    light_mode: bool,
) -> (Color32, Stroke) {
    if !enabled {
        let (bg, rim) = if light_mode {
            (
                Color32::from_rgb(245, 241, 240),
                Color32::from_rgb(220, 215, 214),
            )
        } else {
            (Color32::from_rgb(18, 20, 26), Color32::from_rgb(34, 38, 48))
        };
        return (bg, Stroke::new(1.25_f32, rim));
    }
    if active {
        return (accent, Stroke::new(1.5_f32, accent));
    }
    let bg = match (hovered, light_mode) {
        (true, true) => Color32::from_rgb(229, 224, 223),
        (true, false) => Color32::from_rgb(33, 37, 47),
        (false, true) => Color32::from_rgb(240, 236, 235),
        (false, false) => Color32::from_rgb(24, 27, 34),
    };
    let border = if hovered {
        Stroke::new(1.4_f32, with_alpha(accent, 195))
    } else if light_mode {
        Stroke::new(1.35_f32, Color32::from_rgb(204, 199, 198))
    } else {
        Stroke::new(1.35_f32, Color32::from_rgb(46, 51, 63))
    };
    (bg, border)
}

/// Computes shared typographic baseline Y inside a vertically centered `25 px` row.
pub fn row_baseline_y(painter: &egui::Painter, rect_center_y: f32) -> f32 {
    let ref_galley = painter.layout_no_wrap(
        "Ag".to_string(),
        FontId::new(12.5, FontFamily::Proportional),
        Color32::WHITE,
    );
    let glyph_baseline = ref_galley
        .rows
        .first()
        .and_then(|r| r.glyphs.first())
        .map_or(ref_galley.size().y * 0.78, |g| g.pos.y);
    rect_center_y - ref_galley.size().y * 0.5 + glyph_baseline
}

/// Paints text pinned to `baseline_y` so Proportional & Monospace items sit flush.
pub fn paint_baseline_text(
    painter: &egui::Painter,
    x: f32,
    baseline_y: f32,
    text: &str,
    font: FontId,
    color: Color32,
) {
    let galley = painter.layout_no_wrap(text.to_string(), font, color);
    let glyph_baseline = galley
        .rows
        .first()
        .and_then(|r| r.glyphs.first())
        .map_or(galley.size().y * 0.78, |g| g.pos.y);
    painter.galley(Pos2::new(x, baseline_y - glyph_baseline), galley, color);
}

/// Paints a flat `25 px` baseline-locked monospace context badge (e.g. `Thin Line [ Q ]` or `Plot [ 2 ]`).
pub fn paint_flat_mono_badge(
    ui: &mut egui::Ui,
    text: &str,
    size: f32,
    color: Color32,
) -> egui::Response {
    let font = FontId::new(size, FontFamily::Monospace);
    let w = ui
        .painter()
        .layout_no_wrap(text.to_string(), font.clone(), color)
        .size()
        .x;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w + 2.0, 25.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let by = row_baseline_y(p, rect.center().y);
        paint_baseline_text(p, rect.left(), by, text, font, color);
    }
    resp
}

/// Renders the whisper-quiet Cajal Glass `[● Menu]` handle (`28 px` tall, zero resting box,
/// glowing orb + monospace label, soft accent hover wash, drag-safe `Sense::click_and_drag()`).
pub fn draw_brand_menu_handle(
    ui: &mut egui::Ui,
    label: &str,
    active: bool,
    accent: Color32,
    light_mode: bool,
) -> egui::Response {
    let font = FontId::new(13.0, FontFamily::Monospace);
    let fg = if light_mode {
        Color32::from_rgb(24, 26, 32)
    } else {
        Color32::from_rgb(238, 242, 248)
    };
    let text_w = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), fg)
        .size()
        .x;
    let desired = Vec2::new(text_w + 30.0, 28.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click_and_drag());

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        if active || response.hovered() {
            p.rect_filled(
                rect,
                Rounding::same(8.0_f32),
                with_alpha(accent, if active { 42 } else { 28 }),
            );
        }
        let dot_c = Pos2::new(rect.left() + 11.0, rect.center().y);
        p.circle_filled(
            dot_c,
            6.4,
            with_alpha(accent, if light_mode { 45 } else { 58 }),
        );
        p.circle_filled(dot_c, 4.1, accent);
        let by = row_baseline_y(p, rect.center().y);
        paint_baseline_text(p, rect.left() + 22.0, by, label, font, fg);
    }

    response
}

/// Renders a drag-safe `28 × 28 px` Row 1 vector icon tile with the signature Cajal Glass
/// filled active outer halo (`rect.expand(2.5)` @ `10 px` rounding) and optional status pip.
pub fn draw_icon_tile(
    ui: &mut egui::Ui,
    selected: bool,
    status_pip: bool,
    accent: Color32,
    light_mode: bool,
    paint_glyph: impl FnOnce(&egui::Painter, Pos2, Color32),
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click_and_drag());

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let rounding = Rounding::same(8.0_f32);
        if selected {
            painter.rect_filled(
                rect.expand(2.5),
                Rounding::same(10.0_f32),
                with_alpha(accent, if light_mode { 55 } else { 70 }),
            );
        }

        let (bg, border) = chip_style(selected, response.hovered(), true, accent, light_mode);
        painter.rect(rect, rounding, bg, border);

        let fg = if selected {
            contrast_ink(accent)
        } else if light_mode {
            Color32::from_rgb(24, 26, 32)
        } else {
            Color32::from_rgb(238, 242, 248)
        };
        paint_glyph(painter, rect.center(), fg);

        if status_pip && !selected {
            painter.circle_filled(Pos2::new(rect.right() - 4.5, rect.top() + 4.5), 2.3, accent);
        }
    }

    response
}

/// Renders a `24 × 24 px` circular Cajal color swatch (`Sense::click_and_drag()`) with active
/// cutout gap and outer accent ring. Intended for apps where color channels are a primary tool
/// (e.g. annotation, segmentation masks) or as an optional preference inside `Menu`.
pub fn draw_color_dot(
    ui: &mut egui::Ui,
    channel: u8,
    selected: bool,
    pod_bg: Color32,
    light_mode: bool,
) -> egui::Response {
    let (raw, ring_col) = ui_accent(channel, light_mode);
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click_and_drag());

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let c = rect.center();
        if selected {
            painter.circle_stroke(c, 13.6, Stroke::new(2.0_f32, ring_col));
            painter.circle_stroke(c, 12.2, Stroke::new(1.8_f32, pod_bg));
            painter.circle_filled(c, 11.2, raw);
        } else {
            let r = if response.hovered() { 10.6 } else { 9.5 };
            painter.circle_filled(c, r, raw);
            let rim = if response.hovered() {
                with_alpha(ring_col, 210)
            } else if light_mode && channel == 6 {
                Color32::from_rgb(165, 168, 178)
            } else if !light_mode && channel == 7 {
                Color32::from_rgb(90, 96, 112)
            } else {
                Color32::from_rgba_unmultiplied(255, 255, 255, if light_mode { 0 } else { 32 })
            };
            if rim.a() > 0 {
                painter.circle_stroke(c, r, Stroke::new(1.2_f32, rim));
            }
        }
    }

    response
}

/// Renders a drag-safe `25 px` pill button (`Sense::click_and_drag()`).
pub fn draw_pill_button(
    ui: &mut egui::Ui,
    label: &str,
    active: bool,
    enabled: bool,
    accent: Color32,
    light_mode: bool,
) -> egui::Response {
    let font = FontId::new(12.5, FontFamily::Proportional);
    let text_col = if !enabled {
        if light_mode {
            Color32::from_rgb(135, 140, 152)
        } else {
            Color32::from_rgb(125, 132, 145)
        }
    } else if active {
        contrast_ink(accent)
    } else if light_mode {
        Color32::from_rgb(24, 26, 32)
    } else {
        Color32::from_rgb(240, 244, 250)
    };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), text_col);
    let desired_size = Vec2::new((galley.size().x + 18.0).max(48.0), 25.0);
    let sense = if enabled {
        Sense::click_and_drag()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(desired_size, sense);

    if ui.is_rect_visible(rect) {
        let (bg, border) = chip_style(active, response.hovered(), enabled, accent, light_mode);
        let painter = ui.painter();
        painter.rect(rect, Rounding::same(7.0_f32), bg, border);
        let baseline_y = row_baseline_y(painter, rect.center().y);
        let text_x = rect.center().x - galley.size().x * 0.5;
        paint_baseline_text(painter, text_x, baseline_y, label, font, text_col);
    }

    response
}

/// Renders `[Label] [Slider Track] [Monospace Value]` inside one flat `25 px` rect.
#[allow(clippy::too_many_arguments)]
pub fn draw_labeled_slider(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    step: f32,
    enabled: bool,
    accent: Color32,
    light_mode: bool,
    value_text: String,
    tooltip: &str,
) -> bool {
    let min = *range.start();
    let max = *range.end();
    let span = (max - min).max(1e-5);

    let label_fg = if light_mode {
        Color32::from_rgb(20, 22, 28)
    } else {
        Color32::from_rgb(250, 252, 255)
    };
    let val_fg = if !enabled {
        if light_mode {
            Color32::from_rgb(95, 100, 112)
        } else {
            Color32::from_rgb(205, 210, 222)
        }
    } else {
        label_fg
    };

    let lbl_font = FontId::new(12.5, FontFamily::Proportional);
    let val_font = FontId::new(12.5, FontFamily::Monospace);
    let lbl_w = ui
        .painter()
        .layout_no_wrap(label.to_string(), lbl_font.clone(), label_fg)
        .size()
        .x;
    let val_w = ui
        .painter()
        .layout_no_wrap(value_text.clone(), val_font.clone(), val_fg)
        .size()
        .x
        + 2.0;
    let lever_w = 78.0_f32;
    let gap = 6.0_f32;

    let sense = if enabled {
        Sense::click_and_drag()
    } else {
        Sense::hover()
    };
    let (full_rect, resp) =
        ui.allocate_exact_size(Vec2::new(lbl_w + gap + lever_w + gap + val_w, 25.0), sense);
    let rect = Rect::from_min_size(
        Pos2::new(full_rect.min.x + lbl_w + gap, full_rect.min.y),
        Vec2::new(lever_w, 25.0),
    );
    let val_x = rect.right() + gap;

    let mut changed = false;
    if enabled {
        if let Some(ptr) = resp.interact_pointer_pos() {
            if resp.dragged()
                || (resp.clicked() && ptr.x >= rect.left() - 4.0 && ptr.x <= rect.right() + 6.0)
            {
                let left = rect.left() + 7.0;
                let right = rect.right() - 7.0;
                let t = ((ptr.x - left) / (right - left).max(1.0)).clamp(0.0, 1.0);
                let mut raw = min + t * span;
                if step > 0.0 {
                    raw = (raw / step).round() * step;
                }
                let clamped = raw.clamp(min, max);
                if (clamped - *value).abs() > 1e-4 {
                    *value = clamped;
                    changed = true;
                }
            }
        }
    }

    if ui.is_rect_visible(full_rect) {
        let left = rect.left() + 7.0;
        let right = rect.right() - 7.0;
        let cy = full_rect.center().y;
        let baseline_y = row_baseline_y(ui.painter(), cy);
        let t = ((*value - min) / span).clamp(0.0, 1.0);
        let split_x = left + t * (right - left);

        let track_h = 7.0_f32;
        let track_bg = if light_mode {
            Color32::from_rgb(56, 58, 66)
        } else {
            Color32::from_rgb(50, 52, 60)
        };
        let active_col = if enabled {
            accent
        } else if light_mode {
            Color32::from_rgb(165, 172, 185)
        } else {
            Color32::from_rgb(75, 78, 90)
        };

        let painter = ui.painter();
        paint_baseline_text(
            painter,
            full_rect.left(),
            baseline_y,
            label,
            lbl_font,
            label_fg,
        );

        let full_track = Rect::from_min_max(
            Pos2::new(left, cy - track_h * 0.5),
            Pos2::new(right, cy + track_h * 0.5),
        );
        painter.rect_filled(full_track, Rounding::same(3.5_f32), track_bg);

        if split_x > left + 1.0 {
            let active_track = Rect::from_min_max(
                Pos2::new(left, cy - track_h * 0.5),
                Pos2::new(split_x, cy + track_h * 0.5),
            );
            painter.rect_filled(
                active_track,
                Rounding::same(3.5_f32),
                with_alpha(active_col, 190),
            );
        }

        let knob_center = Pos2::new(split_x, cy);
        let knob_r = if enabled && (resp.hovered() || resp.dragged()) {
            8.0_f32
        } else {
            7.0_f32
        };
        if enabled {
            painter.circle_filled(knob_center, knob_r + 2.5, with_alpha(active_col, 55));
        }
        painter.circle_filled(knob_center, knob_r, active_col);

        paint_baseline_text(painter, val_x, baseline_y, &value_text, val_font, val_fg);
    }

    resp.on_hover_text(tooltip);
    changed
}

/// Renders frameless outer-wing window controls (`− □ ×` on Right, `× − □` on Left).
/// Only Close `×` mirrors the active pod accent color.
pub fn render_wing_window_controls(
    ctx: &Context,
    accent: Color32,
    light_mode: bool,
    controls_left: bool,
) -> Rect {
    let screen = ctx.screen_rect();
    let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));

    let btn_size = Vec2::splat(24.0);
    let gap = 4.0_f32;
    let cluster_w = 3.0 * btn_size.x + 2.0 * gap;
    let outer_inset = if screen.width() >= 1120.0 {
        16.0_f32
    } else {
        12.0_f32
    };
    let x = if controls_left {
        screen.left() + outer_inset
    } else {
        (screen.right() - outer_inset - cluster_w).max(screen.left() + 8.0)
    };
    let y = screen.top() + 24.0;

    #[derive(Clone, Copy)]
    enum Kind {
        Min,
        Max,
        Close,
    }
    let order = if controls_left {
        [Kind::Close, Kind::Min, Kind::Max]
    } else {
        [Kind::Min, Kind::Max, Kind::Close]
    };

    let idle_ink = if light_mode {
        Color32::from_rgba_unmultiplied(24, 26, 32, 130)
    } else {
        Color32::from_rgba_unmultiplied(226, 232, 240, 118)
    };
    let hover_ink = if light_mode {
        Color32::from_rgb(15, 20, 28)
    } else {
        Color32::WHITE
    };
    let idle_hover_bg = if light_mode {
        Color32::from_rgba_unmultiplied(0, 0, 0, 16)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 20)
    };

    let resp = egui::Area::new(egui::Id::new("cajal_glass_win_controls"))
        .order(egui::Order::Foreground)
        .fixed_pos(Pos2::new(x, y))
        .constrain(false)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for kind in order {
                    let (rect, btn) = ui.allocate_exact_size(btn_size, Sense::click());
                    let hovered = btn.hovered();
                    let c = rect.center();
                    let p = ui.painter();

                    match kind {
                        Kind::Close => {
                            if hovered {
                                p.rect_filled(
                                    rect,
                                    Rounding::same(7.0_f32),
                                    with_alpha(accent, 34),
                                );
                                p.circle_filled(c, 9.5_f32, with_alpha(accent, 22));
                            }
                            let s = 4.2_f32;
                            let st = Stroke::new(if hovered { 1.9_f32 } else { 1.65_f32 }, accent);
                            p.line_segment(
                                [Pos2::new(c.x - s, c.y - s), Pos2::new(c.x + s, c.y + s)],
                                st,
                            );
                            p.line_segment(
                                [Pos2::new(c.x + s, c.y - s), Pos2::new(c.x - s, c.y + s)],
                                st,
                            );
                        }
                        Kind::Min => {
                            if hovered {
                                p.rect_filled(rect, Rounding::same(7.0_f32), idle_hover_bg);
                            }
                            let ink = if hovered { hover_ink } else { idle_ink };
                            p.line_segment(
                                [Pos2::new(c.x - 4.5, c.y + 0.5), Pos2::new(c.x + 4.5, c.y + 0.5)],
                                Stroke::new(1.55_f32, ink),
                            );
                        }
                        Kind::Max => {
                            if hovered {
                                p.rect_filled(rect, Rounding::same(7.0_f32), idle_hover_bg);
                            }
                            let ink = if hovered { hover_ink } else { idle_ink };
                            let sq = Rect::from_center_size(c, Vec2::splat(8.2));
                            p.rect_stroke(sq, Rounding::same(1.3_f32), Stroke::new(1.45_f32, ink));
                        }
                    }

                    if btn.clicked() {
                        match kind {
                            Kind::Min => {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                            }
                            Kind::Max => {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
                            }
                            Kind::Close => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                        }
                    }
                }
            });
        });

    resp.response.rect
}

/// Handles 8-direction `6 px` frameless window edge resizing plus empty top-wing dragging.
/// Call near the start of `App::update` so `.with_decorations(false)` windows remain resizable.
pub fn handle_frameless_window_chrome(
    ctx: &Context,
    top_pod_rect: Rect,
    win_ctrl_rect: Rect,
) -> bool {
    let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    if is_maximized {
        return false;
    }

    let (hover_pos, primary_pressed) = ctx.input(|i| {
        (
            i.pointer.hover_pos(),
            i.pointer.button_pressed(egui::PointerButton::Primary),
        )
    });
    let Some(pos) = hover_pos else {
        return false;
    };
    let screen = ctx.screen_rect();
    if !screen.contains(pos) {
        return false;
    }

    let edge = 6.0_f32;
    let on_left = pos.x <= screen.left() + edge;
    let on_right = pos.x >= screen.right() - edge;
    let on_top = pos.y <= screen.top() + edge;
    let on_bottom = pos.y >= screen.bottom() - edge;

    let resize_dir = match (on_left, on_right, on_top, on_bottom) {
        (true, false, true, false) => Some((
            egui::ResizeDirection::NorthWest,
            egui::CursorIcon::ResizeNorthWest,
        )),
        (false, true, true, false) => Some((
            egui::ResizeDirection::NorthEast,
            egui::CursorIcon::ResizeNorthEast,
        )),
        (true, false, false, true) => Some((
            egui::ResizeDirection::SouthWest,
            egui::CursorIcon::ResizeSouthWest,
        )),
        (false, true, false, true) => Some((
            egui::ResizeDirection::SouthEast,
            egui::CursorIcon::ResizeSouthEast,
        )),
        (true, false, false, false) => Some((
            egui::ResizeDirection::West,
            egui::CursorIcon::ResizeHorizontal,
        )),
        (false, true, false, false) => Some((
            egui::ResizeDirection::East,
            egui::CursorIcon::ResizeHorizontal,
        )),
        (false, false, true, false) => Some((
            egui::ResizeDirection::North,
            egui::CursorIcon::ResizeVertical,
        )),
        (false, false, false, true) => Some((
            egui::ResizeDirection::South,
            egui::CursorIcon::ResizeVertical,
        )),
        _ => None,
    };

    if let Some((dir, cursor)) = resize_dir {
        ctx.set_cursor_icon(cursor);
        if primary_pressed {
            ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(dir));
            return true;
        }
        return false;
    }

    let drag_top_h = 34.0_f32;
    if pos.y <= screen.top() + drag_top_h
        && !top_pod_rect.contains(pos)
        && !win_ctrl_rect.expand(4.0).contains(pos)
        && primary_pressed
    {
        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        return true;
    }
    false
}

/// Paints the crisp `1.1 px` accented perimeter rim around the frameless `16 px` rounded window.
pub fn paint_rounded_window_rim(ctx: &Context, accent: Color32, light_mode: bool) {
    let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    if is_maximized {
        return;
    }
    let screen = ctx.screen_rect();
    let tokens = surface_tokens(accent, light_mode);
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("cajal_glass_rounded_win_border"),
    ));
    painter.rect_stroke(
        screen.shrink(0.6),
        Rounding::same(16.0_f32),
        Stroke::new(1.1_f32, tokens.win_border),
    );
}

/// Returns a Cajal Glass floating popup/sheet `Frame` (`13 px` rounding, accented hairline rim, shadow)
/// for custom `Order::Foreground` popovers, modals, and `[ F1 ]` help sheets.
pub fn glass_popup_frame(accent: Color32, light_mode: bool) -> Frame {
    let bg = if light_mode {
        Color32::from_rgba_unmultiplied(252, 247, 246, 250)
    } else {
        Color32::from_rgba_unmultiplied(12, 14, 20, 248)
    };
    Frame::none()
        .fill(bg)
        .rounding(Rounding::same(13.0_f32))
        .stroke(Stroke::new(
            1.2_f32,
            with_alpha(accent, if light_mode { 135 } else { 170 }),
        ))
        .inner_margin(Margin::symmetric(16.0, 14.0))
        .shadow(egui::epaint::Shadow {
            offset: Vec2::new(0.0, 8.0),
            blur: 24.0,
            spread: 0.0,
            color: Color32::from_black_alpha(if light_mode { 42 } else { 145 }),
        })
}

/// Renders a quiet, auto-fading floating toast pill directly beneath the HUD pod
/// (replaces docked bottom status bars). Returns `true` if clicked to dismiss.
pub fn render_floating_toast(
    ctx: &Context,
    anchor_y: f32,
    message: &str,
    fade: f32,
    accent: Color32,
    light_mode: bool,
) -> bool {
    let f = fade.clamp(0.0, 1.0);
    if f <= 0.01 {
        return false;
    }
    let alpha = (f * 244.0) as u8;
    let bg = if light_mode {
        Color32::from_rgba_unmultiplied(252, 247, 246, alpha)
    } else {
        Color32::from_rgba_unmultiplied(12, 14, 20, alpha)
    };
    let fg = if light_mode {
        Color32::from_rgba_unmultiplied(24, 26, 32, (f * 255.0) as u8)
    } else {
        Color32::from_rgba_unmultiplied(240, 244, 250, (f * 255.0) as u8)
    };
    let rim = with_alpha(accent, (f * if light_mode { 130.0 } else { 170.0 }) as u8);

    let mut dismissed = false;
    egui::Area::new(egui::Id::new("cajal_glass_floating_toast"))
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_TOP, Vec2::new(0.0, anchor_y - ctx.screen_rect().top()))
        .interactable(true)
        .show(ctx, |ui| {
            let resp = Frame::none()
                .fill(bg)
                .rounding(Rounding::same(10.0_f32))
                .stroke(Stroke::new(1.1_f32, rim))
                .inner_margin(Margin::symmetric(14.0, 6.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let (dot_r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                        ui.painter().circle_filled(
                            dot_r.center(),
                            3.5,
                            with_alpha(accent, (f * 255.0) as u8),
                        );
                        ui.label(egui::RichText::new(message).size(12.5).color(fg));
                    });
                })
                .response;
            if resp.interact(Sense::click()).clicked() {
                dismissed = true;
            }
        });
    dismissed
}

/// Paints the specimen-first Cajal Glass empty-canvas wordmark and centered instructions
/// directly onto the full-bleed void (zero heavy cards/boxes). Returns the painted text block
/// `Rect` so callers can optionally float unboxed action pills right below it.
pub fn render_empty_canvas_message(
    ui: &egui::Ui,
    title: &str,
    body: &str,
    title_color_override: Option<Color32>,
    light_mode: bool,
) -> Rect {
    let avail = ui.available_rect_before_wrap();
    let painter = ui.painter_at(avail);
    let title_col = title_color_override.unwrap_or_else(|| {
        if light_mode {
            Color32::from_rgb(24, 26, 34)
        } else {
            Color32::from_rgb(240, 245, 255)
        }
    });
    let hint_col = if light_mode {
        Color32::from_rgb(60, 65, 80)
    } else {
        Color32::from_rgb(150, 155, 170)
    };

    let title_galley = painter.layout_no_wrap(
        title.to_string(),
        FontId::new(42.0, FontFamily::Monospace),
        title_col,
    );
    let mut job = egui::text::LayoutJob::simple(
        body.to_string(),
        FontId::new(16.5, FontFamily::Proportional),
        hint_col,
        (avail.width() - 80.0).clamp(240.0, 960.0),
    );
    job.halign = Align::Center;
    let body_galley = painter.layout_job(job);

    let gap_y = 18.0_f32;
    let total_h = title_galley.size().y + gap_y + body_galley.size().y;
    let top_y = (avail.center().y - total_h * 0.5).max(avail.top() + 32.0);
    let block_w = title_galley.size().x.max(body_galley.size().x);

    painter.galley(
        Pos2::new(avail.center().x - title_galley.size().x * 0.5, top_y),
        title_galley.clone(),
        title_col,
    );
    painter.galley(
        Pos2::new(avail.center().x, top_y + title_galley.size().y + gap_y),
        body_galley,
        hint_col,
    );

    Rect::from_min_size(
        Pos2::new(avail.center().x - block_w * 0.5, top_y),
        Vec2::new(block_w, total_h),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_accent_remaps_invisible_extremes() {
        let (_, dark_black_accent) = ui_accent(7, false);
        assert_eq!(dark_black_accent, Color32::from_rgb(226, 232, 240));

        let (_, light_white_accent) = ui_accent(6, true);
        assert_eq!(light_white_accent, Color32::from_rgb(24, 26, 32));
    }

    #[test]
    fn flat_row_widgets_share_exact_vertical_bounds() {
        let ctx = Context::default();
        let mut val = 0.5_f32;
        let mut rects: Vec<Rect> = Vec::new();
        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 200.0))),
            ..Default::default()
        };
        let _ = ctx.run(raw, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(600.0, 25.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        let b = paint_flat_mono_badge(
                            ui,
                            "Plot [ 2 ]",
                            12.5,
                            Color32::from_rgb(0, 229, 255),
                        )
                        .rect;
                        let r1 = draw_pill_button(
                            ui,
                            "Fit [ F ]",
                            false,
                            true,
                            Color32::from_rgb(0, 229, 255),
                            false,
                        )
                        .rect;
                        let mut v1 = val;
                        draw_labeled_slider(
                            ui,
                            "Size",
                            &mut v1,
                            1.0..=20.0,
                            0.5,
                            true,
                            Color32::from_rgb(0, 229, 255),
                            false,
                            "1.5px".to_string(),
                            "Size",
                        );
                        val = v1;
                        let r2 = draw_pill_button(
                            ui,
                            "Filled",
                            true,
                            true,
                            Color32::from_rgb(0, 229, 255),
                            false,
                        )
                        .rect;
                        rects.push(b);
                        rects.push(r1);
                        rects.push(r2);
                    },
                );
            });
        });
        assert!((rects[0].min.y - rects[1].min.y).abs() < 0.01);
        assert!((rects[1].min.y - rects[2].min.y).abs() < 0.01);
        assert!((rects[0].height() - 25.0).abs() < 0.01);
        assert!((rects[1].height() - 25.0).abs() < 0.01);
        assert!((rects[2].height() - 25.0).abs() < 0.01);
    }

    #[test]
    fn row1_menu_handle_and_icon_tiles_align_at_28px() {
        let ctx = Context::default();
        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 200.0))),
            ..Default::default()
        };
        let mut menu_rect = Rect::NOTHING;
        let mut tile_rect = Rect::NOTHING;
        let _ = ctx.run(raw, |ctx| {
            apply_cajal_visuals(ctx, Color32::from_rgb(0, 229, 255), false);
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(600.0, 28.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        menu_rect = draw_brand_menu_handle(
                            ui,
                            "Menu",
                            false,
                            Color32::from_rgb(0, 229, 255),
                            false,
                        )
                        .rect;
                        tile_rect = draw_icon_tile(
                            ui,
                            true,
                            false,
                            Color32::from_rgb(0, 229, 255),
                            false,
                            |p, c, fg| {
                                p.circle_stroke(c, 5.0, Stroke::new(1.5_f32, fg));
                            },
                        )
                        .rect;
                    },
                );
            });
        });
        assert!((menu_rect.height() - 28.0).abs() < 0.01);
        assert!((tile_rect.width() - 28.0).abs() < 0.01);
        assert!((tile_rect.height() - 28.0).abs() < 0.01);
        assert!((menu_rect.min.y - tile_rect.min.y).abs() < 0.01);
    }

    #[test]
    fn wing_window_controls_anchor_outer_edges() {
        let ctx = Context::default();
        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1400.0, 900.0))),
            ..Default::default()
        };
        let mut right_rect = Rect::NOTHING;
        let _ = ctx.run(raw.clone(), |ctx| {
            right_rect =
                render_wing_window_controls(ctx, Color32::from_rgb(0, 229, 255), false, false);
        });
        assert!(right_rect.right() <= 1400.0 - 15.0 && right_rect.left() >= 1400.0 - 110.0);

        let mut left_rect = Rect::NOTHING;
        let _ = ctx.run(raw, |ctx| {
            left_rect =
                render_wing_window_controls(ctx, Color32::from_rgb(0, 229, 255), false, true);
        });
        assert!(left_rect.left() >= 15.0 && left_rect.right() <= 110.0);
    }
}
