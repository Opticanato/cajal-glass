use egui::*;
fn main() {
    let ctx = Context::default();
    ctx.enable_accesskit();
    let accent = Color32::from_rgb(0, 229, 255);
    let mut v = 0.5_f32;
    let mut out = None;
    for _ in 0..2 {
        out = Some(ctx.run(RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(900.0, 300.0))), ..Default::default() }, |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                let _ = ui.button("Stock Fit");
                let _ = cajal_glass::draw_pill_button(ui, "Cajal Fit", false, true, accent, false);
                let _ = cajal_glass::draw_icon_tile(ui, false, true, false, accent, false, |_, _, _| {}).on_hover_text("Circle tool");
                let _ = cajal_glass::draw_color_dot(ui, 2, false, Color32::BLACK, false);
                cajal_glass::draw_labeled_slider(ui, "Size", &mut v, 0.0..=1.0, 0.1, true, accent, false, "0.5".into(), "Size");
                let _ = ui.add(Slider::new(&mut v, 0.0..=1.0).text("Stock size"));
            });
        }));
    }
    let upd = out.unwrap().platform_output.accesskit_update.expect("accesskit update");
    for (id, node) in &upd.nodes {
        if node.role() == egui::accesskit::Role::Window { continue; }
        println!("{:?}: role={:?} name={:?} value={:?} numeric={:?} actions_click={}", id, node.role(), node.name(), node.value(), node.numeric_value(), node.supports_action(egui::accesskit::Action::Default));
    }
}
