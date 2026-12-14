//! Cajal Glass (`HUD-01`) — Minimalist scientific HUD design system & widgets for `egui 0.29`.
//!
//! Pioneered in Inotation v0.4.4 by Juan Alejandro Oliva Trejo and refined through
//! cross-app adoption across ALEPH v0.7, Gifbox v0.2, and Outline (Lamina AG).
//!
//! Provides chromatic echo tokens, dual Dark Void / Light Archival surfaces & `egui::Visuals`
//! synchronization, frameless rounded shell chrome with outer-wing controls, drag-safe pod
//! widgets, baseline-locked `25 px` Row 2 layout primitives, and fractional-DPI stable floating
//! area helpers.

use egui::{
    Align, Align2, Color32, Context, FontFamily, FontId, Frame, Id, InnerResponse, Layout, Margin,
    Order, Pos2, Rect, Rounding, Sense, Stroke, Vec2, Visuals,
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

/// Companion tokens for non-HUD content surfaces (cards, plots, tables, subtle wells).
#[derive(Debug, Clone, Copy)]
pub struct CajalContentTokens {
    pub card_bg: Color32,
    pub subtle_bg: Color32,
    pub border: Color32,
    pub muted_fg: Color32,
}

/// Returns polarity-matched tokens for non-HUD content surfaces without requiring an accent color.
pub fn content_tokens(light_mode: bool) -> CajalContentTokens {
    if light_mode {
        CajalContentTokens {
            card_bg: Color32::from_rgb(252, 248, 246),
            subtle_bg: Color32::from_rgb(242, 238, 234),
            border: Color32::from_rgb(208, 202, 196),
            muted_fg: Color32::from_rgb(92, 98, 112),
        }
    } else {
        CajalContentTokens {
            card_bg: Color32::from_rgb(14, 17, 24),
            subtle_bg: Color32::from_rgb(22, 26, 35),
            border: Color32::from_rgb(42, 47, 60),
            muted_fg: Color32::from_rgb(156, 166, 184),
        }
    }
}

/// Full Dark Void / Light Archival surface palette.
#[derive(Debug, Clone)]
pub struct CajalSurfaceTokens {
    pub canvas_bg: Color32,
    pub pod_bg: Color32,
    pub card_bg: Color32,
    pub subtle_bg: Color32,
    pub border: Color32,
    pub pod_border: Color32,
    pub win_border: Color32,
    pub text_fg: Color32,
    pub muted_fg: Color32,
    pub shadow: egui::epaint::Shadow,
}

pub fn surface_tokens(accent: Color32, light_mode: bool) -> CajalSurfaceTokens {
    let cont = content_tokens(light_mode);
    if light_mode {
        CajalSurfaceTokens {
            canvas_bg: Color32::from_rgb(242, 239, 233),
            pod_bg: Color32::from_rgb(252, 247, 246),
            card_bg: cont.card_bg,
            subtle_bg: cont.subtle_bg,
            border: cont.border,
            pod_border: with_alpha(accent, 110),
            win_border: with_alpha(accent, 90),
            text_fg: Color32::from_rgb(24, 26, 32),
            muted_fg: cont.muted_fg,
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
            card_bg: cont.card_bg,
            subtle_bg: cont.subtle_bg,
            border: cont.border,
            pod_border: with_alpha(accent, 155),
            win_border: with_alpha(accent, 125),
            text_fg: Color32::from_rgb(238, 242, 248),
            muted_fg: cont.muted_fg,
            shadow: egui::epaint::Shadow {
                offset: Vec2::ZERO,
                blur: 18.0,
                spread: 1.0,
                color: with_alpha(accent, 42),
            },
        }
    }
}

/// Harmonizes `egui::Visuals` with active Cajal Glass polarity & accent so standard widgets
/// (checkboxes, combos, text inputs, scrollbars, popups, selection highlights) match Dark Void
/// or Light Archival automatically without stock grey/blue bleed-through.
pub fn apply_cajal_visuals(ctx: &Context, accent: Color32, light_mode: bool) {
    let surf = surface_tokens(accent, light_mode);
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
    visuals.faint_bg_color = surf.subtle_bg;
    visuals.override_text_color = Some(surf.text_fg);

    visuals.selection.bg_fill = with_alpha(accent, if light_mode { 58 } else { 66 });
    visuals.selection.stroke = Stroke::new(1.3_f32, accent);
    visuals.hyperlink_color = accent;

    visuals.widgets.noninteractive.bg_fill = surf.card_bg;
    visuals.widgets.noninteractive.weak_bg_fill = surf.card_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, surf.border);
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

/// Standard `14 px` rounded Cajal Glass HUD pod `Frame` (`16 x 10` inner margin + ambient glow).
pub fn pod_frame(accent: Color32, light_mode: bool) -> Frame {
    let tokens = surface_tokens(accent, light_mode);
    Frame::none()
        .fill(tokens.pod_bg)
        .stroke(Stroke::new(1.1_f32, tokens.pod_border))
        .rounding(Rounding::same(14.0_f32))
        .inner_margin(Margin::symmetric(16.0, 10.0))
        .shadow(tokens.shadow)
}

/// Standard floating popup, menu, or `[ F1 ]` shortcut sheet `Frame` (`13 px` rounding,
/// `16 × 16` fractional-DPI-clean inner margin, accented hairline rim, soft drop shadow).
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
        .inner_margin(Margin::symmetric(16.0, 16.0))
        .shadow(egui::epaint::Shadow {
            offset: Vec2::new(0.0, 8.0),
            blur: 24.0,
            spread: 0.0,
            color: Color32::from_black_alpha(if light_mode { 42 } else { 145 }),
        })
}

