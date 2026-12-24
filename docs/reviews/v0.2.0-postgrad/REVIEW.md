# Dictamen técnico independiente: `Opticanato/cajal-glass` v0.2.0 (rama `main`, commit `de02b65`)

**Formato:** comité de posgrado (maestría/doctorado) · **Revisor:** segundo evaluador, revisión ciega (no se consultaron revisiones previas, PRs, issues ni otras ramas).
**Alcance:** `src/lib.rs` (1847 líneas, leído completo), `CAJAL_GLASS_STYLE_GUIDE.md` (489), `README.md`, `Cargo.toml`, `LICENSE`, `docs/cajal-glass-showcase.png`.

**Material de verificación reproducible** (incluido en este PR; ver [`evidence/README.md`](evidence/README.md) para ejecutarlo):
- [`evidence/review_findings.rs`](evidence/review_findings.rs): 15 pruebas headless con `egui::Context::run` (H1–H8, N1–N4).
- [`evidence/review_bench.rs`](evidence/review_bench.rs): micro-benchmark.
- [`evidence/review_color_audit.py`](evidence/review_color_audit.py): contraste WCAG, simulación de daltonismo (CVD, Machado 2009) y CIEDE2000, validado con el par #1 de Sharma 2005.
- [`evidence/review_a11y/`](evidence/review_a11y/): sonda AccessKit.

**Herramientas:** `cargo test` da 9/9 OK en 0,42 s. `cargo doc --no-deps` sale sin warnings. `cargo clippy` no está instalado en el toolchain, así que no se ejecutó. `cargo publish --dry-run` avisa: *"manifest has no documentation, homepage or repository"*. Con `-W missing_docs` aparecen **30 ítems públicos sin documentar**. Hay 0 doctests.

---

## 1. Nota global: **5,5 / 10**. Veredicto: **Aprobado con correcciones mayores**

| Criterio (peso) | Nota | Justificación en una línea |
|---|---|---|
| Contribución / originalidad (15 %) | 6,5 | Aporta conocimiento de ingeniería útil y poco documentado en egui (anclaje estable con DPI fraccional, baseline real, disciplina de `Sense`). Como sistema de diseño es un kit de *app shell* con opinión propia, más que un avance frente a `re_ui` o `egui-aesthetix`. |
| Rigor técnico (20 %) | 6,0 | El núcleo de DPI es riguroso y está bien demostrado. Hay 5 defectos de corrección verificados en interacción, estado y tema (H1, H2, H3, H5, H7). |
| Validación empírica (20 %) | 5,0 | Las pruebas existentes son serias y no vacuas. Las afirmaciones centrales («every click fires cleanly», accesibilidad, daltonismo, pantallas reales) no tienen evidencia. No hay CI. |
| Calidad de ingeniería y API (15 %) | 5,5 | Funciones libres con hasta 4 `bool`, tema pasado a mano a ~15 funciones, `String` por valor, MSRV no declarado (usa una API de 1.82), egui 0.29 frente a 0.38.1 vigente. |
| Accesibilidad y adecuación científica (15 %) | 4,0 | Los widgets son invisibles para AccessKit, no hay indicador de foco y el slider no responde al teclado. Contraste de acento entre 1,1 y 1,6:1 en Light Archival. Lime/Amber con ΔE00 = 3,8 para deuteranopes. |
| Documentación y reproducibilidad (15 %) | 6,0 | La guía es extensa y sus lecciones son reales (comprobé dos), pero tiene *drift* frente al código. La imagen del showcase no es reproducible y no hay `examples/`. |

---

## 2. Fortalezas (con evidencia)

1. **El anclaje estable con DPI fraccional tiene fundamento empírico.** Archivos: `src/lib.rs:1221-1263` y la prueba en `1656-1758`. **Verificado** con control negativo:
   - Implementé la alternativa ingenua `Area::pivot(CENTER_CENTER).fixed_pos(...)`. Con ppp = 1,5 y altura 883 produce un **rebote de glifo de 1,0 píxel físico** entre frames ya asentados.
   - `show_stable_centered_area` da **0,0 px** de dispersión en 155 configuraciones (5 escalas × 31 alturas).
   - La prueba incluida discrimina: la variante ingenua la falla (deriva de `pos.y` 456,3999939 → 456,4000244).
   - Es la mejor parte del trabajo: hipótesis, mecanismo, solución y prueba de regresión coherentes.
