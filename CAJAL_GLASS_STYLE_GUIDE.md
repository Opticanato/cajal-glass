# The **Cajal Glass** Design System (`HUD-01`)
### A Minimalist Scientific Interface Standard for Rust & `egui`

> **Origin:** Pioneered in **Inotation `v0.4.4`** — crafted for scientists inspecting microscopy images, multi-page TIFFs, segmentation masks, and figures where every pixel of specimen canvas matters and controls must feel surgical, effortless, and distraction-free.

---

## 1. Design Philosophy: Why **Cajal Glass**?

Traditional desktop toolkits wrap scientific software in thick grey toolbars, multi-docked sidebars, and clunky OS titlebars that steal 15–25% of the viewport and compete visually with fluorescence channels or fine ultrastructure.

**Cajal Glass** flips that model into five core principles:

1. **Specimen First (Full-Bleed Darkfield / Archival Canvas)**
   The canvas owns `100%` of the window (`y = 0..height`). Controls float gently at the top edge as a compact, translucent-feel capsule rather than boxing the image inside rigid chrome.
2. **Chromatic Echo (`active_ui_color_channel` → Accent)**
   Instead of a static corporate blue, the entire HUD subtle-echoes the scientist's active working ink/label channel (`Cyan`, `Pink`, `Lime`, `Purple`, `Amber`) on hairline borders, active chips, slider knobs, and the close `×` glyph—giving instant peripheral awareness of the active channel without reading a label.
3. **High-Contrast Legibility Over Decorative Fluff**
   Labels, numeric readouts, and shortcut brackets stay crisp white (`Dark Void`) or deep charcoal (`Light Archival`) at all times—never low-contrast pastel grey text on dark backgrounds.
4. **Frameless Hardware Minimalism**
   The window itself wears no OS titlebar; a rounded outer shell matches the rounded floating HUD pod (`16 px` / `14 px`), while whisper-quiet, frameless window controls (`− □ ×`) sit inline in the empty outer corner wings at zero vertical cost.
5. **Discoverable Muscle Memory (`[ KEY ]` & `F1`)**
   Every shortcut follows one universal syntax (`Box [ R ]`, `Fit [ F ]`, `Help [ F1 ]`, `Flip [ Tab ]`), backed by a non-blocking `F1` shortcut sheet instead of overloading typing keys like `Space`.

---

## 2. Spatial Architecture & Geometry

```mermaid
flowchart TB
  subgraph Window["Frameless Rounded Window (16 px radius · 1.1 px accented rim)"]
    direction TB
    subgraph Header["Pinned Top Header Band (y = 12 px, zero vertical titlebar loss)"]
      direction LR
      WingL["Left Wing\n(optional × − □ at x=16, y=24)"]
      subgraph Pod["Centered Floating HUD Pod (14 px radius · ~80% width, max 1160 px)"]
        direction TB
        R1["Row 1 (28 px): [● Menu]  <--pad-->  [Tool Tiles]  <--pad-->  [Color Swatches]  <--pad-->  [Fit [ F ]] [Help [ F1 ]]"]
        R2["Row 2 (25 px): [Tool [ Key ] · Live?]   [Label + Slider + Value]   [Metric + Slider + Value]   [Contextual Pills]"]
      end
      WingR["Right Wing\n(default − □ × at right-16, y=24)"]
    end
    Canvas["Full-Bleed Scientific Canvas (Dark Void rgb(8,9,12) or Light Archival rgb(242,239,233))\nCentered Title + Instructions on empty state · Stacked Toasts/Banners directly under Pod"]
  end
```