/// Precomputed responsive layout metrics for a centered two-row HUD pod with outer-wing clearance.
#[derive(Debug, Clone, Copy)]
pub struct PodLayoutMetrics {
    pub wing_pad: f32,
    pub inner_w: f32,
    pub pod_outer_w: f32,
    pub pod_x: f32,
    pub pod_y: f32,
    pub row1_extra_pad: f32,
    pub row2_gap: f32,
    pub row2_w: f32,
}

/// Computes centered pod geometry preserving outer wings (`112 px` wide / `96 px` compact)
/// so outer-corner window controls never overlap the floating pod.
pub fn compute_pod_layout(
    screen: Rect,
    row1_core_w: f32,
    row1_section_count: usize,
    row2_core_w: f32,
    row2_item_count: usize,
) -> PodLayoutMetrics {
    let min_section_gap = 16.0_f32;
    let sections = row1_section_count.max(1) as f32;
    let row1_min_w = row1_core_w + sections * min_section_gap;

    let min_row2_gap = 16.0_f32;
    let r2_gaps = row2_item_count.saturating_sub(1).max(1) as f32;
    let row2_min_w = if row2_item_count <= 1 {
        row2_core_w
    } else {
        row2_core_w + r2_gaps * min_row2_gap
    };

    let wing_pad = if screen.width() >= 1120.0 {
        112.0
    } else {
        96.0
    };
    let max_row_w = (screen.width() - 2.0 * (wing_pad + 16.0)).max(320.0);
    let desired_pod_w = (screen.width() * 0.80)
        .clamp(row1_min_w.min(max_row_w), 1160.0_f32)
        .min(max_row_w);
    let inner_w = desired_pod_w.max(row2_min_w).min(max_row_w);

    let section_gap = if inner_w >= row1_min_w {
        ((inner_w - row1_core_w - 2.0) / sections).max(min_section_gap)
    } else {
        min_section_gap
    };
    let row1_extra_pad = (section_gap - 7.5).max(0.0);

    let row2_gap = if row2_item_count <= 1 {
        0.0
    } else if inner_w >= row2_min_w {
        let max_fit = ((inner_w - row2_core_w - 2.0) / r2_gaps).max(min_row2_gap);
        section_gap.clamp(22.0, 44.0).min(max_fit)
    } else {
        min_row2_gap
    };
    let row2_w = if row2_item_count <= 1 {
        row2_core_w
    } else {
        row2_core_w + r2_gaps * row2_gap
    };

    let pod_outer_w = (inner_w + 32.0).min((screen.width() - 16.0).max(200.0));
    let pod_x = (screen.left() + ((screen.width() - pod_outer_w) * 0.5).max(8.0)).round();
    PodLayoutMetrics {
        wing_pad,
        inner_w,
        pod_outer_w,
        pod_x,
        pod_y: (screen.top() + 12.0).round(),
        row1_extra_pad,
        row2_gap,
        row2_w,
    }
}