2. **El baseline tipográfico usa bien la semántica de epaint.** `Glyph::pos.y` es el baseline en epaint 0.29; `row_baseline_y` y `paint_baseline_text` (`lib.rs:401-431`) lo aprovechan para alinear Proportional y Monospace. Es correcto y transferible.
3. **Las lecciones de la guía se sostienen.**
   - La Regla 1, el «escalonado» con `ui.horizontal` anidado (guía, l. 105), se reproduce: `min.y` = 8,0 → 11,5 → 15,0 (**Verificado**, N3). Matiz: el segundo salto es de 3,5 pt, no de 1,75 como dice la guía.
   - El lint de la Regla 6 existe: `float_literal_f32_fallback` dispara con `Stroke::new(1.0, …)` en rustc 1.99, issue rust-lang #154024 (**Verificado**, N4).
4. **La geometría es coherente entre funciones.**
   - `wing_pad` = 112 = 16 (inset) + 80 (grupo de controles) + 16. La variante compacta es 96 = 12 + 80 + 4 (`lib.rs:338-342` frente a `931-944`).
   - El centro de los controles de ventana (y = 24 + 12 = 36) coincide exactamente con el centro de la Fila 1: `pod_y` 12 + margen 10 + 28/2 (`lib.rs:270-277`, `377`, `944`). Hay diseño, no números arbitrarios.
5. **Disciplina de interacción.** `Sense::click_and_drag()` en los disparadores y degradación a `Sense::hover()` cuando `enabled == false` (`lib.rs:541-546`, `657-661`, `684-688`). Hay culling con `is_rect_visible` en todos los widgets pintados.
6. **Contraste base excelente en las superficies fijas** (**Verificado**, `review_color_audit.py`):

   | Par | Dark Void | Light Archival |
   |---|---|---|
   | `text_fg` sobre canvas | 17,7:1 | 15,2:1 |
   | `muted_fg` sobre `card_bg` | 7,7:1 | 5,8:1 |
   | pista empty-canvas | 7,2:1 | 8,9:1 |

7. **El rendimiento no es un problema.** Con 300 pills por frame, 0,248 ms frente a 0,230 ms de `egui::Button` (+8 %, release; **Verificado**, `review_bench.rs`).
8. **Higiene general.** Sin `unsafe`, una sola dependencia (`egui`), MIT, pruebas rápidas y `cargo doc` limpio. La prueba de altura de `centered_fixed_row` **no es vacua**: si `row_h` cambia por modo, falla (N2).

---

## 3. Hallazgos por severidad

### ALTA

**A1. Accesibilidad: los widgets propios son invisibles para tecnologías asistivas, el foco no se ve y el slider no se maneja con teclado.**
- **Dónde:** `lib.rs:504, 546, 600, 662, 689, 770` (`allocate_exact_size` sin `widget_info`); el slider en `718-866`.
- **Evidencia (Verificado):**
  - Con `egui/accesskit` activado (`review_a11y`), `draw_pill_button`, `draw_icon_tile`, `draw_color_dot` y `draw_labeled_slider` producen nodos `role=Unknown name=None`. Los controles de egui sí exponen `Button "Stock Fit"` y `Slider "Stock size" numeric=0.5`.
  - Con `Tab`, el pill **recibe** el foco (`memory.focused() == pill.id`) pero las formas pintadas son **idénticas** a las de sin foco. Control: `egui::Button` sí cambia (H4).
  - Con el slider enfocado, 3 × `ArrowRight` dejan el valor intacto (10 → 10).
- **Por qué es grave en ciencia:** los usuarios con baja visión o que trabajan solo con teclado no pueden usar la barra. Además, el foco invisible no cumple WCAG 2.4.7.
- **Corrección:**

  ```rust
  let (rect, resp) = ui.allocate_exact_size(size, sense);
  resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, enabled, active, label));
  if resp.has_focus() {
      ui.painter().rect_stroke(rect.expand(2.0), Rounding::same(9.0), ui.visuals().selection.stroke);
  }
  // Slider: si tiene foco, consumir flechas
  if resp.has_focus() {
      let d = ui.input(|i| i.num_presses(Key::ArrowRight) as f32 - i.num_presses(Key::ArrowLeft) as f32);
      if d != 0.0 { *value = (*value + d * step.max(span / 100.0)).clamp(min, max); resp.mark_changed(); }
  }
  ```

