# Brief para el próximo agente: consolidar las dos revisiones de `v0.2.0` y planificar `v0.3.0`

**Objetivo:** analizar las dos revisiones independientes de `cajal-glass v0.2.0` (commit `de02b65`), decidir la mejor forma de corregir los problemas y proponer (o implementar) el plan de `v0.3.0`.

| Revisión | Modelo | Nivel | Nota | Dónde está |
| :--- | :--- | :--- | :---: | :--- |
| **#1** | Gemini Helium (High) | Proyecto final de grado | **8,7 / 10** | PR #4 → `docs/V0.2.0_REVIEW.md` (rama `docs/v0.2.0-review-report`) |
| **#2** | Claude Opus 5.5 (High) | Comité de posgrado, revisión ciega | **5,5 / 10** — *Aprobado con correcciones mayores* | Este PR → [`v0.2.0-postgrad/REVIEW.md`](v0.2.0-postgrad/REVIEW.md) + [`evidence/`](v0.2.0-postgrad/evidence/) |

> [!NOTE]
> La diferencia de nota se explica sobre todo por el **listón** (grado frente a posgrado) y porque la revisión #2 **verificó con pruebas** varios bugs que la #1 no detectó o solo infirió. En lo esencial, ambas coinciden.

---

## 1. Matriz de hallazgos consolidada

Leyenda de estado: **Coinciden** (ambas lo señalan) · **Complementan** (cada una ve una parte distinta) · **Solo #1** / **Solo #2**. Las pruebas `H*`/`N*` están en [`evidence/review_findings.rs`](v0.2.0-postgrad/evidence/review_findings.rs).

