//! Evidencia de la revisión independiente de posgrado (v0.2.0). No forma parte del crate.
//! Ver docs/reviews/v0.2.0-postgrad/evidence/README.md para ejecutarlo.
use cajal_glass::*;
use egui::*;
use std::time::Duration;

fn raw(w: f32, h: f32, events: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h))),
        events,
        ..Default::default()
    }
}

fn press(p: Pos2) -> Event {
    Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() }
}

fn key(k: Key) -> Event {
    Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::default() }
}

fn flatten(shapes: &[epaint::ClippedShape]) -> Vec<Shape> {
    fn rec(s: &Shape, out: &mut Vec<Shape>) {
        if let Shape::Vec(v) = s {
            for x in v {
                rec(x, out)
            }
        } else {
            out.push(s.clone())
        }
    }
    let mut out = vec![];
    for cs in shapes {
        rec(&cs.shape, &mut out);
    }
    out
}

fn start_drags(out: &FullOutput) -> usize {
    out.viewport_output
        .get(&ViewportId::ROOT)
        .map(|v| v.commands.iter().filter(|c| matches!(c, ViewportCommand::StartDrag)).count())
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// H1: apply_cajal_visuals sets override_text_color, so widgets.active.fg_stroke = contrast_ink()
//     never reaches stock-button text. Pressed button in Dark Void + Cyan: near-white text on cyan.
#[test]
fn h1_override_text_color_defeats_active_contrast_ink() {
    let ctx = Context::default();
    let accent = Color32::from_rgb(0, 229, 255);
    let btn_rect = std::cell::Cell::new(Rect::NOTHING);
    let run = |ev: Vec<Event>| {
        ctx.run(raw(800.0, 300.0, ev), |ctx| {
            apply_cajal_visuals(ctx, accent, false);
            CentralPanel::default().show(ctx, |ui| {
                btn_rect.set(ui.button("Fit").rect);
            });
        })
    };
    run(vec![]);
    let c = btn_rect.get().center();
    run(vec![Event::PointerMoved(c)]);
    run(vec![press(c)]);
    let out = run(vec![]);
    let shapes = flatten(&out.shapes);
    let fill_ok = shapes.iter().any(|s| matches!(s, Shape::Rect(r) if r.fill == with_alpha(accent, 235)));
    let text = shapes
        .iter()
        .find_map(|s| match s {
            Shape::Text(t) if t.galley.text() == "Fit" => Some(t.clone()),
            _ => None,
        })
        .unwrap();
    let glyph_col = text.galley.job.sections[0].format.color;
    println!("H1 active fill present={fill_ok} glyph_color={glyph_col:?} fallback={:?} contrast_ink={:?}",
        text.fallback_color, contrast_ink(accent));
    assert!(fill_ok, "button should be in active (pressed) state");
    assert_eq!(glyph_col, Color32::from_rgb(238, 242, 248), "text uses text_fg, not contrast_ink");
    assert_ne!(glyph_col, contrast_ink(accent));
}

// ---------------------------------------------------------------------------
// H2: centered_fixed_row never refreshes its cached width in the wrap branch -> once too wide,
//     a row stays wrapped/left-aligned forever even when its content later fits.
#[test]
fn h2_centered_fixed_row_stale_cache_after_wrap() {
    let ctx = Context::default();
    let id = Id::new("row");
    let mut first_left = 0.0;
    for frame in 0..6 {
        let long = frame == 0;
        let _ = ctx.run(raw(500.0, 200.0, vec![]), |ctx| {
            CentralPanel::default().frame(Frame::none()).show(ctx, |ui| {
                centered_fixed_row(ui, id, 25.0, |ui| {
                    let n = if long { 12 } else { 2 };
                    for i in 0..n {
                        let r = ui.add_sized([60.0, 25.0], Button::new(format!("B{i}")));
                        if i == 0 {
                            first_left = r.rect.left();
                        }
                    }
                });
            });
        });
    }
    let cached: Option<f32> = ctx.data(|d| d.get_temp(id));
    println!("H2 after 5 frames with 2 buttons (~128 px): first button left = {first_left}, cached w = {cached:?}");
    // a centered 2x60px row in 500 px should start near x≈186
    assert!(first_left < 20.0, "row is stuck left/wrapped");
}

// ---------------------------------------------------------------------------
// H3: two simultaneous toasts share the hard-coded Area Id -> size cache thrash -> perpetual repaint.
#[test]
fn h3_two_toasts_share_id_and_never_settle() {
    for n in [1usize, 2] {
        let ctx = Context::default();
        let mut last = Duration::MAX;
        for _ in 0..12 {
            let out = ctx.run(raw(1200.0, 800.0, vec![]), |ctx| {
                render_floating_toast(ctx, 100.0, "Saved ROI mask · 14 annotations", 1.0, Color32::from_rgb(0, 229, 255), false);
                if n == 2 {
                    render_floating_toast(ctx, 140.0, "Exported", 1.0, Color32::from_rgb(0, 229, 255), false);
                }
            });
            last = out.viewport_output[&ViewportId::ROOT].repaint_delay;
        }
        println!("H3 toasts={n} repaint_delay after 12 frames = {last:?}");
        if n == 2 {
            assert_eq!(last, Duration::ZERO, "two toasts -> continuous repaint");
        }
    }
}

// ---------------------------------------------------------------------------
// H4: keyboard: Cajal widgets are Tab-focusable but paint no focus indicator; slider ignores arrows.
#[test]
fn h4_focus_invisible_and_slider_keyboard_dead() {
    let ctx = Context::default();
    let accent = Color32::from_rgb(0, 229, 255);
    let pill_idc = std::cell::Cell::new(Id::NULL);
    let run = |ev: Vec<Event>| {
        ctx.run(raw(800.0, 200.0, ev), |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                pill_idc.set(draw_pill_button(ui, "Fit [ F ]", false, true, accent, false).id);
            });
        })
    };
    let base = flatten(&run(vec![]).shapes);
    run(vec![key(Key::Tab)]);
    let out = run(vec![]);
    let focused = ctx.memory(|m| m.focused());
    let pill_id = pill_idc.get();
    let foc_shapes = flatten(&out.shapes);
    println!("H4 focused={:?} pill={:?} shapes_identical={}", focused, pill_id, format!("{base:?}") == format!("{foc_shapes:?}"));
    assert_eq!(focused, Some(pill_id));
    assert_eq!(format!("{base:?}"), format!("{foc_shapes:?}"), "no focus ring painted");

    // control: stock egui button DOES change appearance when focused
    let ctx2 = Context::default();
    let run2 = |ev: Vec<Event>| {
        ctx2.run(raw(800.0, 200.0, ev), |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                let _ = ui.button("Fit [ F ]");
            });
        })
    };
    let b0 = format!("{:?}", flatten(&run2(vec![]).shapes));
    run2(vec![key(Key::Tab)]);
    let b1 = format!("{:?}", flatten(&run2(vec![]).shapes));
    println!("H4 control egui::Button focus changes paint = {}", b0 != b1);

    // slider keyboard
    let ctx3 = Context::default();
    let mut v = 10.0_f32;
    let run3 = |ev: Vec<Event>, v: &mut f32| {
        ctx3.run(raw(800.0, 200.0, ev), |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                draw_labeled_slider(ui, "Size", v, 1.0..=20.0, 1.0, true, accent, false, format!("{v:.0}px"), "Size");
            });
        })
    };
    run3(vec![], &mut v);
    run3(vec![key(Key::Tab)], &mut v);
    run3(vec![], &mut v);
    let f = ctx3.memory(|m| m.focused());
    for _ in 0..3 {
        run3(vec![key(Key::ArrowRight)], &mut v);
    }
    println!("H4 slider focused={f:?} value after 3x ArrowRight = {v}");
    assert!(f.is_some());
    assert_eq!(v, 10.0);
}