/// Registers an OS-window drag sensor across empty pod background (`>= 5.0 px` deadzone)
/// before child widgets so buttons/sliders keep priority and never swallow clicks.
pub fn register_pod_window_drag(ui: &mut egui::Ui, ctx: &Context, pod_rect: Rect, id_salt: &str) {
    if !pod_rect.is_positive() {
        return;
    }
    let bg_drag = ui.interact(pod_rect, ui.make_persistent_id(id_salt), Sense::drag());
    let moved_far = ctx.input(|i| match (i.pointer.press_origin(), i.pointer.interact_pos()) {
        (Some(a), Some(b)) => a.distance(b) >= 5.0,
        _ => false,
    });
    if bg_drag.dragged() && moved_far {
        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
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

/// Measures width of a standard `25 px` pill button for centered Row 1 / Row 2 math.
pub fn measure_pill_w(ctx: &Context, label: &str) -> f32 {
    let w = ctx.fonts(|f| {
        f.layout_no_wrap(
            label.to_string(),
            FontId::new(12.5, FontFamily::Proportional),
            Color32::WHITE,
        )
        .size()
        .x
    });
    (w + 18.0).max(48.0)
}

/// Measures width of the `[● Menu]` brand handle (`28 px` tall).
pub fn measure_brand_menu_w(ctx: &Context, label: &str) -> f32 {
    let w = ctx.fonts(|f| {
        f.layout_no_wrap(
            label.to_string(),
            FontId::new(13.0, FontFamily::Monospace),
            Color32::WHITE,
        )
        .size()
        .x
    });
    w + 30.0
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
            6.4_f32,
            with_alpha(accent, if light_mode { 45 } else { 58 }),
        );
        p.circle_filled(dot_c, 4.1_f32, accent);
        let by = row_baseline_y(p, rect.center().y);
        paint_baseline_text(p, rect.left() + 22.0, by, label, font, fg);
    }

    response
}

