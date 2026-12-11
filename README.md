# Cajal Glass (`HUD-01`)

A minimalist scientific desktop UI design system and ready-to-use Rust/`egui 0.29` widget kit, pioneered in **Inotation**.

Built for microscopy, image segmentation, bio-imaging, and scientific visualization tools where the specimen canvas owns `100%` of the viewport and controls stay surgical, fast, and distraction-free.

## Highlights

- **Chromatic Echo:** The active Cajal working channel (`Cyan`, `Pink`, `Lime`, `Purple`, `Amber`, `White`, `Black`) subtly accents the floating HUD capsule, perimeter border, sliders, and close glyph.
- **Dual Scientific Polarity:** Full **Dark Void** (`rgb(8, 9, 12)`) and **Light Archival** (`rgb(242, 239, 233)`) palettes with automatic luminance-aware ink contrast.
- **Zero-Titlebar Frameless Chrome:** Rounded `16 px` window shell paired with quiet, frameless outer-wing window controls (`− □ ×` on Right or `× − □` on Left) aligned cleanly with Row 1 at zero vertical pixel cost.
- **Sub-Pixel Layout Discipline (`egui 0.29`):**
  - Flat `25 px` row allocations (no nested `ui.horizontal` staircase drift).
  - Glyph-level typographic baseline locking across `Proportional` labels and `Monospace` metrics.
  - `Sense::click_and_drag()` on buttons over draggable glass bars + `5 px` OS drag deadzone so every click fires cleanly on the first press.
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
