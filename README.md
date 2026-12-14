# Cajal Glass (`HUD-01`)

A minimalist scientific desktop UI design system and ready-to-use Rust/`egui 0.29` widget kit, pioneered in **Inotation**.

Built for microscopy, image segmentation, bio-imaging, and scientific visualization tools where the specimen canvas owns `100%` of the viewport and controls stay surgical, fast, and distraction-free.

## Highlights

- **Icon-First Floating Capsule (`HUD-01`):** Row 1 pairs a borderless `[● Menu]` glowing orb handle with `28 × 28 px` vector icon tiles (`draw_icon_tile`) and right-hand utility pills—with **zero internal divider lines**; Row 2 centers surgical contextual controls strictly for the active Row 1 icon.
- **Chromatic Echo (Optional) or Single Highlight:** Imaging/segmentation apps can bind categorical Cajal channels (`1..=5` + `White`/`Black`) via `draw_color_dot` and `ui_accent`; analytical/statistical apps (like ALEPH v0.7) can omit Row-1 swatches and use any single highlight accent.
- **Dual Scientific Polarity:** Full **Dark Void** (`rgb(8, 9, 12)`) and **Light Archival** (`rgb(242, 239, 233)`) palettes with `apply_cajal_visuals` and luminance-aware `contrast_ink`.
- **Complete Frameless Chrome Kit:** `handle_frameless_window_chrome` (8-direction `6 px` resize + top-wing drag), `paint_rounded_window_rim` (`16 px` accented rim), `render_wing_window_controls` (`− □ ×` / `× − □`), `glass_popup_frame`, `render_floating_toast`, and `render_empty_canvas_message`.
- **Sub-Pixel Layout Discipline (`egui 0.29`):**
  - Flat `25 px` row allocations (no nested `ui.horizontal` staircase drift).
  - Glyph-level typographic baseline locking (`paint_baseline_text` / `paint_flat_mono_badge`).
  - `Sense::click_and_drag()` on every pod trigger + `5 px` OS drag deadzone so every click fires cleanly on the first press.
  - Unified `[ KEY ]` shortcut grammar backed by an `[ F1 ]` overlay instead of Spacebar modal traps.

## Documentation & Reference Code

- Read the complete manual: [`CAJAL_GLASS_STYLE_GUIDE.md`](CAJAL_GLASS_STYLE_GUIDE.md)
- Reusable Rust / `egui 0.29` helpers: [`src/lib.rs`](src/lib.rs)

## Verify Locally

```bash
cargo check --all-targets
cargo test
```

## License

MIT — © 2026 Juan Alejandro Oliva Trejo
