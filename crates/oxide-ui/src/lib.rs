mod appearance;
pub use appearance::{Preferences, palette};
use egui::{
    Button, Color32, Context, Frame, Margin, Pos2, Response, RichText, Stroke, Ui, Vec2, vec2,
};
pub const BLUE: Color32 = Color32::from_rgb(0, 103, 192);
pub const INK: Color32 = Color32::from_rgb(28, 42, 62);
pub const MUTED: Color32 = Color32::from_rgb(78, 98, 122);
pub const SURFACE: Color32 = Color32::from_rgb(246, 250, 255);
pub const CANVAS: Color32 = Color32::from_rgb(230, 240, 253);
pub fn fluent(ctx: &Context) {
    Preferences::load().apply(ctx);
}
fn style(ctx: &Context, dark: bool) {
    let p = appearance::colors(dark);
    let mut s = (*ctx.style()).clone();
    s.visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    s.visuals.override_text_color = Some(p.text);
    s.visuals.panel_fill = p.panel;
    s.visuals.selection.bg_fill = p.active;
    s.spacing.item_spacing = vec2(8., 8.);
    s.spacing.button_padding = vec2(12., 7.);
    for w in [
        &mut s.visuals.widgets.inactive,
        &mut s.visuals.widgets.hovered,
        &mut s.visuals.widgets.active,
    ] {
        w.corner_radius = 8.into();
        w.bg_stroke = Stroke::NONE;
    }
    s.visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    s.visuals.widgets.hovered.weak_bg_fill = p.active;
    ctx.set_style(s);
}
pub fn bar(ctx: &Context) -> Frame {
    Frame::new()
        .fill(palette(ctx).panel)
        .inner_margin(Margin::symmetric(16, 10))
}
pub fn primary(ui: &mut Ui, label: &str) -> Response {
    ui.add(
        Button::new(RichText::new(label).color(Color32::WHITE).size(15.))
            .fill(BLUE)
            .min_size(Vec2::new(116., 36.))
            .corner_radius(8),
    )
}
pub fn action(ui: &mut Ui, label: &str, hint: &str, enabled: bool) -> Response {
    let r = ui.add_enabled(enabled, Button::new("").min_size(vec2(36., 34.)));
    let c = r.rect.center();
    let p = ui.painter();
    let color = if enabled {
        palette(ui.ctx()).text
    } else {
        palette(ui.ctx()).muted.gamma_multiply(0.5)
    };
    let stroke = Stroke::new(1.8, color);
    match label {
        "←" | "→" | "↑" => {
            let d = match label {
                "←" => vec2(-7., 0.),
                "→" => vec2(7., 0.),
                _ => vec2(0., -7.),
            };
            p.arrow(c - d, d * 2., stroke);
        }
        _ => {
            p.line_segment([c - vec2(6., 0.), c + vec2(6., 0.)], stroke);
            if label == "+" {
                p.line_segment([c - vec2(0., 6.), c + vec2(0., 6.)], stroke);
            }
        }
    }
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, hint));
    r.on_hover_text(hint)
}
pub fn photo_mark(ui: &Ui, c: Pos2, size: f32) {
    let p = ui.painter();
    let pt = |x, y| c + vec2(x, y) * size;
    p.rect_filled(
        egui::Rect::from_center_size(c, Vec2::splat(size)),
        size * 0.21,
        Color32::from_rgb(66, 169, 252),
    );
    p.circle_filled(pt(0.21, -0.23), size * 0.09, Color32::WHITE);
    for (x, y, col) in [
        (-0.17, -0.16, BLUE),
        (0.16, 0.02, Color32::from_rgb(30, 77, 176)),
    ] {
        p.add(egui::Shape::convex_polygon(
            vec![pt(x - 0.31, 0.36), pt(x, y), pt(x + 0.31, 0.36)],
            col,
            Stroke::NONE,
        ));
    }
}

/// Layered folder glyph for the navigation rail and the file grid.
pub fn folder(ui: &Ui, c: Pos2, w: f32) {
    let p = ui.painter();
    let rect = |x: f32, y: f32, a: f32, b: f32| {
        egui::Rect::from_min_size(c + vec2(x, y) * w, vec2(a, b) * w)
    };
    let amber = Color32::from_rgb(232, 148, 16);
    p.rect_filled(rect(-0.49, -0.38, 0.46, 0.27), w * 0.07, amber);
    p.rect_filled(rect(-0.49, -0.26, 0.98, 0.62), w * 0.08, amber);
    p.rect_filled(rect(-0.43, -0.19, 0.86, 0.35), w * 0.04, Color32::WHITE);
    p.rect_filled(
        rect(-0.5, -0.12, 1., 0.51),
        w * 0.07,
        Color32::from_rgb(255, 196, 56),
    );
}

/// Render verification is compiled only into the VM test binaries.
#[cfg(not(feature = "vm-check"))]
pub fn vm_frame(_: &Context, _: &str, _: bool) -> bool {
    false
}

#[cfg(feature = "vm-check")]
pub fn vm_frame(ctx: &Context, name: &str, ready: bool) -> bool {
    use std::time::Duration;
    if std::env::var("OXIDE_VM_CHECK").as_deref() != Ok("1") {
        return false;
    }
    if matches!(name, "files" | "photos") && ctx.style().visuals.dark_mode {
        let first = ctx.data_mut(|d| {
            !std::mem::replace(
                d.get_temp_mut_or_default::<bool>(egui::Id::new("compact-vm")),
                true,
            )
        });
        if first {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(550., 420.)));
        }
    }
    if let Some(frame) = ctx.input(|i| {
        i.events.iter().find_map(|e| match e {
            egui::Event::Screenshot { image, .. } => Some(image.clone()),
            _ => None,
        })
    }) {
        let bytes: Vec<u8> = frame.pixels.iter().flat_map(|p| p.to_array()).collect();
        let im =
            image::RgbaImage::from_raw(frame.width() as u32, frame.height() as u32, bytes).unwrap();
        let root = std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf();
        im.save(root.join(format!("{name}.png"))).unwrap();
        image::imageops::thumbnail(&im, 520, (520 * im.height() / im.width()).max(1))
            .save(root.join(format!("{name}-small.png")))
            .unwrap();
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        return true;
    }
    if ready && ctx.input(|i| i.time) > 1.5 {
        let sent = ctx.data_mut(|d| {
            let flag = d.get_temp_mut_or_default::<bool>(egui::Id::new("capture-sent"));
            std::mem::replace(flag, true)
        });
        if !sent {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
    }
    ctx.request_repaint_after(Duration::from_millis(60));
    false
}
