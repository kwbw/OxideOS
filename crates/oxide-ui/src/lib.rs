mod crystal;
pub use crystal::Glyph;
pub fn app_icon(g: Glyph) -> egui::IconData {
    egui::IconData {
        rgba: g.rgba(64),
        width: 64,
        height: 64,
    }
}
pub fn glyph(ui: &Ui, g: Glyph, c: Pos2, w: f32) {
    let key = egui::Id::new(("crystal-icon", g));
    let tex = ui
        .ctx()
        .data(|d| d.get_temp::<egui::TextureHandle>(key))
        .unwrap_or_else(|| {
            let image = egui::ColorImage::from_rgba_unmultiplied([96, 96], &g.rgba(96));
            let handle =
                ui.ctx()
                    .load_texture(format!("{g:?}"), image, egui::TextureOptions::LINEAR);
            ui.ctx().data_mut(|d| d.insert_temp(key, handle.clone()));
            handle
        });
    ui.painter().image(
        tex.id(),
        egui::Rect::from_center_size(c, Vec2::splat(w)),
        egui::Rect::from_min_max(egui::pos2(0., 0.), egui::pos2(1., 1.)),
        Color32::WHITE,
    );
}
mod appearance;
pub use appearance::{Preferences, palette};
use egui::{
    Button, Color32, Context, Frame, Margin, Pos2, Response, RichText, Stroke, Ui, Vec2, vec2,
};
pub const BLUE: Color32 = Color32::from_rgb(0, 112, 120);
pub const INK: Color32 = Color32::from_rgb(14, 43, 51);
pub const MUTED: Color32 = Color32::from_rgb(59, 92, 101);
pub const SURFACE: Color32 = Color32::from_rgb(239, 250, 249);
pub const CANVAS: Color32 = Color32::from_rgb(213, 240, 240);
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
    let stroke = Stroke::new(1.8_f32, color);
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
    glyph(ui, Glyph::Photos, c, size);
}
pub fn folder(ui: &Ui, c: Pos2, w: f32) {
    glyph(ui, Glyph::Files, c, w);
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
