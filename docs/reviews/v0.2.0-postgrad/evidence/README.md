# Evidencia reproducible — revisión de posgrado de `v0.2.0`

Estos archivos **no forman parte del crate** (no se compilan con `cargo build` / `cargo test` del repositorio). Sirven para reproducir cada hallazgo del dictamen [`../REVIEW.md`](../REVIEW.md) y, después, para convertirlos en pruebas de regresión.

| Archivo | Qué demuestra |
| :--- | :--- |
| `review_findings.rs` | 15 pruebas headless con `egui::Context::run`: **H1–H8** (bugs) y **N1–N4** (controles negativos y comprobación de afirmaciones de la guía). |
| `review_bench.rs` | Micro-benchmark: 300 pills de Cajal frente a 300 `egui::Button`. |
| `review_color_audit.py` | Contraste WCAG 2.x, simulación de daltonismo (Machado 2009, severidad 1,0) y CIEDE2000; aciertos de `contrast_ink` frente al óptimo WCAG. Python puro, sin dependencias. |
| `review_a11y/` | Sonda AccessKit: imprime rol y nombre que exponen los widgets. |

## Cómo ejecutarlo (desde la raíz del repositorio)

```bash
# Pruebas de hallazgos (copiar temporalmente a tests/)
mkdir -p tests
cp docs/reviews/v0.2.0-postgrad/evidence/review_findings.rs tests/
cargo test --test review_findings -- --nocapture --test-threads=1
rm tests/review_findings.rs

# Micro-benchmark
cp docs/reviews/v0.2.0-postgrad/evidence/review_bench.rs tests/
cargo test --release --test review_bench -- --nocapture
rm tests/review_bench.rs

# Auditoría de color
python3 docs/reviews/v0.2.0-postgrad/evidence/review_color_audit.py

# Sonda AccessKit
cargo run --manifest-path docs/reviews/v0.2.0-postgrad/evidence/review_a11y/Cargo.toml
```

## Correspondencia prueba → hallazgo

| Prueba | Hallazgo del dictamen | Resultado esperado hoy (`de02b65`) |
| :--- | :--- | :--- |
| `h1_override_text_color_defeats_active_contrast_ink` | **A2** | Glifo del botón activo = `#EEF2F8` en vez de `#101218`. |
| `h2_centered_fixed_row_stale_cache_after_wrap` | **M2** | Tras 5 frames con 2 botones: `left = 0`, caché = `808`. |
| `h3_two_toasts_share_id_and_never_settle` | **M3** | Con 2 toasts, `repaint_delay = 0 ns` (repintado perpetuo). |
| `h4_focus_invisible_and_slider_keyboard_dead` | **A1** | Pill enfocado pinta idéntico; slider ignora `ArrowRight`. |
| `h5b_probe` | **M4** | Pulsar en la etiqueta (x = 30 / 60) y arrastrar → valor = `1` (mínimo). |
| `h5_drag_on_label_snaps_slider_to_min` | — | `#[ignore]`: aserción obsoleta (pulsa en x = 4); usar `h5b_probe`. |
| `h6_pod_vs_wing_controls_overlap_sweep` | **B2** | 28 casos de solapamiento, ancho máximo 530 px. |
| `h7_top_strip_drag_steals_press_from_popup` | **M1** | Pulsar sobre un `Area` en la franja superior → 1 `StartDrag`. |
| `h8_pod_drag_resends_start_drag_each_frame` | **B1** | Un solo gesto emite 4 `StartDrag`. |
| `n1_*` (`n1`, `n1b`, `n1c`) | Fortaleza 1 | `Area::pivot` ingenuo rebota 1,0 px físico; `show_stable_*` 0,0 px. |
| `n2_height_test_vacuity` | Fortaleza 8 | La prueba incluida de altura de `centered_fixed_row` **no** es vacua. |
| `n3_rule1_staircase_claim` | Fortaleza 3 | `min.y` 8,0 → 11,5 → 15,0 (la guía dice 1,75 pt en el 2.º salto; es 3,5). |
| `n4_float_literal_without_suffix` | Fortaleza 3 / M9 | Confirma el lint de la Regla 6. |

> [!TIP]
> Al corregir cada bug, invierte la aserción de su prueba `hN_*` y muévela a `tests/` como prueba de regresión permanente.