### Exact Spatial Constants
| Surface / Element | Value | Notes |
|---|---|---|
| Window corner rounding | `16.0 px` (`0.0` if maximized) | Painted via `CentralPanel` + foreground perimeter stroke `screen.shrink(0.6)` |
| Pod corner rounding | `14.0 px` | `Margin::symmetric(16.0, 10.0)` inner padding |
| Pod vertical anchor | `y = 12.0 px` (pinned) | Reserving `wing_pad` (`112 px` if width `>= 1120`, else `96 px`) per side |
| Tool tile hitbox | `28 × 28 px` | Rounding `8.0 px`; active outer halo `rect.expand(2.5)` @ rounding `10.0 px` |
| Color swatch hitbox | `24 × 24 px` | Active: `r = 11.2` fill + `r = 12.2` pod-bg cutout gap (`1.8 px`) + `r = 13.6` accent ring (`2.0 px`); Idle: `r = 9.5` (`10.6` hover) |
| Row 2 items & pills | `25.0 px` height | Rounding `7.0 px`; width `(text_w + 18.0).max(48.0)` |
| Slider track & knob | `78.0 px` lever, `7.0 px` track, `7.0 px` knob (`8.0 px` active) | `6.0 px` internal gap between label, track, and monospace value |
| Wing window controls | `24 × 24 px` glyphs, `4.0 px` gap | Anchored at `y = 24.0 px` (exact Row 1 center!), `16 px` (`12 px` compact) outer inset |

---

## 3. Color System & Dual-Theme Tokens

### Categorical Cajal Palette (`1..=7`)
| Channel | Name | RGB | Hex | UI Accent Behavior |
|---|---|---|---|---|
| `1` | Cyan | `[0, 229, 255]` | `#00E5FF` | Default HUD glow (ice-electric) |
| `2` | Pink | `[255, 107, 187]` | `#FF6BBB` | Warm magenta highlight |
| `3` | Lime | `[57, 255, 20]` | `#39FF14` | High-vis green segmentation/mark |
| `4` | Purple | `[124, 77, 255]` | `#7C4DFF` | Deep violet accent |
| `5` | Amber | `[255, 179, 0]` | `#FFB300` | Warm amber gold |
| `6` | White | `[245, 245, 245]` | `#F5F5F5` | In **Light Archival**, UI accent remaps to `rgb(24, 26, 32)` so rims remain visible |
| `7` | Black | `[18, 20, 26]` | `#12141A` | In **Dark Void**, UI accent remaps to `rgb(226, 232, 240)` so rims remain visible |

### Surface, Border & Typography Tokens
| Role | Dark Void (`light_mode = false`) | Light Archival (`light_mode = true`) |
|---|---|---|
| Full-bleed canvas | `rgb(8, 9, 12)` | `rgb(242, 239, 233)` |
| Floating pod surface | `rgb(12, 14, 20)` | `rgb(252, 247, 246)` |
| Pod perimeter stroke | `ui_accent` @ alpha `155`, `1.1 px` | `ui_accent` @ alpha `110`, `1.1 px` |
| Window shell border | `ui_accent` @ alpha `125`, `1.1 px` | `ui_accent` @ alpha `90`, `1.1 px` |
| Pod outer aura / shadow | `offset: (0,0), blur: 18, spread: 1`, `ui_accent` @ alpha `42` | `offset: (0,4), blur: 14, spread: 0`, black @ alpha `26` |
| Chip idle fill / stroke | `rgb(24, 27, 34)` / `rgb(46, 51, 63)` (`1.35 px`) | `rgb(240, 236, 235)` / `rgb(204, 199, 198)` (`1.35 px`) |
| Chip hover fill / stroke | `rgb(33, 37, 47)` / `ui_accent` @ alpha `195` (`1.4 px`) | `rgb(229, 224, 223)` / `ui_accent` @ alpha `195` (`1.4 px`) |
| Chip disabled fill / stroke | `rgb(18, 20, 26)` / `rgb(34, 38, 48)` (`1.25 px`) | `rgb(245, 241, 240)` / `rgb(220, 215, 214)` (`1.25 px`) |
| Slider track background | `rgb(50, 52, 60)` | `rgb(56, 58, 66)` |
| Primary text & labels | `rgb(250, 252, 255)` (Row 2) / `rgb(238, 242, 248)` | `rgb(20, 22, 28)` (Row 2) / `rgb(24, 26, 32)` |
| Contrast ink on active fills | If `0.299R + 0.587G + 0.114B > 140`: `rgb(16, 18, 24)` else `rgb(248, 250, 252)` | Same luminance rule |
| Frameless Min/Max glyphs | `rgba(226, 232, 240, 118)` → `WHITE` on hover | `rgba(24, 26, 32, 130)` → `rgb(15, 20, 28)` on hover |
| Frameless Close `×` | `ui_accent` (`1.65 px` idle → `1.9 px` hover + subtle `ui_accent` @ `34` pill glow) | Same (`ui_accent`) |

