//! Cajal Glass (`HUD-01`) — Minimalist scientific HUD helpers for `egui 0.29`.
//!
//! Pioneered in Inotation v0.4.4 by Juan Alejandro Oliva Trejo.

use egui::{
    Align, Align2, Color32, Context, FontFamily, FontId, Id, InnerResponse, Layout, Order, Pos2,
    Rect, Rounding, Sense, Stroke, Vec2,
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
        painter.text(rect.center(), Align2::CENTER_CENTER, label, font, text_col);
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
        .order(egui::Order::Middle)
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

/// Shows a floating `egui::Area` anchored inside `bounds` (e.g., `CENTER_CENTER` for splash cards
/// or `RIGHT_BOTTOM` for zoom/status HUDs) while avoiding `egui::Area::pivot(...)` 1-ULP
/// ping-pong oscillations on fractional DPI scales (`1.25×`, `1.5×`, `1.75×`).
///
/// Internally, the area is always positioned with a `LEFT_TOP` pivot at integer-rounded
/// coordinates computed from a hysteresis-cached size (`> 0.5 pt` update deadband), ensuring
/// bit-for-bit identical glyph tessellation across reactive mouse-move repaints.
pub fn show_stable_anchored_area<R>(
    ctx: &Context,
    id: Id,
    anchor: Align2,
    bounds: Rect,
    inset: Vec2,
    est_size: Vec2,
    order: Order,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> InnerResponse<R> {
    let size_id = id.with("cajal_stable_size");
    let cached_sz: Option<Vec2> = ctx.data(|d| d.get_temp(size_id));
    let sz = cached_sz.unwrap_or(est_size);

    let x = match anchor.x() {
        Align::Min => bounds.min.x + inset.x,
        Align::Center => bounds.center().x - sz.x * 0.5 + inset.x,
        Align::Max => bounds.max.x - inset.x - sz.x,
    };
    let y = match anchor.y() {
        Align::Min => bounds.min.y + inset.y,
        Align::Center => bounds.center().y - sz.y * 0.5 + inset.y,
        Align::Max => bounds.max.y - inset.y - sz.y,
    };
    let top_left = Pos2::new(x.round(), y.round());

    let resp = egui::Area::new(id)
        .order(order)
        .fixed_pos(top_left)
        .show(ctx, add_contents);

    let measured = resp.response.rect.size().round();
    if measured.x > 1.0
        && measured.y > 1.0
        && cached_sz.map_or(true, |prev| {
            (measured.x - prev.x).abs() > 0.5 || (measured.y - prev.y).abs() > 0.5
        })
    {
        ctx.data_mut(|d| d.insert_temp(size_id, measured));
        ctx.request_repaint();
    }
    resp
}

/// Convenience wrapper around [`show_stable_anchored_area`] for centered splash cards and modal
/// overlays that must stay rock-solid under fractional display scaling (`1.25×`, `1.75×`).
pub fn show_stable_centered_area<R>(
    ctx: &Context,
    id: Id,
    bounds: Rect,
    est_size: Vec2,
    order: Order,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> InnerResponse<R> {
    show_stable_anchored_area(
        ctx,
        id,
        Align2::CENTER_CENTER,
        bounds,
        Vec2::ZERO,
        est_size,
        order,
        add_contents,
    )
}

/// Renders a fixed-height horizontally centered contextual toolbar row without frame-1 left flash
/// or vertical height jitter across mode switches.
///
/// On the first frame for a given `id`, the row is measured inside an invisible off-layout child
/// `Ui` before painting. If the measured width exceeds `ui.available_width()`, it falls back
/// gracefully to `ui.horizontal_wrapped`.
pub fn centered_fixed_row(
    ui: &mut egui::Ui,
    id: Id,
    row_h: f32,
    mut add_contents: impl FnMut(&mut egui::Ui),
) {
    let avail = ui.available_width();
    let prev_w: Option<f32> = ui.ctx().data(|d| d.get_temp(id));
    let w = match prev_w {
        Some(w) => w,
        None => {
            let mut probe = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt((id, "_cajal_measure"))
                    .invisible()
                    .max_rect(Rect::from_min_size(
                        ui.cursor().min,
                        Vec2::new(avail.max(2000.0), row_h),
                    ))
                    .layout(Layout::left_to_right(Align::Center)),
            );
            let inner = probe.horizontal(|ui| {
                add_contents(ui);
            });
            let measured_w = inner.response.rect.width();
            ui.ctx().data_mut(|d| d.insert_temp(id, measured_w));
            measured_w
        }
    };

    if w <= avail + 1.0 {
        let lead = ((avail - w) * 0.5).max(0.0).round();
        let (outer_rect, _) = ui.allocate_exact_size(Vec2::new(avail, row_h), Sense::hover());
        let child_rect = Rect::from_min_max(
            Pos2::new(outer_rect.min.x + lead, outer_rect.min.y),
            outer_rect.max,
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(child_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        let inner = child.horizontal(|ui| {
            add_contents(ui);
        });
        let measured_w = inner.response.rect.width();
        if prev_w.map_or(true, |p| (p - measured_w).abs() > 0.5) {
            ui.ctx().data_mut(|d| d.insert_temp(id, measured_w));
            if prev_w.is_some() {
                ui.ctx().request_repaint();
            }
        }
    } else {
        ui.horizontal_wrapped(|ui| {
            add_contents(ui);
        });
    }
}

/// Computes integer-rounded leading horizontal space to center a fixed-width button/CTA group
/// inside a container of width `avail_width` (e.g., splash card or dialog footer buttons).
pub fn centered_lead_space(avail_width: f32, item_widths: &[f32], gap: f32) -> f32 {
    if item_widths.is_empty() {
        return 0.0;
    }
    let items_sum: f32 = item_widths.iter().copied().sum();
    let gaps = (item_widths.len().saturating_sub(1) as f32) * gap.max(0.0);
    ((avail_width - (items_sum + gaps)) * 0.5).max(0.0).round()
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
                        rects.push(r1);
                        rects.push(r2);
                    },
                );
            });
        });
        assert!((rects[0].min.y - rects[1].min.y).abs() < 0.01);
        assert!((rects[0].height() - 25.0).abs() < 0.01);
        assert!((rects[1].height() - 25.0).abs() < 0.01);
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
            right_rect = render_wing_window_controls(ctx, Color32::from_rgb(0, 229, 255), false, false);
        });
        assert!(right_rect.right() <= 1400.0 - 15.0 && right_rect.left() >= 1400.0 - 110.0);

        let mut left_rect = Rect::NOTHING;
        let _ = ctx.run(raw, |ctx| {
            left_rect = render_wing_window_controls(ctx, Color32::from_rgb(0, 229, 255), false, true);
        });
        assert!(left_rect.left() >= 15.0 && left_rect.right() <= 110.0);
    }

    #[test]
    fn stable_centered_area_has_zero_fractional_dpi_jitter() {
        for &ppp in &[1.0_f32, 1.25, 1.5, 1.75, 2.0] {
            for &win_h in &[885.0_f32, 899.0, 900.0, 901.0, 902.0, 1152.0] {
                let ctx = Context::default();
                ctx.set_pixels_per_point(ppp);
                let mut settled: Option<(Pos2, f32)> = None;

                for frame in 0..8 {
                    let mut raw = egui::RawInput::default();
                    raw.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, win_h)));
                    raw.time = Some(frame as f64 * 0.05);
                    raw.events.push(egui::Event::PointerMoved(Pos2::new(
                        120.0 + frame as f32 * 15.0,
                        200.0,
                    )));
                    let out = ctx.run(raw, |ctx| {
                        let bounds = Rect::from_min_max(
                            Pos2::new(0.0, 74.0),
                            Pos2::new(1440.0, win_h),
                        );
                        show_stable_centered_area(
                            ctx,
                            Id::new("test_splash_card"),
                            bounds,
                            Vec2::new(430.0, 260.0),
                            Order::Middle,
                            |ui| {
                                egui::Frame::none()
                                    .inner_margin(egui::Margin::same(22.0))
                                    .show(ui, |ui| {
                                        ui.set_width(386.0);
                                        ui.vertical_centered(|ui| {
                                            ui.label(egui::RichText::new("Splash Title").size(26.0).strong());
                                            ui.label("Subtitle line");
                                        });
                                        ui.add_space(12.0);
                                        ui.horizontal(|ui| {
                                            let gap = 10.0;
                                            let lead = centered_lead_space(
                                                ui.available_width(),
                                                &[175.0, 155.0],
                                                gap,
                                            );
                                            ui.spacing_mut().item_spacing.x = gap;
                                            if lead > 0.0 {
                                                ui.add_space(lead);
                                            }
                                            let _ = ui.add(
                                                egui::Button::new("Primary")
                                                    .min_size(Vec2::new(175.0, 34.0)),
                                            );
                                            let _ = ui.add(
                                                egui::Button::new("Secondary")
                                                    .min_size(Vec2::new(155.0, 34.0)),
                                            );
                                        });
                                    });
                            },
                        );
                    });

                    if frame < 3 {
                        continue;
                    }
                    let title_shape = out.shapes.iter().find_map(|cs| match &cs.shape {
                        egui::Shape::Text(ts) if ts.galley.text() == "Splash Title" => {
                            Some((ts.pos, cs.clone()))
                        }
                        _ => None,
                    });
                    let (tpos, cs) = title_shape.expect("Splash Title should render");
                    let prims = ctx.tessellate(vec![cs], ppp);
                    let glyph_y = prims
                        .iter()
                        .find_map(|p| match &p.primitive {
                            egui::epaint::Primitive::Mesh(m) => m.vertices.first().map(|v| v.pos.y),
                            _ => None,
                        })
                        .expect("Splash Title glyph mesh should exist");
                    match settled {
                        None => settled = Some((tpos, glyph_y)),
                        Some((exp_pos, exp_gy)) => {
                            assert_eq!(
                                tpos, exp_pos,
                                "text pos drifted at ppp={ppp}, win_h={win_h}, frame={frame}"
                            );
                            assert_eq!(
                                glyph_y, exp_gy,
                                "glyph mesh y drifted at ppp={ppp}, win_h={win_h}, frame={frame}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn stable_anchored_area_locks_bottom_right_corner() {
        for &ppp in &[1.25_f32, 1.75] {
            let ctx = Context::default();
            ctx.set_pixels_per_point(ppp);
            let bounds = Rect::from_min_max(Pos2::new(0.0, 74.0), Pos2::new(1440.0, 901.0));
            let mut settled_rect: Option<Rect> = None;

            for frame in 0..7 {
                let mut raw = egui::RawInput::default();
                raw.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, 901.0)));
                raw.events.push(egui::Event::PointerMoved(Pos2::new(
                    50.0 + frame as f32 * 20.0,
                    300.0,
                )));
                let mut rect = Rect::NOTHING;
                let _ = ctx.run(raw, |ctx| {
                    rect = show_stable_anchored_area(
                        ctx,
                        Id::new("test_zoom_hud"),
                        Align2::RIGHT_BOTTOM,
                        bounds,
                        Vec2::new(12.0, 10.0),
                        Vec2::new(180.0, 28.0),
                        Order::Middle,
                        |ui| {
                            ui.label("1024×768 · 100%");
                        },
                    )
                    .response
                    .rect;
                });
                if frame >= 3 {
                    assert!(rect.max.x <= bounds.max.x - 10.0);
                    assert!(rect.max.y <= bounds.max.y - 8.0);
                    match settled_rect {
                        None => settled_rect = Some(rect),
                        Some(exp) => assert_eq!(rect, exp, "corner HUD drifted at ppp={ppp}"),
                    }
                }
            }
        }
    }

    #[test]
    fn centered_fixed_row_preserves_height_across_modes() {
        let ctx = Context::default();
        let mut expected_max_y: Option<f32> = None;
        for (mode, labels) in [
            (0u8, vec!["Sketch", "Style"]),
            (1u8, vec!["Fill", "Brush", "Eraser", "Annotate", "Compare"]),
        ] {
            for frame in 0..2 {
                let mut raw = egui::RawInput::default();
                raw.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 200.0)));
                let mut bar_max_y = 0.0_f32;
                let _ = ctx.run(raw, |ctx| {
                    egui::TopBottomPanel::top("test_tb").show(ctx, |ui| {
                        centered_fixed_row(ui, Id::new(("test_row", mode)), 28.0, |ui| {
                            for lbl in &labels {
                                let _ = ui.button(*lbl);
                            }
                        });
                        bar_max_y = ui.max_rect().max.y;
                    });
                });
                match expected_max_y {
                    None => expected_max_y = Some(bar_max_y),
                    Some(exp) => assert_eq!(
                        bar_max_y, exp,
                        "toolbar row height shifted on mode={mode} frame={frame}"
                    ),
                }
            }
        }
    }

    #[test]
    fn centered_lead_space_math_is_exact_and_clamped() {
        assert_eq!(centered_lead_space(386.0, &[175.0, 155.0], 10.0), 23.0);
        assert_eq!(centered_lead_space(200.0, &[175.0, 155.0], 10.0), 0.0);
        assert_eq!(centered_lead_space(300.0, &[], 10.0), 0.0);
    }
}