**A2. `apply_cajal_visuals` anula su propio `contrast_ink` en los widgets estándar.**
- **Dónde:** `lib.rs:180` (`override_text_color = Some(text_fg)`) frente a `lib.rs:210` (`widgets.active.fg_stroke = contrast_ink(accent)`).
- **Mecanismo:** en egui 0.29, `RichText::get_text_color` (`widget_text.rs:408-418`) devuelve `override_text_color` como color explícito de la galley. El `fg_stroke` del estado del widget queda como *fallback* que nunca se usa.
- **Evidencia (Verificado, H1):** un `egui::Button` presionado en Dark Void con acento Cyan tiene relleno `accent@235`, pero la galley usa `#EEF2F8` (`text_fg`), no `#101218` (`contrast_ink`). Contraste resultante, medido:

  | Acento | Texto actual | Con `contrast_ink` |
  |---|---|---|
  | Cyan | **1,60** | 10,4 |
  | Lime | **1,42** | 11,7 |
  | Amber | **1,86** | 8,9 |
  | Pink | **2,68** | 6,2 |

  Cyan + Dark Void es la configuración por defecto del sistema, y el resultado contradice el Principio 3 de la guía (l. 22).
- **Corrección:** no fijar `override_text_color`. Ajustar `widgets.{noninteractive,inactive,hovered,open}.fg_stroke = text_fg` y dejar `active.fg_stroke = contrast_ink(accent)`. Añadir una prueba que lea `galley.job.sections[0].format.color`.

**A3. El sistema de color no garantiza contraste para el acento en Light Archival.**
- **Dónde:** `ui_accent` (`lib.rs:54-65`) solo remapea White en modo claro. Usos del acento en primer plano: claves `[ KEY ]` de `draw_shortcut_row` (`898-904`), `hyperlink_color` (`184`), aro del pod (`129`).
- **Evidencia (Verificado, `review_color_audit.py`):**

  | Canal | Texto `[ KEY ]` sobre `key_bg` | Hipervínculo sobre canvas | Aro del pod sobre canvas |
  |---|---|---|---|
  | Cyan | **1,26** | **1,34** | 1,15 |
  | Lime | **1,11** | **1,18** | 1,09 |
  | Amber | **1,47** | **1,56** | 1,18 |
  | Pink | 2,14 | 2,27 | 1,38 |
  | Purple | 3,95 | 4,19 | 1,70 |

  WCAG pide 4,5:1 para texto y 3:1 para componentes. Dato colateral: el showcase en modo claro usa Purple, la mejor opción posible, cuando el README dice que funciona «any single highlight accent».
- **Corrección:** separar `accent_fill` de `accent_fg`, derivando un `accent_fg` oscurecido en OKLCH hasta ≥ 4,5:1 contra `pod_bg`. Usar `accent_fg` para texto e hipervínculos, y conservar el acento crudo solo para rellenos y halos.

### MEDIA

**M1. `handle_frameless_window_chrome` le roba la pulsación a popups o áreas de egui que caen en la franja superior.**
- **Dónde:** `lib.rs:1183-1190`. Solo excluye `top_pod_rect` y `win_ctrl_rect`.
- **Evidencia (Verificado, H7):** un `Area` en `Order::Foreground` con un botón en y ≈ 17. Con `ctx.is_pointer_over_area() == true`, la pulsación emite `ViewportCommand::StartDrag`.
- **Corrección:** `&& !ctx.is_pointer_over_area()`, que usa los rectángulos del frame anterior y por tanto funciona al inicio de `update`. Alternativa: aceptar `&[Rect]` de exclusión.

**M2. `centered_fixed_row` se queda pegado en modo *wrap*.**
- **Dónde:** `lib.rs:1345-1349`. La rama de envoltura nunca actualiza el ancho cacheado.
- **Evidencia (Verificado, H2):** un frame con 12 botones (w = 808) y luego 5 frames con 2 botones (≈ 128 px en 500 px disponibles). La fila sigue alineada a la izquierda (`left = 0`) y la caché sigue en 808 para siempre.
- **Efecto secundario:** en esa rama tampoco se respeta `row_h`, lo que contradice el «fixed-height» del doc (`1287`).
- **Corrección:** medir y escribir la caché también en la rama *wrap*, o invalidar con un hash del contenido o del modo:

  ```rust
  let inner = ui.horizontal_wrapped(|ui| add_contents(ui));
  ui.ctx().data_mut(|d| d.insert_temp(id, inner.response.rect.width()));
  ```