---

## 4. Critical Engineering Rules (Hard-Won `egui` Lessons)

> [!IMPORTANT]
> These four implementation rules are what separate a sloppy prototype from a pixel-locked, silky-smooth app. Keep all four when porting **Cajal Glass** to segmentation or other scientific tools.

### Rule 1: Never Nest `ui.horizontal` Inside a Fixed-Height Row
In `egui 0.29`, `ui.horizontal(...)` and `ui.horizontal_wrapped(...)` initialize their strip with `initial_size.y = interact_size.y` (`18.0 px`). When a parent row already has `25.0 px`-tall elements and a child opens `ui.horizontal(...)`, `egui` centers the `18.0 px` box inside `25.0` and pushes taller children downward by `3.5 pt`, expanding the row to `28.5`, pushing the *next* nested `ui.horizontal` down another `1.75 pt`—creating a visible vertical staircase!

**Solution:** Use `ui.allocate_ui_with_layout(Vec2::new(div_w, 25.0), Layout::left_to_right(Align::Center).with_main_wrap(...), ...)` directly, and allocate each composite control (such as `[Label + Track + Value]`) as **one single flat `25.0`-tall rectangle**.

### Rule 2: Lock Cross-Font Baselines (`Proportional` vs `Monospace`)
Mixing `FontFamily::Proportional` (`Size`, `Transparency`, `Frame`) and `FontFamily::Monospace` (`Circle [ E ]`, `1.5px`, `28%`) with naive `Align2::LEFT_CENTER` leaves monospace numerals sitting ~1 px higher than proportional labels.

**Solution:** Derive a shared `baseline_y` from a `12.5` Proportional reference galley, then inspect `galley.rows[0].glyphs[0].pos.y` for every galley and paint at `(x, baseline_y - glyph_baseline)`.

### Rule 3: Use `Sense::click_and_drag()` on Every Button Above a Draggable Bar
If the pod container registers a background `Sense::drag()` area for moving the frameless OS window, any child button using only `Sense::click()` causes `egui::hit_test_on_close` to return *both* `click = button` and `drag = background`. Any tiny hand jitter while clicking triggers `ViewportCommand::StartDrag`, swallowing mouse release and forcing users to double-click!

**Solution:** Give all pod buttons and ink swatches `Sense::click_and_drag()` so they own their drag channel, and gate background `ViewportCommand::StartDrag` on a `>= 5.0 px` distance threshold (`press_origin.distance(interact_pos) >= 5.0`).

### Rule 4: Uniform `[ KEY ]` Grammar + Non-Intrusive `F1` Overlay
- Always format shortcuts cleanly with inner breathing room: **`Circle [ E ]`**, **`Flip [ Tab ]`**, **`Fit [ F ]`**, **`Help [ F1 ]`**.
- Keep `Left`, `Right` (`− □ ×` / `× − □`), and `Light/Dark` persisted in `~/.config/<app>/prefs.json` via `#[serde(default)]`.

---

## 5. Copy-Pasteable Rust / `egui 0.29` Reference Implementation

Drop these helpers directly into any `eframe` / `egui 0.29` application to adopt **Cajal Glass**:

### 5.1 Palette, Contrast & Chip Styling
```rust
use egui::{Align, Align2, Color32, Context, FontFamily, FontId, Pos2, Rect, Rounding, Sense, Stroke, Vec2};

pub const CAJAL_COLORS: [[u8; 3]; 5] = [
    [0, 229, 255],   // 1: Cyan
    [255, 107, 187], // 2: Pink
    [57, 255, 20],   // 3: Lime
    [124, 77, 255],  // 4: Purple
    [255, 179, 0],   // 5: Amber
];

pub fn cajal_color_rgb(channel: u8) -> [u8; 3] {
    match channel {
        1..=5 => CAJAL_COLORS[(channel - 1) as usize],
        6 => [245, 245, 245], // White
        7 => [18, 20, 26],    // Black
        _ => CAJAL_COLORS[0],
    }
}

pub fn with_alpha(col: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha)
}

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

pub fn contrast_ink(col: Color32) -> Color32 {
    let luma = 0.299 * col.r() as f32 + 0.587 * col.g() as f32 + 0.114 * col.b() as f32;
    if luma > 140.0 {
        Color32::from_rgb(16, 18, 24)
    } else {
        Color32::from_rgb(248, 250, 252)
    }
}

pub fn chip_style(active: bool, hovered: bool, enabled: bool, accent: Color32, light: bool) -> (Color32, Stroke) {
    if !enabled {
        let (bg, rim) = if light {
            (Color32::from_rgb(245, 241, 240), Color32::from_rgb(220, 215, 214))
        } else {
            (Color32::from_rgb(18, 20, 26), Color32::from_rgb(34, 38, 48))
        };
        return (bg, Stroke::new(1.25, rim));
    }
    if active {
        return (accent, Stroke::new(1.5, accent));
    }
    let bg = match (hovered, light) {
        (true, true) => Color32::from_rgb(229, 224, 223),
        (true, false) => Color32::from_rgb(33, 37, 47),
        (false, true) => Color32::from_rgb(240, 236, 235),
        (false, false) => Color32::from_rgb(24, 27, 34),
    };
    let border = if hovered {
        Stroke::new(1.4, with_alpha(accent, 195))
    } else if light {
        Stroke::new(1.35, Color32::from_rgb(204, 199, 198))
    } else {
        Stroke::new(1.35, Color32::from_rgb(46, 51, 63))
    };
    (bg, border)
}
```