/// Renders a drag-safe `28 × 28 px` Row 1 vector icon tile with the signature Cajal Glass
/// filled active outer halo (`rect.expand(2.5)` @ `10 px` rounding), `enabled` state, and
/// optional `status_pip` indicator. Chain `.on_hover_text(...)` on the returned `Response`.
pub fn draw_icon_tile(
    ui: &mut egui::Ui,
    active: bool,
    enabled: bool,
    status_pip: bool,
    accent: Color32,
    light_mode: bool,
    paint_glyph: impl FnOnce(&egui::Painter, Pos2, Color32),
) -> egui::Response {
    let sense = if enabled {
        Sense::click_and_drag()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(28.0), sense);

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let rounding = Rounding::same(8.0_f32);
        if active && enabled {
            painter.rect_filled(
                rect.expand(2.5),
                Rounding::same(10.0_f32),
                with_alpha(accent, if light_mode { 55 } else { 70 }),
            );
        }

        let (bg, border) = chip_style(active, response.hovered(), enabled, accent, light_mode);
        painter.rect(rect, rounding, bg, border);

        let fg = if !enabled {
            if light_mode {
                Color32::from_rgb(155, 160, 170)
            } else {
                Color32::from_rgb(95, 102, 118)
            }
        } else if active {
            contrast_ink(accent)
        } else if light_mode {
            Color32::from_rgb(24, 26, 32)
        } else {
            Color32::from_rgb(238, 242, 248)
        };
        paint_glyph(painter, rect.center(), fg);

        if status_pip && enabled && !active {
            painter.circle_filled(
                Pos2::new(rect.right() - 4.5, rect.top() + 4.5),
                2.3_f32,
                accent,
            );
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
            painter.circle_stroke(c, 13.6_f32, Stroke::new(2.0_f32, ring_col));
            painter.circle_stroke(c, 12.2_f32, Stroke::new(1.8_f32, pod_bg));
            painter.circle_filled(c, 11.2_f32, raw);
        } else {
            let r = if response.hovered() { 10.6_f32 } else { 9.5_f32 };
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

    response.on_hover_text(format!("{channel}: {}", cajal_color_name(channel)))
}

/// Renders a drag-safe, baseline-locked `25 px` pill button (`Sense::click_and_drag()`).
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

/// Renders a crisp drag-safe `26 × 25 px` stepper pill (`◀` / `▶`, `−` / `+`).
pub fn draw_compact_step_pill(
    ui: &mut egui::Ui,
    glyph: &str,
    enabled: bool,
    accent: Color32,
    light_mode: bool,
) -> egui::Response {
    let sense = if enabled {
        Sense::click_and_drag()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(26.0, 25.0), sense);
    if ui.is_rect_visible(rect) {
        let (bg, border) = chip_style(false, resp.hovered(), enabled, accent, light_mode);
        let fg = if !enabled {
            if light_mode {
                Color32::from_rgb(140, 145, 156)
            } else {
                Color32::from_rgb(100, 106, 120)
            }
        } else if light_mode {
            Color32::from_rgb(24, 26, 32)
        } else {
            Color32::from_rgb(240, 244, 250)
        };
        let p = ui.painter();
        p.rect(rect, Rounding::same(7.0_f32), bg, border);
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            glyph,
            FontId::new(11.5, FontFamily::Proportional),
            fg,
        );
    }
    resp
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

/// Renders a standard `[ key ]  description` row for `[ F1 ]` shortcut modals.
pub fn draw_shortcut_row(
    ui: &mut egui::Ui,
    key_label: &str,
    desc: &str,
    accent: Color32,
    light_mode: bool,
) {
    let tokens = surface_tokens(accent, light_mode);
    let key_bg = if light_mode {
        Color32::from_rgba_unmultiplied(236, 232, 230, 255)
    } else {
        Color32::from_rgba_unmultiplied(24, 28, 38, 255)
    };
    let border_col = with_alpha(accent, if light_mode { 75 } else { 95 });
    ui.horizontal(|ui| {
        let badge_txt = format!("[ {key_label} ]");
        let g = ui.fonts(|f| {
            f.layout_no_wrap(
                badge_txt.clone(),
                FontId::new(11.5, FontFamily::Monospace),
                accent,
            )
        });
        let w = (g.size().x + 12.0).max(58.0);
        let (r, _) = ui.allocate_exact_size(Vec2::new(w, 21.0), Sense::hover());
        ui.painter()
            .rect_filled(r, Rounding::same(5.0_f32), key_bg);
        ui.painter()
            .rect_stroke(r, Rounding::same(5.0_f32), Stroke::new(1.0_f32, border_col));
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            &badge_txt,
            FontId::new(11.5, FontFamily::Monospace),
            accent,
        );
        ui.add_space(6.0);
        let (dr, _) = ui.allocate_exact_size(
            Vec2::new(ui.available_width().max(40.0), 21.0),
            Sense::hover(),
        );
        ui.painter().text(
            Pos2::new(dr.left(), dr.center().y),
            Align2::LEFT_CENTER,
            desc,
            FontId::new(12.5, FontFamily::Proportional),
            tokens.text_fg,
        );
    });
}