**M3. Las tostadas usan un `Id` fijo y dos simultáneas causan repintado perpetuo.**
- **Dónde:** `lib.rs:1395` (`Id::new("cajal_glass_floating_toast")`). La guía promete «Stacked Toasts» (l. 46).
- **Evidencia (Verificado, H3):** con una tostada, `repaint_delay` = `Duration::MAX` tras 12 frames. Con dos, `repaint_delay` = **0 ns**: la caché de tamaño compartida oscila y fuerza `request_repaint()` en cada frame (CPU/GPU al 100 % en una app reactiva).
- **Corrección:** añadir un parámetro `id: Id` (o `id_salt`) y apilar con un índice.

**M4. Arrastrar sobre la etiqueta del slider pone el valor en el mínimo sin aviso.**
- **Dónde:** `lib.rs:770-798`. El `Sense` abarca etiqueta + pista + valor, y `resp.dragged()` aplica la x del puntero aunque la pulsación empezó sobre la etiqueta.
- **Evidencia (Verificado, H5):** pulsar en x = 30 o x = 60 (sobre «Transparency») y mover 12 px cambia el valor de 15 a **1** (mínimo del rango).
- **Por qué importa en ciencia:** se altera un parámetro de análisis sin intención.
- **Corrección:** aceptar el arrastre solo si `press_origin` está dentro de `rect.expand2(vec2(6.0, 0.0))`, o asignar un `Sense` distinto a etiqueta y valor (dos `interact`).

**M5. La heurística `contrast_ink` (luma Rec.601 sobre sRGB gamma, umbral 140) está mal calibrada para acentos arbitrarios.**
- **Dónde:** `lib.rs:68-75`.
- **Evidencia (Verificado):** en una malla sRGB de paso 5 (140 608 colores):
  - elige la tinta de **menor** contraste en el **21,1 %** de los casos;
  - deja por debajo de 4,5:1 el 24,0 % de los colores, frente al 6,0 % con la elección óptima según WCAG;
  - el peor caso es `rgb(0, 235, 15)`: 1,56:1 cuando el óptimo es 11,5:1.

  Los 7 canales propios salen bien. El problema aparece con «any single highlight accent».
- **Corrección:** elegir la tinta con `max(cr(dark, c), cr(light, c))` usando luminancia relativa (unas 10 líneas) y añadir una prueba exhaustiva sobre la malla.

**M6. Paleta categórica frente a daltonismo y uniformidad perceptual.**
- **Dónde:** `lib.rs:20-26`.
- **Evidencia (Verificado; Machado 2009 con severidad 1,0 + CIEDE2000):**

  | Condición | Par más cercano | ΔE00 |
  |---|---|---|
  | Visión normal | Pink–Purple | 29,3 |
  | Deuteranopía | **Lime–Amber** | **3,8** (casi indistinguibles) |
  | Tritanopía | Cyan–Lime | 7,9 |
  | Protanopía | Lime–Amber | 11,7 |

  - L* va de 48 (Purple) a 88 (Lime), así que la saliencia es desigual.
  - El «chromatic echo» comunica el canal **solo por color**. El tooltip `"{n}: {name}"` existe en el swatch, pero no en el aro, la tile ni el knob.
- **Corrección:** redundancia no cromática (número o letra del canal en el `[● Menu]` o el badge, patrón en el aro) y documentar los pares problemáticos. Sustituir Amber por un azul que mantenga la separación con Lime bajo deutan, o seguir un esquema validado (Okabe–Ito, o el par verde/magenta habitual en microscopía).

**M7. MSRV no declarado e incompatible con el de egui.**
- **Dónde:** `lib.rs:1255` y `1339` usan `Option::is_none_or`, estable desde Rust **1.82**. egui 0.29 declara `rust-version = "1.76"` y `Cargo.toml` no declara ninguno.
- **Evidencia:** **Verificado** en código y documentación. No lo ejecuté en un toolchain antiguo porque las reglas de la revisión prohíben instalarlo.
- **Corrección:** `rust-version = "1.82"`, o `map_or(true, …)` para mantener 1.76, más un job de CI con ese toolchain.