| # | Tema | Revisión #1 (PR #4) | Revisión #2 (este PR) | Estado | Prioridad |
| :---: | :--- | :--- | :--- | :--- | :---: |
| 1 | **`override_text_color` en `apply_cajal_visuals`** (`src/lib.rs:180`) | Aplana `ui.weak(...)` | **A2:** pisa `contrast_ink` en botones activos (Cyan oscuro → 1,60:1). **Verificado H1** | Complementan (#2 más grave) | **P0** |
| 2 | **Acento usado como texto en Light Archival** (`:184`, `:898-904`) | Tabla WCAG: 1,11–4,19:1 | **A3:** 1,11–1,56:1; aro del pod < 3:1 | Coinciden | **P0** |
| 3 | **`contrast_ink` con luma Rec.601** (`:68-75`) | Correcto para los 7 colores actuales; recomienda WCAG | **M5:** elige la peor tinta en el 21,1 % de 140 608 colores | Coinciden (compatibles) | **P0** |
| 4 | **AccessKit, foco visible, teclado** | Inferido | **A1:** `role=Unknown name=None`; foco invisible; slider ignora flechas. **Verificado H4** + sonda | Coinciden | **P0** |
| 5 | **MSRV:** `Option::is_none_or` (`:1255`, `:1339`) exige Rust 1.82 | — | **M7:** sin `rust-version` en `Cargo.toml` | Solo #2 | **P0** (trivial) |
| 6 | **`StartDrag` en `handle_frameless_window_chrome`** (`:1183-1190`) | Sin umbral 5 px ni `is_pointer_over_area()`; sin doble clic | **M1:** roba la pulsación a popups (**H7**); **B1:** 4 `StartDrag` por gesto (**H8**) | Coinciden + nuevo | **P1** |
| 7 | **`draw_labeled_slider`** (`:718-866`) | Salto de ancho por `val_w`; hit-testing asimétrico | **M4:** arrastrar desde la etiqueta → valor mínimo (**H5b**); **B6:** `step` desde 0, no desde `min` | Complementan | **P1** |
| 8 | **`centered_fixed_row`** (`:1293-1350`) | Doble `add_contents` en frame 1 | **M2:** la rama *wrap* nunca actualiza la caché → queda alineada a la izquierda (**H2**) | Complementan | **P1** |
| 9 | **`render_floating_toast`** con `Id` fijo (`:1395`) | — | **M3:** 2 toasts → repintado perpetuo (**H3**); la guía promete «Stacked Toasts» | Solo #2 | **P1** |
| 10 | **Daltonismo** | Añadir paleta Okabe–Ito | **M6:** Lime–Amber ΔE00 = 3,8 (deutan); pide redundancia no cromática | Coinciden | **P1** |
| 11 | **Guía §5 desalineada del código** | Snippets de `v0.1.0` | **M9:** + afirmaciones sin evidencia; showcase probablemente no es captura del crate (inferido); 2.º salto de la Regla 1 es 3,5 pt, no 1,75 (**N3**) | Coinciden + nuevo | **P1** |
| 12 | **CI y metadatos** | Falta CI, `repository`, `readme` | Igual + `documentation`/`homepage`; 30 ítems sin docs; 0 doctests | Coinciden | **P1** |
| 13 | **Solapamiento pod / controles de ventana** | Inferido (< 500 px) | **B2:** 28 casos hasta 530 px (**H6**); falta la prueba que exige la Regla 7 | Coinciden (#2 cuantifica) | **P2** |
| 14 | **Regla 1 / baseline incumplidas en helpers propios** | `draw_shortcut_row` usa `ui.horizontal`; `draw_compact_step_pill` usa `CENTER_CENTER` | — | Solo #1 | **P2** |
| 15 | **API:** parámetros posicionales, tema repetido | `CajalTheme` + builders | **M8:** hasta 4 `bool`, `String` por valor, canal `u8` sin validar, falta `#[non_exhaustive]` | Coinciden | **P2** |
| 16 | **Tokens y contraste no textual** | — | **B4:** 85 literales RGB, 4 blancos «primarios»; **B5:** pista del slider 1,55:1, borde de chip 1,36:1 | Solo #2 | **P2** |
| 17 | **Tooltips `[ F11 ]` / `[ Ctrl+Q ]`** | — | **B3:** el crate no maneja ningún `Key::` | Solo #2 | **P2** |
| 18 | **Modularizar `src/lib.rs`** | `tokens`/`chrome`/`widgets`/`layout` | Igual | Coinciden | **P2** |
| 19 | **Migración de egui** | Prever `0.30+` | **M10:** 0.29 frente a 0.38.1 vigente; `egui_kittest` permitiría probar AccessKit y snapshots | Coinciden | **P3** |
| 20 | **Doble `layout_no_wrap` por frame** | Recomienda reutilizar `Arc<Galley>` | **B7:** coste medido bajo (300 pills: 0,248 ms frente a 0,230 ms de `egui::Button`) | **Discrepan en importancia** → bajar prioridad | **P3** |
| 21 | **`pod_frame` `Margin::symmetric(16.0, 10.0)`** (`:276`) | 10 × 1,25 = 12,5 px (contradice §7.2) | — | Solo #1 (**sin verificar**) | **P3** |

---

## 2. Puntos que el próximo agente debe decidir o verificar

1. **¿Corregir sobre `egui 0.29` o migrar primero?** Recomendación: corregir P0–P1 sobre `0.29` (cambios pequeños y verificables con la evidencia actual) y migrar después en una versión aparte; o migrar primero si se quiere `egui_kittest` para probar AccessKit y snapshots.
2. **Semver:** los cambios de API (`CajalTheme`, builders, `enum CajalChannel`) son rompedores → agruparlos en `v0.3.0` y documentar la migración.
3. **Verificar el punto 21** (márgenes a DPI fraccional) con un test como `n1c` antes de cambiarlo, porque el desplazamiento vertical del pod afecta a la alineación con los controles de ventana (`y = 24`).
4. **Showcase:** confirmar con el autor si `docs/cajal-glass-showcase.png` es captura real; si no, regenerarla desde `examples/showcase.rs`.

---

## 3. Plan de corrección sugerido (por fases)

**Fase 0 — Infraestructura (base para todo lo demás)**
- [ ] `rust-version = "1.82"` y metadatos (`repository`, `documentation`, `homepage`, `readme`) en `Cargo.toml`.
- [ ] `.github/workflows/ci.yml`: `fmt --check`, `clippy --all-targets -D warnings`, `test`, `doc`, job de MSRV.
- [ ] Portar `H1`–`H8` de la evidencia a `tests/` como pruebas de regresión (con la aserción invertida a medida que se corrige cada bug).

**Fase 1 — Tokens y contraste (P0)**
- [ ] Helper de luminancia relativa WCAG 2.x y `contrast_ink` que elija la tinta con mayor ratio.
- [ ] Token `accent_fg(accent, bg)` derivado en OKLCH hasta ≥ 4,5:1 (texto) / ≥ 3:1 (bordes); usarlo en `hyperlink_color`, `draw_shortcut_row` y aro del pod.
- [ ] Quitar `override_text_color` y fijar `fg_stroke` por estado (`noninteractive`, `inactive`, `hovered`, `active`, `open`).
- [ ] Prueba exhaustiva: 7 canales × 2 polaridades × cada par texto/fondo emitido por el crate.

**Fase 2 — Interacción (P1)**
- [ ] `handle_frameless_window_chrome`: `&& !ctx.is_pointer_over_area()`, umbral de 5 px, un solo `StartDrag` por gesto, doble clic para maximizar.
- [ ] `register_pod_window_drag`: emitir `StartDrag` solo una vez por gesto.
- [ ] Slider: zona sensible coherente, ancho mínimo de valor, `step` relativo a `min`, flechas/rueda/doble clic.
- [ ] `centered_fixed_row`: actualizar la caché también en la rama *wrap*, respetar `row_h`, documentar que `add_contents` debe ser idempotente.
- [ ] `render_floating_toast`: `Id` como parámetro (o API de pila de toasts).

**Fase 3 — Accesibilidad (P0/P1)**
- [ ] `response.widget_info(...)` en pill, tile, swatch, step pill, menú y slider.
- [ ] Anillo de foco visible cuando `has_focus()`.
- [ ] Redundancia no cromática para canales y paleta opcional segura para daltonismo (p. ej. Okabe–Ito) con tabla ΔE00 en la guía.

**Fase 4 — API, arquitectura y documentación (P2)**
- [ ] Módulos `tokens` / `chrome` / `widgets` / `layout`; `CajalTheme`; widgets `impl Widget` con builder; `enum CajalChannel`; `#[non_exhaustive]`.
- [ ] Centralizar literales RGB en tokens; corregir contraste no textual (pista del slider, bordes de chip).
- [ ] Sincronizar la §5 de la guía con el código (o generarla desde doctests) y retirar o respaldar las afirmaciones sin evidencia.
- [ ] `examples/showcase.rs` reproducible; documentar los 30 ítems públicos con doctests.

**Fase 5 — Posterior**
- [ ] Migrar a `egui` ≥ 0.31 y publicar en crates.io (`exclude = ["docs/*.png"]`).
- [ ] Protocolo manual en GNOME/Wayland 125 %, KDE/X11, Windows 150 % y macOS Retina.
- [ ] Estudio pequeño con usuarios (n ≈ 8–12 microscopistas) para respaldar la tesis *specimen first*.