// ---------------------------------------------------------------------------
// H5: a small drag that starts on the slider LABEL text snaps the value to the range minimum.
#[test]
#[ignore = "aserción obsoleta: pulsa en x = 4, fuera de la zona sensible; la reproducción válida de M4 es h5b_probe"]
fn h5_drag_on_label_snaps_slider_to_min() {
    let ctx = Context::default();
    let accent = Color32::from_rgb(0, 229, 255);
    let mut v = 15.0_f32;
    let run = |ev: Vec<Event>, v: &mut f32| {
        ctx.run(raw(800.0, 200.0, ev), |ctx| {
            CentralPanel::default().frame(Frame::none()).show(ctx, |ui| {
                draw_labeled_slider(ui, "Transparency", v, 1.0..=20.0, 0.5, true, accent, false, "15".into(), "");
            });
        })
    };
    run(vec![], &mut v);
    let p0 = Pos2::new(4.0, 12.0); // on the label text, far left of the track
    run(vec![Event::PointerMoved(p0)], &mut v);
    run(vec![press(p0)], &mut v);
    run(vec![Event::PointerMoved(p0 + Vec2::new(5.0, 0.0))], &mut v);
    run(vec![Event::PointerMoved(p0 + Vec2::new(10.0, 0.0))], &mut v);
    println!("H5 after 10px: {v}");
    run(vec![Event::PointerMoved(p0 + Vec2::new(16.0, 0.0))], &mut v);
    println!("H5 after 16px: {v} dragged_id={:?} decided={} down={}", ctx.dragged_id(), ctx.input(|i| i.pointer.is_decidedly_dragging()), ctx.input(|i| i.pointer.primary_down()));
    run(vec![Event::PointerMoved(p0 + Vec2::new(20.0, 0.0))], &mut v);
    run(vec![], &mut v);
    println!("H5 value after pressing on label and moving 10 px = {v}");
    assert_eq!(v, 1.0);
}

