use cajal_glass::*;
use egui::*;
use std::time::Instant;
fn bench(cajal: bool) -> f64 {
    let ctx = Context::default();
    let accent = Color32::from_rgb(0, 229, 255);
    let frames = 200;
    let mut t = 0.0;
    for f in 0..frames {
        let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1600.0, 1200.0))), ..Default::default() };
        let s = Instant::now();
        let _ = ctx.run(raw, |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for i in 0..300 {
                        let label = ["Fit [ F ]", "Filled", "Outline", "Help [ F1 ]"][i % 4];
                        if cajal { let _ = draw_pill_button(ui, label, i % 7 == 0, true, accent, false); }
                        else { let _ = ui.add(Button::new(label).min_size(Vec2::new(48.0, 25.0))); }
                    }
                });
            });
        });
        if f >= 20 { t += s.elapsed().as_secs_f64(); }
    }
    t / (frames - 20) as f64 * 1e3
}
#[test]
fn bench_pills_vs_buttons() {
    for _ in 0..2 {
        println!("BENCH 300 widgets/frame: cajal pills {:.3} ms | egui::Button {:.3} ms", bench(true), bench(false));
    }
}