### 5.2 Baseline-Locked Row 2 Text & Flat Slider Widget
```rust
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

/// Renders `[Label] [Slider] [Value]` inside a single flat 25px rect (zero vertical drift).
#[allow(clippy::too_many_arguments)]
pub fn draw_labeled_slider(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    step: f32,
    enabled: bool,
    accent: Color32,
    light: bool,
    value_text: String,
    tooltip: &str,
) -> bool {
    let (min, max) = (*range.start(), *range.end());
    let span = (max - min).max(1e-5);

    let label_fg = if light { Color32::from_rgb(20, 22, 28) } else { Color32::from_rgb(250, 252, 255) };
    let val_fg = if !enabled {
        if light { Color32::from_rgb(95, 100, 112) } else { Color32::from_rgb(205, 210, 222) }
    } else {
        label_fg
    };

    let lbl_font = FontId::new(12.5, FontFamily::Proportional);
    let val_font = FontId::new(12.5, FontFamily::Monospace);
    let lbl_w = ui.painter().layout_no_wrap(label.into(), lbl_font.clone(), label_fg).size().x;
    let val_w = ui.painter().layout_no_wrap(value_text.clone(), val_font.clone(), val_fg).size().x + 2.0;
    let (lever_w, gap) = (78.0_f32, 6.0_f32);

    let sense = if enabled { Sense::click_and_drag() } else { Sense::hover() };
    let (full_rect, resp) = ui.allocate_exact_size(Vec2::new(lbl_w + gap + lever_w + gap + val_w, 25.0), sense);
    let lever_rect = Rect::from_min_size(Pos2::new(full_rect.min.x + lbl_w + gap, full_rect.min.y), Vec2::new(lever_w, 25.0));

    let mut changed = false;
    if enabled {
        if let Some(ptr) = resp.interact_pointer_pos() {
            if resp.dragged() || (resp.clicked() && ptr.x >= lever_rect.left() - 4.0 && ptr.x <= lever_rect.right() + 6.0) {
                let (l, r) = (lever_rect.left() + 7.0, lever_rect.right() - 7.0);
                let t = ((ptr.x - l) / (r - l).max(1.0)).clamp(0.0, 1.0);
                let mut raw = min + t * span;
                if step > 0.0 { raw = (raw / step).round() * step; }
                let clamped = raw.clamp(min, max);
                if (clamped - *value).abs() > 1e-4 {
                    *value = clamped;
                    changed = true;
                }
            }
        }
    }

    if ui.is_rect_visible(full_rect) {
        let painter = ui.painter();
        let cy = full_rect.center().y;
        let baseline_y = row_baseline_y(painter, cy);
        let (l, r) = (lever_rect.left() + 7.0, lever_rect.right() - 7.0);
        let split_x = l + ((*value - min) / span).clamp(0.0, 1.0) * (r - l);

        paint_baseline_text(painter, full_rect.left(), baseline_y, label, lbl_font, label_fg);

        let track_bg = if light { Color32::from_rgb(56, 58, 66) } else { Color32::from_rgb(50, 52, 60) };
        let active_col = if enabled { accent } else if light { Color32::from_rgb(165, 172, 185) } else { Color32::from_rgb(75, 78, 90) };

        painter.rect_filled(Rect::from_min_max(Pos2::new(l, cy - 3.5), Pos2::new(r, cy + 3.5)), Rounding::same(3.5), track_bg);
        if split_x > l + 1.0 {
            painter.rect_filled(Rect::from_min_max(Pos2::new(l, cy - 3.5), Pos2::new(split_x, cy + 3.5)), Rounding::same(3.5), with_alpha(active_col, 190));
        }
        let knob_r = if enabled && (resp.hovered() || resp.dragged()) { 8.0 } else { 7.0 };
        if enabled {
            painter.circle_filled(Pos2::new(split_x, cy), knob_r + 2.5, with_alpha(active_col, 55));
        }
        painter.circle_filled(Pos2::new(split_x, cy), knob_r, active_col);

        paint_baseline_text(painter, lever_rect.right() + gap, baseline_y, &value_text, val_font, val_fg);
    }

    resp.on_hover_text(tooltip);
    changed
}
```

### 5.3 Frameless Rounded Window Chrome & Outer-Wing Controls
```rust
/// Outer-corner frameless window controls (`− □ ×` on Right, `× − □` on Left).
/// Only Close `×` mirrors the active pod accent color; zero resting boxes or frames.
pub fn render_wing_window_controls(ctx: &Context, accent: Color32, light: bool, controls_left: bool) {
    let screen = ctx.screen_rect();
    let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    let btn_size = Vec2::splat(24.0);
    let gap = 4.0_f32;
    let cluster_w = 3.0 * btn_size.x + 2.0 * gap;
    let inset = if screen.width() >= 1120.0 { 16.0 } else { 12.0 };
    let x = if controls_left { screen.left() + inset } else { (screen.right() - inset - cluster_w).max(screen.left() + 8.0) };
    let y = screen.top() + 24.0;

    #[derive(Clone, Copy)]
    enum Kind { Min, Max, Close }
    let order = if controls_left { [Kind::Close, Kind::Min, Kind::Max] } else { [Kind::Min, Kind::Max, Kind::Close] };

    let idle_ink = if light { Color32::from_rgba_unmultiplied(24, 26, 32, 130) } else { Color32::from_rgba_unmultiplied(226, 232, 240, 118) };
    let hover_ink = if light { Color32::from_rgb(15, 20, 28) } else { Color32::WHITE };
    let hover_bg = if light { Color32::from_rgba_unmultiplied(0, 0, 0, 16) } else { Color32::from_rgba_unmultiplied(255, 255, 255, 20) };

    egui::Area::new(egui::Id::new("cajal_glass_win_controls"))
        .order(egui::Order::Middle)
        .fixed_pos(Pos2::new(x, y))
        .constrain(false)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for kind in order {
                    let (rect, resp) = ui.allocate_exact_size(btn_size, Sense::click());
                    let hovered = resp.hovered();
                    let c = rect.center();
                    let p = ui.painter();

                    match kind {
                        Kind::Close => {
                            if hovered {
                                p.rect_filled(rect, Rounding::same(7.0), with_alpha(accent, 34));
                                p.circle_filled(c, 9.5, with_alpha(accent, 22));
                            }
                            let s = 4.2;
                            let st = Stroke::new(if hovered { 1.9 } else { 1.65 }, accent);
                            p.line_segment([Pos2::new(c.x - s, c.y - s), Pos2::new(c.x + s, c.y + s)], st);
                            p.line_segment([Pos2::new(c.x + s, c.y - s), Pos2::new(c.x - s, c.y + s)], st);
                        }
                        Kind::Min => {
                            if hovered { p.rect_filled(rect, Rounding::same(7.0), hover_bg); }
                            let ink = if hovered { hover_ink } else { idle_ink };
                            p.line_segment([Pos2::new(c.x - 4.5, c.y + 0.5), Pos2::new(c.x + 4.5, c.y + 0.5)], Stroke::new(1.55, ink));
                        }
                        Kind::Max => {
                            if hovered { p.rect_filled(rect, Rounding::same(7.0), hover_bg); }
                            let ink = if hovered { hover_ink } else { idle_ink };
                            let sq = Rect::from_center_size(c, Vec2::splat(8.2));
                            p.rect_stroke(sq, Rounding::same(1.3), Stroke::new(1.45, ink));
                        }
                    }

                    if resp.clicked() {
                        match kind {
                            Kind::Min => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
                            Kind::Max => ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max)),
                            Kind::Close => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                        }
                    }
                }
            });
        });
}
```