// ---------------------------------------------------------------------------
// H6: compute_pod_layout's "never overlap" claim vs real wing-control rects.
#[test]
fn h6_pod_vs_wing_controls_overlap_sweep() {
    let mut first_ok = None;
    let mut overlaps = vec![];
    for w in (400..=1600).step_by(10) {
        let w = w as f32;
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(w, 800.0));
        let m = compute_pod_layout(screen, 300.0, 3, 220.0, 3);
        let pod = Rect::from_min_size(Pos2::new(m.pod_x, m.pod_y), Vec2::new(m.pod_outer_w, 81.0));
        for left in [false, true] {
            let ctx = Context::default();
            let mut wr = Rect::NOTHING;
            let _ = ctx.run(raw(w, 800.0, vec![]), |ctx| {
                wr = render_wing_window_controls(ctx, Color32::WHITE, false, left);
            });
            if pod.intersects(wr) {
                overlaps.push((w, left));
            } else if first_ok.is_none() && !left {
                first_ok = Some(w);
            }
        }
    }
    let max_overlap = overlaps.iter().map(|o| o.0).fold(0.0, f32::max);
    println!("H6 overlapping widths (w, controls_left): count={} max_w={max_overlap} sample={:?}", overlaps.len(), &overlaps[..overlaps.len().min(6)]);
}

// ---------------------------------------------------------------------------
// H7: handle_frameless_window_chrome starts an OS drag even when the press lands on a
//     Foreground popup/Area inside the top strip (only pod & wing rects are excluded).
#[test]
fn h7_top_strip_drag_steals_press_from_popup() {
    let ctx = Context::default();
    let pod = Rect::from_min_size(Pos2::new(500.0, 12.0), Vec2::new(400.0, 81.0));
    let wing = Rect::from_min_size(Pos2::new(1300.0, 24.0), Vec2::new(80.0, 24.0));
    let popup_btn = std::cell::Cell::new(Rect::NOTHING);
    let consumed_c = std::cell::Cell::new(false);
    let run = |ev: Vec<Event>| {
        ctx.run(raw(1400.0, 900.0, ev), |ctx| {
            consumed_c.set(handle_frameless_window_chrome(ctx, pod, wing, FramelessChromeConfig::default()));
            Area::new(Id::new("user_popover")).order(Order::Foreground).fixed_pos(Pos2::new(200.0, 8.0)).show(ctx, |ui| {
                popup_btn.set(ui.button("Open Micrograph…").rect);
            });
        })
    };
    run(vec![]);
    let p = popup_btn.get().center();
    run(vec![Event::PointerMoved(p)]);
    let over = ctx.is_pointer_over_area();
    let out = run(vec![press(p)]);
    println!("H7 press at {p:?} (pointer over egui area = {over}) -> StartDrag commands = {}", start_drags(&out));
    assert!(over);
    assert_eq!(start_drags(&out), 1);
}

