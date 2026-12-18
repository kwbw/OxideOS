#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod export;
use egui::{Context, Key, RichText, TextureHandle, Vec2, vec2};
use oxide_ui::*;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::mpsc,
};

const TYPES: &[&str] = &["jpg", "jpeg", "webp", "png", "gif", "bmp"];
fn supported(p: &Path) -> bool {
    p.extension()
        .and_then(|s| s.to_str())
        .is_some_and(|e| TYPES.iter().any(|t| e.eq_ignore_ascii_case(t)))
}
fn neighbors(path: &Path) -> Vec<PathBuf> {
    let mut files: Vec<_> = path
        .parent()
        .and_then(|dir| fs::read_dir(dir).ok())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|f| f.file_type().is_ok_and(|t| t.is_file()) && supported(&f.path()))
        .map(|f| f.path())
        .collect();
    if !files.iter().any(|f| f == path) {
        files.push(path.into())
    }
    files.sort_by_cached_key(|p| {
        p.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
    });
    files
}
fn decode(
    data: impl std::io::BufRead + std::io::Seek,
) -> Result<(egui::ColorImage, image::RgbaImage), String> {
    let mut reader = image::ImageReader::new(data)
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    limits.max_alloc = Some(192 * 1024 * 1024);
    reader.limits(limits);
    use image::ImageDecoder;
    let mut decoder = reader.into_decoder().map_err(|e| e.to_string())?;
    let (w, h) = decoder.dimensions();
    if u64::from(w) * u64::from(h) > 32_000_000 {
        return Err("La imagen supera los 32 megapíxeles.".into());
    }
    let orientation = decoder.orientation().ok();
    let mut img = image::DynamicImage::from_decoder(decoder).map_err(|e| e.to_string())?;
    if let Some(o) = orientation {
        img.apply_orientation(o)
    }
    let rgba = img.into_rgba8();
    Ok((
        egui::ColorImage::from_rgba_unmultiplied(
            [rgba.width() as usize, rgba.height() as usize],
            &rgba,
        ),
        rgba,
    ))
}
type Loaded = (
    Result<(egui::ColorImage, image::RgbaImage), String>,
    Vec<PathBuf>,
);
#[derive(Default)]
struct Photos {
    path: PathBuf,
    files: Vec<PathBuf>,
    index: usize,
    pending: Option<mpsc::Receiver<Loaded>>,
    pic: Option<TextureHandle>,
    error: String,
    zoom: Option<f32>,
    pan: Vec2,
    turns: u8,
    fullscreen: bool,
    export: export::Export,
}
fn turned(current: u8, counterclockwise: bool) -> u8 {
    (current + if counterclockwise { 3 } else { 1 }) % 4
}
fn oriented(size: Vec2, turns: u8) -> Vec2 {
    if turns % 2 == 1 {
        vec2(size.y, size.x)
    } else {
        size
    }
}
fn anchor(pan: Vec2, point: Vec2, ratio: f32) -> Vec2 {
    point - (point - pan) * ratio
}
fn fit(view: Vec2, size: Vec2) -> f32 {
    (view.x / size.x).min(view.y / size.y).min(1.).max(0.0001)
}
impl Photos {
    fn open(&mut self, ctx: &Context, path: PathBuf) {
        if self.pending.is_some() {
            return;
        }
        let path = std::path::absolute(&path).unwrap_or(path);
        self.path = path.clone();
        self.turns = 0;
        self.pic = None;
        self.export.source = None;
        self.error.clear();
        self.zoom = None;
        self.pan = Vec2::ZERO;
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        let ctx = ctx.clone();
        let existing = if self.files.contains(&path) {
            Some(std::mem::take(&mut self.files))
        } else {
            None
        };
        std::thread::spawn(move || {
            let result = fs::File::open(&path)
                .map_err(|e| e.to_string())
                .and_then(|f| decode(std::io::BufReader::new(f)));
            let _ = tx.send((result, existing.unwrap_or_else(|| neighbors(&path))));
            ctx.request_repaint();
        });
    }
    fn step(&mut self, ctx: &Context, d: isize) {
        if self.files.len() > 1 && self.pending.is_none() {
            let i = (self.index as isize + d).rem_euclid(self.files.len() as isize) as usize;
            self.open(ctx, self.files[i].clone());
        }
    }
    fn poll(&mut self, ctx: &Context) {
        let Some(rx) = &self.pending else { return };
        let (result, files) = match rx.try_recv() {
            Ok(v) => v,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(_) => (Err("Carga interrumpida".into()), vec![]),
        };
        self.pending = None;
        self.files = files;
        self.index = self.files.iter().position(|p| p == &self.path).unwrap_or(0);
        match result {
            Ok((img, rgba))
                if img
                    .size
                    .iter()
                    .all(|&v| v <= ctx.input(|i| i.max_texture_side)) =>
            {
                self.export.source = Some(std::sync::Arc::new(rgba));
                self.pic = Some(ctx.load_texture("foto", img, egui::TextureOptions::LINEAR))
            }
            Ok(_) => self.error = "Dimensiones superiores al límite gráfico".into(),
            Err(e) => self.error = e,
        }
    }
}
impl eframe::App for Photos {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.draw(ctx);
        vm_frame(ctx, "photos", self.pic.is_some());
    }
}
impl Photos {
    fn draw(&mut self, ctx: &Context) {
        self.poll(ctx);
        let toggle = ctx
            .input(|i| i.key_pressed(Key::F11) || (self.fullscreen && i.key_pressed(Key::Escape)));
        if toggle {
            self.fullscreen = !self.fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        }
        if ctx.input(|i| i.key_pressed(Key::F5))
            && !self.path.as_os_str().is_empty()
            && self.pending.is_none()
        {
            self.files.clear();
            self.open(ctx, self.path.clone());
        }
        let idle = self.pending.is_none();
        let mut pick = idle && ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::O));
        if let Some(path) = ctx.input(|i| i.raw.dropped_files.iter().find_map(|f| f.path.clone())) {
            self.open(ctx, path)
        }
        if ctx.input(|i| i.key_pressed(Key::ArrowRight)) {
            self.step(ctx, 1)
        }
        if ctx.input(|i| i.key_pressed(Key::ArrowLeft)) {
            self.step(ctx, -1)
        }
        egui::TopBottomPanel::top("header")
            .frame(bar(ctx))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(28.), egui::Sense::hover());
                    photo_mark(ui, r.center(), 26.);
                    let compact = ui.available_width() < 575.;
                    if !compact {
                        ui.label(RichText::new("Fotos").strong().size(16.));
                    }
                    ui.separator();
                    if ui
                        .button(if self.fullscreen {
                            "Salir"
                        } else if compact {
                            "F11"
                        } else {
                            "Pantalla completa"
                        })
                        .on_hover_text("F11")
                        .clicked()
                    {
                        self.fullscreen = !self.fullscreen;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_enabled_ui(idle, |ui| {
                            pick |= primary(ui, "Abrir imagen")
                                .on_hover_text("Ctrl + O")
                                .clicked()
                        });
                        ui.add(
                            egui::Label::new(
                                RichText::new(
                                    self.path.file_name().unwrap_or_default().to_string_lossy(),
                                )
                                .color(palette(ctx).muted),
                            )
                            .truncate(),
                        );
                    });
                });
            });
        self.export.status(ctx);
        let mut factor = ctx.input(|i| {
            if i.key_pressed(Key::Plus) || i.key_pressed(Key::Equals) {
                1.25
            } else if i.key_pressed(Key::Minus) {
                0.8
            } else {
                1.
            }
        });
        if ctx.input(|i| i.key_pressed(Key::Num1)) {
            self.zoom = Some(1.);
            self.pan = Vec2::ZERO;
        }
        let mut backwards = ctx.input(|i| i.modifiers.shift);
        let mut reset = ctx.input(|i| i.key_pressed(Key::Num0));
        let mut rotate = ctx.input(|i| i.key_pressed(Key::R));
        if let Some(pic) = &self.pic {
            let size = oriented(pic.size_vec2(), self.turns);
            let mut step = 0;
            egui::TopBottomPanel::bottom("tools")
                .frame(bar(ctx))
                .show(ctx, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if ui.max_rect().width() < 630. {
                            ui.spacing_mut().item_spacing.x = 4.;
                            ui.spacing_mut().button_padding.x = 7.;
                        }
                        if action(ui, "←", "Anterior", self.files.len() > 1).clicked() {
                            step = -1
                        }
                        ui.label(format!("{} / {}", self.index + 1, self.files.len()));
                        if action(ui, "→", "Siguiente", self.files.len() > 1).clicked() {
                            step = 1
                        }
                        ui.separator();
                        if action(ui, "−", "Alejar", true).clicked() {
                            factor = 0.8
                        }
                        if ui
                            .button(
                                self.zoom
                                    .map_or("Auto".into(), |z| format!("{:.1} %", z * 100.)),
                            )
                            .on_hover_text("Tamaño original")
                            .clicked()
                        {
                            self.zoom = Some(1.);
                            self.pan = Vec2::ZERO
                        }
                        if action(ui, "+", "Acercar", true).clicked() {
                            factor = 1.25
                        }
                        reset |= ui.button("Ajustar").clicked();
                        for left in [true, false] {
                            let hint = if left {
                                "Mayús + R · Girar a la izquierda"
                            } else {
                                "R · Girar a la derecha"
                            };
                            let r = ui.add(egui::Button::new("").min_size(vec2(32., 32.)));
                            let c = r.rect.center();
                            let sign = if left { -1. } else { 1. };
                            let stroke = egui::Stroke::new(1.8, palette(ctx).text);
                            let points = (0..=24)
                                .map(|n| {
                                    let a = 0.45 + n as f32 * 0.213;
                                    c + vec2(sign * a.cos(), a.sin()) * 8.
                                })
                                .collect();
                            ui.painter().add(egui::Shape::line(points, stroke));
                            let end = c + vec2(sign * 6., -5.);
                            ui.painter().line_segment([end, end - vec2(0., 5.)], stroke);
                            ui.painter()
                                .line_segment([end, end - vec2(sign * 5., 0.)], stroke);
                            r.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::WidgetType::Button, true, hint)
                            });
                            if r.on_hover_text(hint).clicked() {
                                rotate = true;
                                backwards = left;
                            }
                        }
                        if ui
                            .button("Guardar PNG")
                            .on_hover_text("Exportar copia con giro · Ctrl + S")
                            .clicked()
                            || ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::S))
                        {
                            self.export.start(ctx, &self.path, self.turns);
                        }
                        if ui.max_rect().width() >= 770. {
                            ui.label(
                                RichText::new(format!("{} × {} px", size.x, size.y))
                                    .color(palette(ctx).muted),
                            );
                        }
                    });
                });
            if rotate {
                self.turns = turned(self.turns, backwards);
                self.pan = Vec2::ZERO;
                self.zoom = None;
            }
            if step != 0 {
                self.step(ctx, step)
            }
        }
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(if ctx.style().visuals.dark_mode {
                        egui::Color32::from_rgb(17, 17, 17)
                    } else {
                        egui::Color32::from_gray(241)
                    })
                    .inner_margin(12),
            )
            .show(ctx, |ui| {
                let view = ui.max_rect();
                if let Some(pic) = &self.pic {
                    let resp = ui.allocate_rect(view, egui::Sense::click_and_drag());
                    let size = oriented(pic.size_vec2(), self.turns);
                    if resp.hovered() {
                        factor *=
                            ui.input(|i| (i.raw_scroll_delta.y * 0.003).exp() * i.zoom_delta())
                    }
                    let base = fit(view.size(), size);
                    if factor != 1. {
                        let old = self.zoom.unwrap_or(base);
                        let new = (old * factor).clamp(base.min(0.1), 16.);
                        let point = resp.hover_pos().unwrap_or(view.center()) - view.center();
                        self.pan = anchor(self.pan, point, new / old);
                        self.zoom = Some(new);
                    }
                    if reset || resp.double_clicked() {
                        self.zoom = None;
                        self.pan = Vec2::ZERO
                    }
                    let scaled = size * self.zoom.unwrap_or(base);
                    let limit = ((scaled - view.size()) * 0.5).max(Vec2::ZERO);
                    self.pan = (self.pan + resp.drag_delta()).clamp(-limit, limit);
                    let dest = egui::Rect::from_center_size(
                        view.center() + self.pan,
                        pic.size_vec2() * self.zoom.unwrap_or(base),
                    );
                    let image = egui::Image::new(pic);
                    let image = if self.turns == 0 {
                        image.corner_radius(0)
                    } else {
                        image.rotate(
                            self.turns as f32 * std::f32::consts::FRAC_PI_2,
                            Vec2::splat(0.5),
                        )
                    };
                    image.paint_at(ui, dest);
                } else {
                    let card = egui::Rect::from_center_size(view.center(), vec2(440., 254.));
                    ui.painter().rect_filled(card, 20, palette(ctx).card);
                    ui.scope_builder(egui::UiBuilder::new().max_rect(card.shrink(20.)), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(8.);
                            if self.pending.is_some() {
                                ui.spinner();
                                ui.label("Abriendo imagen…");
                                return;
                            }
                            let (r, _) =
                                ui.allocate_exact_size(Vec2::splat(56.), egui::Sense::hover());
                            photo_mark(ui, r.center(), 54.);
                            ui.label(
                                RichText::new(if self.error.is_empty() {
                                    "Arrastra una imagen aquí"
                                } else {
                                    "No se pudo abrir la imagen"
                                })
                                .strong()
                                .size(22.),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(if self.error.is_empty() {
                                        "JPEG   ·   PNG   ·   WebP   ·   GIF   ·   BMP"
                                    } else {
                                        &self.error
                                    })
                                    .color(palette(ctx).muted),
                                )
                                .truncate(),
                            )
                            .on_hover_text(&self.error);
                            ui.add_space(8.);
                            pick |= primary(ui, "Elegir archivo").clicked();
                        });
                    });
                }
            });
        if pick && self.pending.is_none() {
            if let Some(p) = rfd::FileDialog::new()
                .add_filter("Imágenes", TYPES)
                .pick_file()
            {
                self.open(ctx, p)
            }
        }
    }
}
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(app_icon(Glyph::Photos))
            .with_inner_size([1040., 720.])
            .with_min_inner_size([620., 430.]),
        ..Default::default()
    };
    eframe::run_native(
        "Oxide Photos",
        options,
        Box::new(|cc| {
            fluent(&cc.egui_ctx);
            let mut app = Photos::default();
            if let Some(p) = std::env::args_os().nth(1) {
                app.open(&cc.egui_ctx, p.into())
            }
            Ok(Box::new(app))
        }),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rotation_and_zoom() {
        assert_eq!(turned(0, true), 3);
        for n in 0..4 {
            assert_eq!(turned(turned(n, true), false), n);
        }
        let size = vec2(800., 600.);
        assert_eq!(oriented(size, 1), vec2(600., 800.));
        assert_eq!(oriented(size, 2), size);
        let point = vec2(20., 30.);
        let pan = vec2(6., 4.);
        assert_eq!(anchor(anchor(pan, point, 2.), point, 0.5), pan);
    }
    #[test]
    fn extensions() {
        assert!(supported(Path::new("Foto.JpEg")));
        assert!(!supported(Path::new("foto.png.exe")))
    }
    #[test]
    fn scaling() {
        assert_eq!(fit(vec2(800., 600.), vec2(400., 1200.)), 0.5);
        assert_eq!(fit(Vec2::splat(500.), Vec2::splat(100.)), 1.)
    }
    #[test]
    fn rejects_invalid() {
        assert!(decode(std::io::Cursor::new(b"no image")).is_err())
    }
    #[test]
    fn png_roundtrip() {
        let mut out = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgba8(7, 3)
            .write_to(&mut out, image::ImageFormat::Png)
            .unwrap();
        out.set_position(0);
        assert_eq!(decode(out).unwrap().0.size, [7, 3])
    }
    #[test]
    fn draw_and_navigate_without_native_window() {
        let ctx = Context::default();
        fluent(&ctx);
        let mut app = Photos::default();
        let frame = |app: &mut Photos| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(620., 430.),
                )),
                ..Default::default()
            };
            let output = ctx.run(input, |ctx| app.draw(ctx));
            assert!(!output.shapes.is_empty());
        };
        frame(&mut app);
        let dir = std::env::temp_dir().join(format!("oxide-photos-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        for name in ["B.png", "Árbol.png"] {
            image::DynamicImage::new_rgb8(12, 8)
                .save(dir.join(name))
                .unwrap();
        }
        let wait = |app: &mut Photos| {
            let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
            while app.pending.is_some() {
                assert!(std::time::Instant::now() < until);
                std::thread::sleep(std::time::Duration::from_millis(10));
                frame(app);
            }
            assert_eq!(app.pic.as_ref().unwrap().size(), [12, 8]);
        };
        app.open(&ctx, dir.join("B.png"));
        wait(&mut app);
        assert_eq!(app.files.len(), 2);
        app.step(&ctx, -1);
        wait(&mut app);
        assert!(app.path.ends_with("Árbol.png"));
        app.step(&ctx, 1);
        wait(&mut app);
        assert!(app.path.ends_with("B.png"));
        for name in ["B.png", "Árbol.png"] {
            fs::remove_file(dir.join(name)).unwrap();
        }
        fs::remove_dir(dir).unwrap();
    }
}