### 5.4 Drag-Safe Pod Container & Rounded Shell Setup
```rust
// 1. Viewport setup in main():
let native_options = eframe::NativeOptions {
    viewport: egui::ViewportBuilder::default()
        .with_decorations(false)
        .with_transparent(true),
    ..Default::default()
};

// 2. Inside eframe::App::clear_color():
fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] { [0.0, 0.0, 0.0, 0.0] }

// 3. Inside background pod drag (registered BEFORE child widgets inside Area::show):
let bg_drag = ui.interact(pod_bg_rect, ui.make_persistent_id("pod_bg_drag"), Sense::drag());
let moved_far = ctx.input(|i| match (i.pointer.press_origin(), i.pointer.interact_pos()) {
    (Some(a), Some(b)) => a.distance(b) >= 5.0,
    _ => false,
});
if bg_drag.dragged() && moved_far {
    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
}
```

---

## 6. Checklist for Adopting **Cajal Glass** in Your Next App (e.g., Segmentation)
- [ ] Start with `.with_decorations(false).with_transparent(true)` and `clear_color = [0.0; 4]`.
- [ ] Tie the active segmentation class (`1..=5` Cajal channel or `6/7` White/Black) directly to `ui_accent(channel, light_mode)`.
- [ ] Reserve `112 px` outer wings (`96 px` below `1120 px`) so the centered pod and `− □ ×` / `× − □` controls never collide.
- [ ] Keep Row 2 flat (`25 px`), baseline-locked via `paint_baseline_text`, and free of nested `ui.horizontal(...)` calls.
- [ ] Use `Sense::click_and_drag()` on every pod button/swatch and a `5.0 px` drag threshold on OS window dragging.
- [ ] Dedicate `[ F ]` to Fit-to-View, `[ F1 ]` to the shortcut guide, and `Right-Drag` / `Space + Drag` to canvas panning.
- [ ] Anchor centered cards and corner HUDs via `show_stable_centered_area` / `show_stable_anchored_area` (`LEFT_TOP` + cached-size hysteresis) rather than `egui::Area::pivot(...)`, and test at fractional DPI (`1.25×`, `1.75×`).
- [ ] Center multi-button CTA rows inside splash cards/modals via `centered_lead_space` instead of bare `ui.horizontal(...)`.