**M8. API poco idiomática y difícil de extender.**
- **Dónde:** `draw_icon_tile(ui, active, enabled, status_pip, accent, light_mode, …)` (`532-540`) tiene 4 `bool` posicionales, intercambiables en silencio. Otros puntos:
  - `accent, light_mode` se pasa a mano a ~15 funciones.
  - `draw_labeled_slider` devuelve `bool` en vez de `Response` (pierde `rect`, foco, `on_hover_*` y `changed()`), recibe `value_text: String` por valor y lo clona (`727`, `758`) y lleva `#[allow(clippy::too_many_arguments)]`.
  - `register_pod_window_drag(ui, ctx, …)` es redundante, porque `ui.ctx()` ya da el contexto.
  - `cajal_color_rgb(0 | 8..)` devuelve Cyan sin avisar (`35`, `44`).
  - Las structs públicas sin `#[non_exhaustive]` hacen que añadir un token rompa semver.
- **Evidencia:** **Verificado** por lectura de las firmas.
- **Corrección:** un `CajalTheme { accent, polarity }` guardado en `ctx.data` o pasado por referencia, widgets como `impl egui::Widget` con *builder*, y un `enum CajalChannel`:

  ```rust
  ui.add(PillButton::new("Fit [ F ]").active(true).enabled(ok));
  let r = ui.add(LabeledSlider::new("Size", &mut v, 1.0..=20.0).step(0.5).value_text(&txt));
  if r.changed() { … }
  ```

**M9. *Drift* entre la guía y el código, y claims sin evidencia.**
- **§5.3 contra el código:** la guía (l. 343-408) usa `Order::Middle`, `Sense::click()`, retorno `()`, sin `.round()` y sin glifo Restore. El código (`922-1080`) usa `Foreground`, `click_and_drag`, `-> Rect` y redondeo. La propia guía en §7.1.5 contradice §5.3. **Verificado** por diff manual.
- **Contradicción con la Regla 6:** los fragmentos de §5.1–5.3 omiten el sufijo `_f32` que la Regla 6 exige, y lo comprobé: dispara un lint *future-incompatible*. **Verificado.**
- **Claims del README sin respaldo:** «verified across 1.0×–2.0× display scales» (README:28) solo está probado en modo headless. «every click fires cleanly» (README:27) no tiene ninguna prueba de clic. «~500+ lines of boilerplate» y «15–25 % del viewport» (guía, l. 12) carecen de medición. **Verificado**: no existe evidencia en el repo.
- **Showcase (Inferido):** probablemente no es una captura del crate. La tipografía no coincide con las fuentes por defecto de egui (Ubuntu-Light/Hack), el crate nunca configura fuentes y el gráfico de violines no forma parte del crate. No hay script que la regenere.
- **Corrección:** generar la guía o los fragmentos desde el código, por ejemplo con `include_str!` + doctests o enlazando a `docs.rs`. Añadir `examples/showcase.rs` y producir el PNG con una captura real (`egui_kittest`, en egui ≥ 0.30).

**M10. Mantenimiento: egui 0.29 frente a **0.38.1** vigente, sin CI y sin publicar.**
- **Evidencia (Verificado):**
  - `cargo search` devuelve egui 0.38.1.
  - `cajal-glass` no está en crates.io.
  - No existe `.github/`.
  - `cargo publish --dry-run` avisa por la falta de `repository`, `documentation` y `homepage`.
  - El paquete incluye el PNG (~300 KB) porque no hay `exclude`.
- **Camino de migración (Inferido):** el código usa por todas partes `Rounding` (pasa a `CornerRadius` en 0.31), `Frame::none()` (pasa a `Frame::NONE`), `Shadow` con campos `f32` (pasan a `u8`/`i8` en 0.31) y `screen_rect()` (depreca en 0.32).
- **Corrección:** CI con `fmt`, `clippy -D warnings`, `test`, `doc` y MSRV. Una feature o rama por versión de egui, CHANGELOG y política semver por escrito.

### BAJA