// ---------------------------------------------------------------------------
// H8: register_pod_window_drag re-sends StartDrag on every frame of the drag.
#[test]
fn h8_pod_drag_resends_start_drag_each_frame() {
    let ctx = Context::default();
    let mut total = 0;
    let p0 = Pos2::new(50.0, 50.0);
    let evs = vec![
        vec![],
        vec![Event::PointerMoved(p0)],
        vec![press(p0)],
        vec![Event::PointerMoved(p0 + Vec2::new(6.0, 0.0))],
        vec![Event::PointerMoved(p0 + Vec2::new(12.0, 0.0))],
        vec![Event::PointerMoved(p0 + Vec2::new(18.0, 0.0))],
        vec![Event::PointerMoved(p0 + Vec2::new(24.0, 0.0))],
    ];
    for ev in evs {
        let out = ctx.run(raw(800.0, 400.0, ev), |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                register_pod_window_drag(ui, &ui.ctx().clone(), Rect::from_min_size(Pos2::new(10.0, 10.0), Vec2::new(300.0, 80.0)), "pod");
            });
        });
        total += start_drags(&out);
    }
    println!("H8 StartDrag commands emitted during one drag gesture = {total}");
    assert!(total > 1);
}

// ---------------------------------------------------------------------------
// N1: negative control for the fractional-DPI claim: does the shipped test harness detect
//     a NAIVE Area::pivot(CENTER_CENTER) implementation? (If not, the test cannot support the claim.)
fn dpi_harness(naive: bool) -> Result<(), String> {
    for &ppp in &[1.0_f32, 1.25, 1.5, 1.75, 2.0] {
        for &win_h in &[885.0_f32, 899.0, 900.0, 901.0, 902.0, 1152.0] {
            let ctx = Context::default();
            ctx.set_pixels_per_point(ppp);
            let mut settled: Option<(Pos2, f32)> = None;
            for frame in 0..8 {
                let r = RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, win_h))),
                    time: Some(frame as f64 * 0.05),
                    events: vec![Event::PointerMoved(Pos2::new(120.0 + frame as f32 * 15.0, 200.0))],
                    ..Default::default()
                };
                let out = ctx.run(r, |ctx| {
                    let bounds = Rect::from_min_max(Pos2::new(0.0, 74.0), Pos2::new(1440.0, win_h));
                    let body = |ui: &mut Ui| {
                        Frame::none().inner_margin(Margin::same(22.0)).show(ui, |ui| {
                            ui.set_width(386.0);
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new("Splash Title").size(26.0).strong());
                                ui.label("Subtitle line");
                            });
                        });
                    };
                    if naive {
                        Area::new(Id::new("naive")).order(Order::Middle).pivot(Align2::CENTER_CENTER).fixed_pos(bounds.center()).show(ctx, body);
                    } else {
                        show_stable_centered_area(ctx, Id::new("s"), bounds, Vec2::new(430.0, 260.0), Order::Middle, body);
                    }
                });
                if frame < 3 {
                    continue;
                }
                let (tpos, cs) = out
                    .shapes
                    .iter()
                    .find_map(|cs| match &cs.shape {
                        Shape::Text(ts) if ts.galley.text() == "Splash Title" => Some((ts.pos, cs.clone())),
                        _ => None,
                    })
                    .ok_or("no title")?;
                let prims = ctx.tessellate(vec![cs], ppp);
                let gy = prims
                    .iter()
                    .find_map(|p| match &p.primitive {
                        epaint::Primitive::Mesh(m) => m.vertices.first().map(|v| v.pos.y),
                        _ => None,
                    })
                    .ok_or("no mesh")?;
                match settled {
                    None => settled = Some((tpos, gy)),
                    Some((ep, eg)) => {
                        if ep != tpos || eg != gy {
                            return Err(format!("drift ppp={ppp} h={win_h} frame={frame}: pos.y {:.7}->{:.7} / glyph_y {:.7}->{:.7} (phys px delta {:.4})", ep.y, tpos.y, eg, gy, (gy-eg)*ppp));
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn n1_dpi_test_negative_control() {
    let stable = dpi_harness(false);
    let naive = dpi_harness(true);
    println!("N1 stable={stable:?}\nN1 naive pivot={naive:?}");
}

// ---------------------------------------------------------------------------
// N2: vacuity check for `centered_fixed_row_preserves_height_across_modes`: same assertion with a
//     DIFFERENT row_h per mode (28 vs 60). If it still passes, the shipped test cannot detect height jitter.
#[test]
fn n2_height_test_vacuity() {
    let ctx = Context::default();
    let mut expected: Option<f32> = None;
    let mut all_equal = true;
    let mut seen = vec![];
    for (mode, row_h, labels) in [(0u8, 28.0, vec!["Sketch", "Style"]), (1u8, 60.0, vec!["Fill", "Brush", "Eraser"])] {
        for _ in 0..2 {
            let mut bar_max_y = 0.0_f32;
            let mut real_panel_h = 0.0_f32;
            let _ = ctx.run(raw(1200.0, 200.0, vec![]), |ctx| {
                let r = TopBottomPanel::top("test_tb").show(ctx, |ui| {
                    centered_fixed_row(ui, Id::new(("test_row", mode)), row_h, |ui| {
                        for l in &labels {
                            let _ = ui.button(*l);
                        }
                    });
                    bar_max_y = ui.max_rect().max.y;
                });
                real_panel_h = r.response.rect.height();
            });
            seen.push((mode, bar_max_y, real_panel_h));
            match expected {
                None => expected = Some(bar_max_y),
                Some(e) => all_equal &= e == bar_max_y,
            }
        }
    }
    println!("N2 (mode, ui.max_rect().max.y, actual panel height) = {seen:?}; shipped assertion would pass = {all_equal}");
}

// ---------------------------------------------------------------------------
// N3: Guide Rule 1 claim (nested ui.horizontal inside a 25 px row shifts children by 3.5 pt).
#[test]
fn n3_rule1_staircase_claim() {
    let ctx = Context::default();
    let mut ys = vec![];
    let _ = ctx.run(raw(800.0, 200.0, vec![]), |ctx| {
        CentralPanel::default().show(ctx, |ui| {
            ui.allocate_ui_with_layout(Vec2::new(600.0, 25.0), Layout::left_to_right(Align::Center), |ui| {
                ys.push(ui.allocate_exact_size(Vec2::new(30.0, 25.0), Sense::hover()).0.min.y);
                ui.horizontal(|ui| {
                    ys.push(ui.allocate_exact_size(Vec2::new(30.0, 25.0), Sense::hover()).0.min.y);
                    ui.horizontal(|ui| {
                        ys.push(ui.allocate_exact_size(Vec2::new(30.0, 25.0), Sense::hover()).0.min.y);
                    });
                });
            });
        });
    });
    println!("N3 min.y flat / nested1 / nested2 = {ys:?}");
}

// float literal lint claim (Rule 6): compile without _f32 suffix
#[test]
fn n4_float_literal_without_suffix() {
    let _s = Stroke::new(1.0, Color32::RED);
    let _r = Rounding::same(7.0);
}

#[test]
fn h5b_probe() {
    for x0 in [4.0_f32, 30.0, 60.0, 110.0, 130.0] {
        let ctx = Context::default();
        let accent = Color32::from_rgb(0, 229, 255);
        let mut v = 15.0_f32;
        let mut rect = Rect::NOTHING;
        let mut run = |ev: Vec<Event>, v: &mut f32, rect: &mut Rect| {
            ctx.run(raw(800.0, 200.0, ev), |ctx| {
                CentralPanel::default().frame(Frame::none()).show(ctx, |ui| {
                    let start = ui.cursor().min;
                    draw_labeled_slider(ui, "Transparency", v, 1.0..=20.0, 0.5, true, accent, false, "15".into(), "");
                    *rect = Rect::from_min_max(start, ui.min_rect().max);
                });
            })
        };
        run(vec![], &mut v, &mut rect);
        let p0 = Pos2::new(x0, 12.0);
        run(vec![Event::PointerMoved(p0)], &mut v, &mut rect);
        run(vec![press(p0)], &mut v, &mut rect);
        for dx in [4.0, 8.0, 12.0] { println!("  dragged_id={:?}", ctx.dragged_id());
            run(vec![Event::PointerMoved(p0 + Vec2::new(dx, 0.0))], &mut v, &mut rect);
        }
        println!("H5b rect={rect:?} press x={x0} -> value {v}");
    }
}

#[test]
fn n1b_naive_worst_glyph_delta() {
    let mut worst = (0.0_f32, 0.0_f32, 0.0_f32);
    for &ppp in &[1.0_f32, 1.25, 1.5, 1.75, 2.0] {
        for h in 880..=910 {
            let win_h = h as f32;
            let ctx = Context::default();
            ctx.set_pixels_per_point(ppp);
            let mut ys = vec![];
            for frame in 0..10 {
                let r = RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, win_h))),
                    events: vec![Event::PointerMoved(Pos2::new(120.0 + frame as f32 * 15.0, 200.0))],
                    ..Default::default()
                };
                let out = ctx.run(r, |ctx| {
                    let bounds = Rect::from_min_max(Pos2::new(0.0, 74.0), Pos2::new(1440.0, win_h));
                    Area::new(Id::new("naive")).pivot(Align2::CENTER_CENTER).fixed_pos(bounds.center()).show(ctx, |ui| {
                        Frame::none().inner_margin(Margin::same(22.0)).show(ui, |ui| {
                            ui.set_width(386.0);
                            ui.label(RichText::new("Splash Title").size(26.0));
                            ui.label("Subtitle line");
                        });
                    });
                });
                if frame < 3 { continue; }
                for cs in &out.shapes {
                    if let Shape::Text(ts) = &cs.shape {
                        if ts.galley.text() == "Subtitle line" {
                            let prims = ctx.tessellate(vec![cs.clone()], ppp);
                            if let Some(y) = prims.iter().find_map(|p| match &p.primitive { epaint::Primitive::Mesh(m) => m.vertices.first().map(|v| v.pos.y), _ => None }) { ys.push(y); }
                        }
                    }
                }
            }
            let mn = ys.iter().cloned().fold(f32::MAX, f32::min);
            let mx = ys.iter().cloned().fold(f32::MIN, f32::max);
            if (mx - mn) * ppp > worst.0 { worst = ((mx - mn) * ppp, ppp, win_h); }
        }
    }
    println!("N1b naive pivot worst glyph y spread over settled frames = {:.4} physical px (ppp={}, h={})", worst.0, worst.1, worst.2);
}