---

## 7. Fractional-DPI & Layout Stability Lessons (from **Outline / Lamina AG**)

Porting **Outline (Lamina AG)** onto a centered two-row studio UI uncovered four subtle `egui 0.29` layout traps that are invisible at `1.0×`/`2.0×` scaling or static frames, but immediately noticeable during live interaction on fractional-DPI Linux/Wayland desktops (e.g., GNOME `125%` / `1.25×` on 1440p/4K monitors):

### Lesson A: Never Use Non-`LEFT_TOP` `egui::Area::pivot(...)` with `fixed_pos(...)`
In `egui 0.29`, `Area::new(id).pivot(Align2::CENTER_CENTER).fixed_pos(center)` (or `Align2::RIGHT_BOTTOM` for corner HUDs) computes `left_top = pivot_pos - pivot * prev_size`, rounds to physical pixels, adds `pivot * prev_size` back into `pivot_pos`, and writes `content_ui.min_size()` back at frame end. On fractional DPI scales (`1.25×`, `1.75×`), IEEE-754 rounding makes `area.min.y` ping-pong by `±0.000031 pt` every frame.

Because `eframe` is reactive, the UI looks frozen when the mouse is idle—then on every `PointerMoved` event, any text line landing on a `.5` physical-pixel boundary (for example, `inner_margin = 22.0` → `22 × 1.25 = 27.5 px`) **visibly bounces up and down by ±1 full physical pixel** while the surrounding card frame and sibling lines stay rock-solid!

**Solution (provided in `src/lib.rs`):**
- Use [`show_stable_centered_area`] / [`show_stable_anchored_area`], which always keep `egui::Area` on its default `LEFT_TOP` pivot (`0.0, 0.0`), compute integer-rounded `top_left` from `bounds` + a cached size, and apply a `> 0.5 pt` hysteresis deadband before updating the cached size.
- Prefer card `inner_margin` values that are multiples of `4.0` (`16.0`, `20.0`, `24.0`) so margins land on whole physical pixels at both `1.25×` and `1.5×`.

### Lesson B: Always Run a Headless Multi-DPI Glyph Tessellation Test
Checking `Ui` rects only at `pixels_per_point = 1.0` or `2.0` will **not** catch fractional-DPI glyph snapping bugs. Add a `< 50 ms` unit test that:
1. Sweeps `ctx.set_pixels_per_point(ppp)` across `[1.0, 1.25, 1.5, 1.75, 2.0]` and both even & odd viewport heights (`899`, `900`, `901`, `902`).
2. Injects `egui::Event::PointerMoved(...)` across frames `0..8`.
3. Calls `ctx.tessellate(vec![text_shape], ppp)` and asserts **exact equality** on both `Shape::Text.pos` and the first vertex's `pos.y` once settled (`frame >= 3`).

### Lesson C: Lock Contextual Row 2 Height + Measure Invisibly on Frame 1
When Row 2 swaps between 10–16 contextual modes (radio groups, sliders, combo boxes, color chips), even a 1–2 px height delta shifts the specimen canvas beneath it, and naive two-frame width caching flashes Row 2 on the left on frame 1.
- Use [`centered_fixed_row`] (fixed `row_h`, invisible off-layout frame-1 probe via `UiBuilder::new().invisible()`, graceful wrap fallback when narrower than `available_width`).
- Guard it with a headless mode-sweep test asserting constant `(toolbar_max_y, central_panel_min_y)` across every submenu/tool combination.

### Lesson D: Explicitly Center Multi-Button CTA Rows Inside Centered Cards
`ui.vertical_centered(...)` centers individual labels, but a nested `ui.horizontal(...)` containing two fixed-width buttons (e.g., `Open Micrograph` + `Try Sample Cell`) stays left-justified inside the card. Compute integer-rounded leading space via [`centered_lead_space(ui.available_width(), &[w1, w2], gap)`] and assert button-group midpoint symmetry (`|btn_center_x - card_center_x| <= 1.5`) in headless tests.