- **B1. `StartDrag` repetido** (`lib.rs:395-397`). Un solo gesto emite **4** `StartDrag` (**Verificado**, H8). El impacto en X11/Wayland, donde el compositor toma el puntero, es **Inferido**. Conviene marcar «ya enviado» en `ctx.data` hasta soltar el botón.
- **B2. «Never overlap» es falso por debajo de unos 540 px** (`lib.rs:318`, `343`). El pod se superpone a los controles de ventana en 28 casos (anchos 400–530, ambos lados; **Verificado**, H6). La guía (Regla 7) exige una prueba de no-intersección real que el propio crate no tiene: `pod_layout_preserves_wing_clearance` solo hace aritmética. Exponer `MIN_WINDOW_W` o documentar `with_min_inner_size`.
- **B3. Los tooltips prometen atajos que el crate no implementa.** `[ F11 ]` y `[ Ctrl+Q ]` (`lib.rs:1053-1063`), con 0 apariciones de `Key::` en el crate (**Verificado**). Hay que hacerlos parametrizables o documentar que la app debe enlazarlos. Además, F11 suele significar pantalla completa, no maximizar.
- **B4. *Drift* de tokens** (**Verificado**, grep): 85 literales `Color32::from_rgb`.
  - El «texto primario oscuro» tiene 4 valores: 238/242/248, 240/244/250, 250/252/255 y 240/245/255.
  - El claro, 3: 24/26/32, 20/22/28 y 24/26/34.
  - `12.5` aparece 8 veces y `25.0` 7 veces como números mágicos. `measure_pill_w` duplica la fórmula de `draw_pill_button`.
  - Corrección: constantes públicas (`ROW2_H`, `PILL_FONT`, …) y widgets que lean `surface_tokens()`.
- **B5. Contraste no textual** (**Verificado**): pista del slider frente al pod en modo oscuro, 1,55:1; borde de chip en reposo, 1,36 y 1,43:1; glifo de icono deshabilitado en modo claro, 2,34:1. Queda atenuado porque el valor también aparece en número.
- **B6. El paso del slider se redondea respecto a 0, no a `min`** (`lib.rs:788-790`). Con `1.0..=2.0` y `step = 0.3` los valores son {1.0*, 1.2, 1.5, 1.8, 2.0*}, donde * marca los que salen por *clamp* y no por el paso. Es aritmética directa, **Verificado** por lectura. Fórmula correcta: `min + ((raw - min) / step).round() * step`.
- **B7. Trabajo repetido en cada frame:** 3 `layout_no_wrap` por pill y 5 por slider, con `to_string()`; `format!` del tooltip del swatch en cada frame. Su coste medido es bajo (+8 %; **Verificado**). Es fácil de limpiar: reutilizar la galley ya medida y usar `on_hover_ui` perezoso.
- **B8. No hay helper para el lienzo redondeado** (**Inferido**). `apply_cajal_visuals` fija `panel_fill = canvas_bg` y un `CentralPanel` por defecto pinta esquinas cuadradas bajo el aro de 16 px. Con `with_transparent(true)` en X11 sin compositor, las esquinas salen negras. Falta `canvas_frame(light) -> Frame` con `rounding(16)`.

---

## 4. Lo que no está probado y pruebas sugeridas

| Área sin probar | Prueba sugerida |
|---|---|
| Claim central de la Regla 3 (clic sobre botón dentro de un pod arrastrable) | Pod con `register_pod_window_drag` + pill. Pulsar, mover 3 px y soltar: `clicked() == true` y 0 `StartDrag`. Mover 8 px desde el fondo: 1 `StartDrag`. |
| `contrast_ink`, `ui_accent`, `surface_tokens` | Prueba exhaustiva: ≥ 4,5:1 para los 7 canales × 2 polaridades en cada par texto/fondo que emite el crate. |
| `apply_cajal_visuals` | Leer el color de la galley de un `Button` activo, `Checkbox` y `TextEdit` (detecta A2). |
| Slider | Mapeo puntero→valor, `step` relativo a `min`, arrastre iniciado en la etiqueta (M4), teclado (A1), `enabled = false`. |
| `handle_frameless_window_chrome` | Tabla de 8 direcciones → `BeginResize(dir)`, `maximized ⇒ false`, exclusión de áreas (M1). |
| `centered_fixed_row` | Transición de *wrap* a centrado (M2) y altura en la rama *wrap*. |
| `render_floating_toast` | Dos instancias (M3), `fade ≤ 0,01`, clic para descartar. |
| Accesibilidad | Árbol AccessKit con rol y nombre por widget; ciclo de foco con `Tab` y anillo visible. Con egui ≥ 0.30, `egui_kittest` hace ambas cosas y además *snapshot* de imagen. |
| Regla 7 de la guía | Intersección real `pod_rect` frente a `render_wing_window_controls` a 960 × 640 y 1440 × 900, controles a izquierda y derecha. |
| Plataforma | Al menos validación manual documentada (protocolo + capturas) en GNOME/Wayland 125 %, KDE/X11, Windows 150 % y macOS Retina. |

