# Cajal Glass (`HUD-01`)

A minimalist scientific desktop UI design system and ready-to-use Rust/`egui 0.29` widget crate, pioneered in **Inotation** and battle-tested in **ALEPH** and **Gifbox**.

Built for microscopy, image segmentation, bio-imaging, and scientific visualization tools where the specimen canvas owns `100%` of the viewport and controls stay surgical, fast, and distraction-free.

## What's New in `v0.2.0` (Transition-Friction Fixes)

Based on real-world migrations of **ALEPH v0.7** and **Gifbox v0.2**, `cajal-glass` now bundles the full shell + pod kit directly so apps don't need ~500 lines of repeated boilerplate:

- **Full `CajalSurfaceTokens` + `apply_egui_visuals()`** — adds `card_bg`, `subtle_bg`, `border`, `muted_fg`, and automatic `egui::Visuals` synchronization so popups, scrollbars, and selection highlights never fall back to stock grey/blue.
- **Complete Frameless Chrome Helpers** — `handle_frameless_window_chrome()`, `paint_rounded_window_rim()`, `register_pod_window_drag()` (with a `5 px` drag deadzone), and `compute_pod_layout()` (automatic wing reservation).
- **Missing Pod Primitives Included** — `draw_brand_menu_handle()`, `draw_color_dot()`, generic `draw_icon_tile()` (`28 × 28 px` closure-based tile), `draw_compact_step_pill()`, `paint_flat_mono_badge()`, `pod_frame()`, `glass_popup_frame()`, `measure_pill_w()`, and `draw_shortcut_row()`.
- **Baseline-Locked Pills & Restore Glyph** — `draw_pill_button()` now locks to `row_baseline_y()`, and `render_wing_window_controls()` includes a double-square Restore glyph when maximized plus tooltips.

## Highlights

- **Chromatic Echo:** The active Cajal working channel (`Cyan`, `Pink`, `Lime`, `Purple`, `Amber`, `White`, `Black`) subtly accents the floating HUD capsule, perimeter border, sliders, and close glyph.
- **Dual Scientific Polarity:** Full **Dark Void** (`rgb(8, 9, 12)`) and **Light Archival** (`rgb(242, 239, 233)`) palettes with automatic luminance-aware ink contrast.
- **Zero-Titlebar Frameless Chrome:** Rounded `16 px` window shell paired with quiet, frameless outer-wing window controls (`− □ ×` on Right or `× − □` on Left) aligned cleanly with Row 1 at zero vertical pixel cost.
- **Sub-Pixel Layout Discipline (`egui 0.29`):**
  - Flat `25 px` row allocations (no nested `ui.horizontal` staircase drift).
  - Glyph-level typographic baseline locking across `Proportional` labels and `Monospace` metrics.
  - `Sense::click_and_drag()` on buttons over draggable glass bars + `5 px` OS drag deadzone.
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