/// Renders frameless outer-wing window controls (`− □ ×` on Right, `× − □` on Left).
/// Only Close `×` mirrors the active pod accent color; includes Restore glyph + tooltips.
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

    let resp = egui::Area::new(Id::new("cajal_glass_win_controls"))
        .order(Order::Foreground)
        .fixed_pos(Pos2::new(x.round(), y.round()))
        .constrain(false)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for kind in order {
                    let (rect, btn) = ui.allocate_exact_size(btn_size, Sense::click_and_drag());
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
                            if is_max {
                                let back = Rect::from_center_size(
                                    Pos2::new(c.x + 1.2, c.y - 1.2),
                                    Vec2::splat(6.5),
                                );
                                let front = Rect::from_center_size(
                                    Pos2::new(c.x - 1.2, c.y + 1.2),
                                    Vec2::splat(6.5),
                                );
                                p.rect_stroke(
                                    back,
                                    Rounding::same(1.0_f32),
                                    Stroke::new(1.3_f32, ink),
                                );
                                p.rect_stroke(
                                    front,
                                    Rounding::same(1.0_f32),
                                    Stroke::new(1.4_f32, ink),
                                );
                            } else {
                                let sq = Rect::from_center_size(c, Vec2::splat(8.2));
                                p.rect_stroke(
                                    sq,
                                    Rounding::same(1.3_f32),
                                    Stroke::new(1.45_f32, ink),
                                );
                            }
                        }
                    }

                    let tip = match kind {
                        Kind::Min => "Minimize Window",
                        Kind::Max => {
                            if is_max {
                                "Restore Window [ F11 ]"
                            } else {
                                "Maximize Window [ F11 ]"
                            }
                        }
                        Kind::Close => "Close Window [ Ctrl+Q ]",
                    };
                    if btn.on_hover_text(tip).clicked() {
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

/// Configuration for frameless 8-direction edge resizing and top-wing dragging.
#[derive(Debug, Clone, Copy)]
pub struct FramelessChromeConfig {
    /// Disable while modal sheets, screenshot selection, or active canvas drags are open.
    pub enabled: bool,
    /// Height from the top edge (`px`) where dragging outside the pod & window buttons moves the window.
    pub drag_top_h: f32,
    /// Edge border zone (`px`) for 8-direction OS window resize cursors.
    pub resize_edge: f32,
}

impl Default for FramelessChromeConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            drag_top_h: 34.0,
            resize_edge: 6.0,
        }
    }
}

/// Handles 8-direction edge resizing and top-strip drag moving for frameless `Cajal Glass` windows.
/// Call near the start of `App::update` so `.with_decorations(false)` windows remain resizable.
pub fn handle_frameless_window_chrome(
    ctx: &Context,
    top_pod_rect: Rect,
    win_ctrl_rect: Rect,
    cfg: FramelessChromeConfig,
) -> bool {
    if !cfg.enabled {
        return false;
    }
    let (is_maximized, hover_pos, primary_pressed) = ctx.input(|i| {
        (
            i.viewport().maximized.unwrap_or(false),
            i.pointer.hover_pos().or_else(|| i.pointer.interact_pos()),
            i.pointer.button_pressed(egui::PointerButton::Primary),
        )
    });
    if is_maximized {
        return false;
    }
    let Some(pos) = hover_pos else {
        return false;
    };
    let screen = ctx.screen_rect();
    if !screen.contains(pos) {
        return false;
    }

    let edge = cfg.resize_edge;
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

    if pos.y <= screen.top() + cfg.drag_top_h
        && !top_pod_rect.contains(pos)
        && !win_ctrl_rect.expand(4.0).contains(pos)
        && primary_pressed
    {
        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        return true;
    }
    false
}

/// Paints the crisp `1.1 px` accented perimeter rim around a frameless `16 px` rounded window shell.
pub fn paint_rounded_window_rim(ctx: &Context, accent: Color32, light_mode: bool) {
    let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    if is_maximized {
        return;
    }
    let screen = ctx.screen_rect();
    let tokens = surface_tokens(accent, light_mode);
    let painter = ctx.layer_painter(egui::LayerId::new(
        Order::Foreground,
        Id::new("cajal_glass_rounded_win_border"),
    ));
    painter.rect_stroke(
        screen.shrink(0.6),
        Rounding::same(16.0_f32),
        Stroke::new(1.1_f32, tokens.win_border),
    );
}

