# Cajal Glass (`HUD-01`)

A minimalist scientific desktop UI design system and ready-to-use Rust/`egui 0.29` widget crate. This GUI was developed for use in apps for our laboratory in the Department of Anatomy and Life Structure in Juntendo University ([Laboratory Website](https://juntendoanatomy.com/))

![Cajal Glass HUD-01 v0.2.0 — Dark Void & Light Archival Showcase](docs/cajal-glass-showcase.png)

Built for microscopy, image segmentation, bio-imaging, statistical plotting, and scientific visualization tools where the specimen canvas owns `100%` of the viewport and controls stay surgical, fast, and distraction-free.

## What's New in `v0.2.0`

Synthesized from real-world migrations across **ALEPH v0.7**, **Gifbox v0.2**, and **Outline (Lamina AG)**, `cajal-glass v0.2.0` bundles the complete shell chrome, widget kit, and fractional-DPI layout primitives so downstream apps don't need ~500+ lines of repeated boilerplate:

- **Full Theme Tokens & `apply_cajal_visuals()`** — Expanded `CajalSurfaceTokens` (`card_bg`, `subtle_bg`, `border`, `muted_fg`), companion `content_tokens()`, and full `egui::Visuals` synchronization so popups, checkboxes, combos, scrollbars, and text selection match Dark Void / Light Archival automatically.
- **Complete Frameless Chrome Kit** — `handle_frameless_window_chrome()` (8-direction `6 px` edge resize + top-wing drag), `FramelessChromeConfig`, `paint_rounded_window_rim()`, `register_pod_window_drag()` (`5 px` deadzone), `compute_pod_layout()` (automatic `112 px` / `96 px` outer-wing reservation), `pod_frame()`, `glass_popup_frame()`, `render_floating_toast()`, and `render_empty_canvas_message()`.
- **Full Pod & HUD Widget Set** — Borderless glowing-orb `draw_brand_menu_handle()`, generic `28 × 28 px` `draw_icon_tile()` (with active outer halo, `enabled` state, and optional status pip), `draw_color_dot()`, `draw_compact_step_pill()`, `paint_flat_mono_badge()`, `measure_pill_w()`, `measure_brand_menu_w()`, and `draw_shortcut_row()`.
- **Fractional-DPI & Layout Stability Primitives** — `show_stable_anchored_area()`, `show_stable_centered_area()` (`LEFT_TOP` + cached-size hysteresis deadband eliminating `1.25×` / `1.75×` 1-ULP glyph bounce), `centered_fixed_row()` (frame-1 invisible probe + locked Row 2 height), and `centered_lead_space()`.
- **Polish Fixes** — `draw_pill_button()` now locks to `row_baseline_y()`, and `render_wing_window_controls()` runs on `Order::Foreground` with `Sense::click_and_drag()`, a double-square Restore glyph when maximized, and shortcut tooltips.

## Highlights

- **Icon-First Floating Capsule (`HUD-01`):** Row 1 pairs a borderless `[● Menu]` glowing orb handle with `28 × 28 px` vector icon tiles and right-hand utility pills—with **zero internal divider lines**; Row 2 centers surgical contextual controls strictly for the active Row 1 icon.
- **Chromatic Echo (Optional) or Single Highlight:** Imaging/segmentation apps can bind categorical Cajal channels (`1..=5` + `White`/`Black`) via `draw_color_dot` and `ui_accent`; analytical/statistical apps can omit Row-1 swatches and use any single highlight accent.
- **Dual Scientific Polarity:** Full **Dark Void** (`rgb(8, 9, 12)`) and **Light Archival** (`rgb(242, 239, 233)`) palettes with `apply_cajal_visuals` and luminance-aware `contrast_ink`.
- **Sub-Pixel & Fractional-DPI Layout Discipline (`egui 0.29`):**
  - Flat `25 px` row allocations (no nested `ui.horizontal` staircase drift).
  - Glyph-level typographic baseline locking (`paint_baseline_text` / `paint_flat_mono_badge`).
  - `Sense::click_and_drag()` on every pod trigger + `5 px` OS drag deadzone so every click fires cleanly on the first press.
  - Hysteresis-stabilized `LEFT_TOP` floating areas verified across `1.0×`–`2.0×` display scales.
  - Unified `[ KEY ]` shortcut grammar backed by an `[ F1 ]` overlay instead of Spacebar modal traps.

## Documentation & Reference Code

- Read the complete manual: [`CAJAL_GLASS_STYLE_GUIDE.md`](CAJAL_GLASS_STYLE_GUIDE.md)
- Reusable Rust / `egui 0.29` crate: [`src/lib.rs`](src/lib.rs)

## Verify Locally

```bash
cargo check --all-targets
cargo test
```

## License

MIT — © 2026 Juan Alejandro Oliva Trejo