---

## 5. Hoja de ruta priorizada para v0.3.0

**Correcciones obligatorias (bloquean la aprobación):**
- [ ] A2: quitar `override_text_color` y asignar el `fg_stroke` por estado, con prueba de regresión.
- [ ] A1: `widget_info` en los 5 widgets, anillo de foco y teclado en el slider.
- [ ] A3/M5: tokens `accent_fg` con contraste garantizado y `contrast_ink` basado en WCAG, con pruebas.
- [ ] M1, M2, M3, M4: corregir y añadir una prueba por cada una (ya existen como H7, H2, H3, H5).
- [ ] M7: declarar `rust-version` y comprobarlo en CI.
- [ ] M9: alinear la guía §5 con `lib.rs` (o generarla desde ahí) y quitar o respaldar los claims sin evidencia.
- [ ] CI mínima: `fmt`, `clippy -D warnings`, `test`, `doc` y MSRV.

**Sugerencias opcionales (mejoran la nota):**
- [ ] M8: `CajalTheme` + widgets *builder* `impl Widget`, `enum CajalChannel`, `#[non_exhaustive]`.
- [ ] M6: redundancia no cromática y una paleta revisada para daltonismo, con tabla ΔE00 en la guía.
- [ ] M10: plan de migración a egui ≥ 0.31; publicar en crates.io con metadatos completos y `exclude = ["docs/*.png"]`.
- [ ] `examples/showcase.rs` reproducible y regeneración del PNG desde el código.
- [ ] B1–B8: limpieza menor (constantes de tokens, `StartDrag` único, helper `canvas_frame`, tooltips parametrizables).
- [ ] Partir `lib.rs` en módulos (`tokens`, `chrome`, `widgets`, `layout`) y documentar los 30 ítems públicos con ejemplos (doctests).
- [ ] Evaluación con usuarios: un estudio pequeño (n ≈ 8–12, microscopistas) que mida tiempo por tarea y errores frente a una barra egui convencional, más la fracción de viewport recuperada, para sostener la tesis de «specimen first».

---

## 6. Preguntas para la defensa oral

1. ¿La imagen `docs/cajal-glass-showcase.png` es una captura real de una app con este crate? Si lo es, ¿con qué fuentes y qué código? Si no, ¿por qué se presenta como «v0.2.0 showcase»?
2. ¿Por qué eligió luma Rec.601 sobre sRGB gamma con umbral 140 para `contrast_ink`, y no la luminancia relativa WCAG? ¿Cómo responde al 21 % de decisiones subóptimas medido?
3. En el «chromatic echo», ¿cómo distingue un deuteranope el canal Lime del Amber (ΔE00 ≈ 3,8)? ¿Qué redundancia no cromática propone?
4. ¿Qué evidencia, más allá de las pruebas headless, respalda «every click fires cleanly» y «verified across 1.0×–2.0×»? ¿En qué compositores y sistemas operativos? ¿Con qué protocolo?
5. Frente a `re_ui` (Rerun), `egui-aesthetix` y `catppuccin-egui`, ¿cuál es exactamente la contribución nueva? ¿Cuál es su estrategia de compatibilidad (semver y MSRV) para migrar a egui 0.31+?

---

## 7. Comentario final del comité

El candidato demuestra un oficio real en egui: el análisis del rebote con DPI fraccional es lo mejor del trabajo. Identificó el mecanismo, lo resolvió y lo blindó con una prueba que de verdad discrimina. Las «lecciones» de la guía resisten la verificación independiente. Pero un sistema de diseño para software científico se juzga también por su accesibilidad, la garantía de contraste de sus tokens y la coherencia entre la documentación y el código, y en esos tres ejes hay defectos verificados que contradicen los propios principios de la guía.

Con las correcciones obligatorias y una validación empírica mínima (CI, pruebas de interacción y protocolo en pantallas reales), este trabajo podría alcanzar con holgura un 8/10.