/// Shows a floating `egui::Area` anchored inside `bounds` (e.g., `CENTER_CENTER` for splash cards
/// or `RIGHT_BOTTOM` for zoom/status HUDs) while avoiding `egui::Area::pivot(...)` 1-ULP
/// ping-pong oscillations on fractional DPI scales (`1.25×`, `1.5×`, `1.75×`).
///
/// Internally, the area is always positioned with a `LEFT_TOP` pivot at integer-rounded
/// coordinates computed from a hysteresis-cached size (`> 0.5 pt` update deadband), ensuring
/// bit-for-bit identical glyph tessellation across reactive mouse-move repaints.
#[allow(clippy::too_many_arguments)]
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
        && cached_sz.is_none_or(|prev| {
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
        if prev_w.is_none_or(|p| (p - measured_w).abs() > 0.5) {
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

/// Renders a quiet, auto-fading, fractional-DPI-stable floating toast pill directly beneath
/// the HUD pod (replaces docked bottom status bars). Returns `true` if clicked to dismiss.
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

    let screen = ctx.screen_rect();
    let inset_y = (anchor_y - screen.top()).max(0.0);
    let mut dismissed = false;
    show_stable_anchored_area(
        ctx,
        Id::new("cajal_glass_floating_toast"),
        Align2::CENTER_TOP,
        screen,
        Vec2::new(0.0, inset_y),
        Vec2::new(220.0, 32.0),
        Order::Foreground,
        |ui| {
            let resp = Frame::none()
                .fill(bg)
                .rounding(Rounding::same(10.0_f32))
                .stroke(Stroke::new(1.1_f32, rim))
                .inner_margin(Margin::symmetric(16.0, 8.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let (dot_r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                        ui.painter().circle_filled(
                            dot_r.center(),
                            3.5_f32,
                            with_alpha(accent, (f * 255.0) as u8),
                        );
                        ui.label(egui::RichText::new(message).size(12.5).color(fg));
                    });
                })
                .response;
            if resp.interact(Sense::click()).clicked() {
                dismissed = true;
            }
        },
    );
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
                    Layout::left_to_right(Align::Center),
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
                        let r3 = draw_compact_step_pill(
                            ui,
                            "▶",
                            true,
                            Color32::from_rgb(0, 229, 255),
                            false,
                        )
                        .rect;
                        rects.extend([b, r1, r2, r3]);
                    },
                );
            });
        });
        for r in &rects {
            assert!((r.min.y - rects[0].min.y).abs() < 0.01);
            assert!((r.height() - 25.0).abs() < 0.01);
        }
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
                    Layout::left_to_right(Align::Center),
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
    fn pod_layout_preserves_wing_clearance() {
        let wide = Rect::from_min_size(Pos2::ZERO, Vec2::new(1400.0, 900.0));
        let m_wide = compute_pod_layout(wide, 680.0, 3, 460.0, 4);
        assert!(m_wide.pod_x >= 104.0);
        assert!(m_wide.pod_x + m_wide.pod_outer_w <= 1400.0 - 104.0);

        let narrow = Rect::from_min_size(Pos2::ZERO, Vec2::new(860.0, 640.0));
        let m_narrow = compute_pod_layout(narrow, 540.0, 3, 420.0, 4);
        assert!(m_narrow.pod_x >= 92.0);
        assert!(m_narrow.pod_x + m_narrow.pod_outer_w <= 860.0 - 92.0);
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

    #[test]
    fn stable_centered_area_has_zero_fractional_dpi_jitter() {
        for &ppp in &[1.0_f32, 1.25, 1.5, 1.75, 2.0] {
            for &win_h in &[885.0_f32, 899.0, 900.0, 901.0, 902.0, 1152.0] {
                let ctx = Context::default();
                ctx.set_pixels_per_point(ppp);
                let mut settled: Option<(Pos2, f32)> = None;

                for frame in 0..8 {
                    let raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, win_h))),
                        time: Some(frame as f64 * 0.05),
                        events: vec![egui::Event::PointerMoved(Pos2::new(
                            120.0 + frame as f32 * 15.0,
                            200.0,
                        ))],
                        ..Default::default()
                    };
                    let out = ctx.run(raw, |ctx| {
                        let bounds =
                            Rect::from_min_max(Pos2::new(0.0, 74.0), Pos2::new(1440.0, win_h));
                        show_stable_centered_area(
                            ctx,
                            Id::new("test_splash_card"),
                            bounds,
                            Vec2::new(430.0, 260.0),
                            Order::Middle,
                            |ui| {
                                Frame::none()
                                    .inner_margin(Margin::same(22.0))
                                    .show(ui, |ui| {
                                        ui.set_width(386.0);
                                        ui.vertical_centered(|ui| {
                                            ui.label(
                                                egui::RichText::new("Splash Title")
                                                    .size(26.0)
                                                    .strong(),
                                            );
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
                            egui::epaint::Primitive::Mesh(m) => {
                                m.vertices.first().map(|v| v.pos.y)
                            }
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
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, 901.0))),
                    events: vec![egui::Event::PointerMoved(Pos2::new(
                        50.0 + frame as f32 * 20.0,
                        300.0,
                    ))],
                    ..Default::default()
                };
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
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 200.0))),
                    ..Default::default()
                };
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