#[test]
fn n1c_stable_worst_glyph_delta() {
    let mut worst = (0.0_f32, 0.0_f32, 0.0_f32);
    for &ppp in &[1.0_f32, 1.25, 1.5, 1.75, 2.0] {
        for h in 880..=910 {
            let win_h = h as f32;
            let ctx = Context::default();
            ctx.set_pixels_per_point(ppp);
            let mut ys = vec![];
            for frame in 0..10 {
                let r = RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, win_h))),
                    events: vec![Event::PointerMoved(Pos2::new(120.0 + frame as f32 * 15.0, 200.0))],
                    ..Default::default()
                };
                let out = ctx.run(r, |ctx| {
                    let bounds = Rect::from_min_max(Pos2::new(0.0, 74.0), Pos2::new(1440.0, win_h));
                    show_stable_centered_area(ctx, Id::new("s"), bounds, Vec2::new(430.0, 120.0), Order::Middle, |ui| {
                        Frame::none().inner_margin(Margin::same(22.0)).show(ui, |ui| {
                            ui.set_width(386.0);
                            ui.label(RichText::new("Splash Title").size(26.0));
                            ui.label("Subtitle line");
                        });
                    });
                });
                if frame < 3 { continue; }
                for cs in &out.shapes {
                    if let Shape::Text(ts) = &cs.shape {
                        if ts.galley.text() == "Subtitle line" {
                            let prims = ctx.tessellate(vec![cs.clone()], ppp);
                            if let Some(y) = prims.iter().find_map(|p| match &p.primitive { epaint::Primitive::Mesh(m) => m.vertices.first().map(|v| v.pos.y), _ => None }) { ys.push(y); }
                        }
                    }
                }
            }
            let mn = ys.iter().cloned().fold(f32::MAX, f32::min);
            let mx = ys.iter().cloned().fold(f32::MIN, f32::max);
            if (mx - mn) * ppp > worst.0 { worst = ((mx - mn) * ppp, ppp, win_h); }
        }
    }
    println!("N1c stable area worst glyph y spread over settled frames = {:.4} physical px (ppp={}, h={})", worst.0, worst.1, worst.2);
}
