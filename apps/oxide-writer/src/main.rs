#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod document;
use document::Document;
use egui::{Context, Key, RichText};
use oxide_ui::*;
use std::path::PathBuf;

#[derive(Default)]
struct Writer {
    doc: Document,
    path: Option<PathBuf>,
    dirty: bool,
    confirm: Option<Action>,
    message: String,
    allow_close: bool,
}
#[derive(Clone, Copy)]
enum Action {
    New,
    Open,
    Exit,
}
impl Writer {
    fn load(&mut self, path: PathBuf) {
        match Document::open(&path) {
            Ok(doc) => {
                self.doc = doc;
                self.path = Some(path);
                self.dirty = false;
                self.message.clear();
            }
            Err(e) => self.message = e,
        }
    }
    fn perform(&mut self, ctx: &Context, a: Action) {
        match a {
            Action::Exit => {
                self.allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close)
            }
            Action::Open => {
                if let Some(file) = rfd::FileDialog::new()
                    .add_filter("Word", &["docx"])
                    .pick_file()
                {
                    self.load(file)
                }
            }
            Action::New => *self = Self::default(),
        }
    }
    fn draw(&mut self, ctx: &Context) {
        let mut action = None;
        if ctx.input(|i| i.viewport().close_requested()) && self.dirty && !self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            action = Some(Action::Exit)
        }
        let mut save = ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::S));
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::O)) {
            action = Some(Action::Open)
        }
        let colors = palette(ctx);
        egui::TopBottomPanel::top("toolbar")
            .frame(bar(ctx))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(28., 28.), egui::Sense::hover());
                    glyph(ui, Glyph::Writer, r.center(), 27.);
                    ui.label(
                        RichText::new("Oxide Writer")
                            .size(18.)
                            .strong()
                            .color(colors.accent),
                    );
                    if ui.button("Nuevo").clicked() {
                        action = Some(Action::New)
                    }
                    if ui.button("Abrir DOCX").clicked() {
                        action = Some(Action::Open)
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        save |= primary(ui, "Guardar copia").clicked();
                        let path = self
                            .path
                            .as_ref()
                            .and_then(|p| p.file_name())
                            .map(|p| p.to_string_lossy())
                            .unwrap_or_else(|| "Sin título".into());
                        ui.add(
                            egui::Label::new(format!(
                                "{}{}",
                                if self.dirty { "• " } else { "" },
                                path
                            ))
                            .truncate(),
                        );
                    });
                });
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Archivo").clicked() {
                        action = Some(Action::Open);
                    }
                    ui.separator();
                    ui.label(RichText::new("Inicio").strong().underline());
                    ui.label("Texto normal");
                    ui.separator();
                    ui.label("Vista");
                    if ui.button("−").on_hover_text("Reducir zoom").clicked() {
                        ctx.set_zoom_factor((ctx.zoom_factor() - 0.1).max(0.7));
                    }
                    if ui
                        .button(format!("{:.0} %", ctx.zoom_factor() * 100.))
                        .clicked()
                    {
                        ctx.set_zoom_factor(1.);
                    }
                    if ui.button("+").on_hover_text("Ampliar zoom").clicked() {
                        ctx.set_zoom_factor((ctx.zoom_factor() + 0.1).min(1.8));
                    }
                });
                if !self.message.is_empty() {
                    ui.horizontal(|ui| {
                        if ui.button("Cerrar aviso").clicked() {
                            self.message.clear()
                        }
                        ui.label(&self.message);
                    });
                }
            });
        egui::TopBottomPanel::bottom("status")
            .frame(bar(ctx))
            .show(ctx, |ui| {
                let words = if self.doc.existing() {
                    self.doc
                        .paragraphs
                        .iter()
                        .map(|t| t.split_whitespace().count())
                        .sum()
                } else {
                    self.doc.text.split_whitespace().count()
                };
                ui.label(
                    RichText::new(format!(
                        "{words} palabras    ·    DOCX    ·    {}",
                        if self.doc.existing() {
                            "Edición por párrafos. Los cambios usan el estilo del primer fragmento."
                        } else {
                            "Documento de texto simple"
                        }
                    ))
                    .color(colors.muted),
                );
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(colors.base).inner_margin(20))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    egui::Frame::new()
                        .fill(colors.card)
                        .stroke(egui::Stroke::new(
                            1.0_f32,
                            colors.muted.gamma_multiply(0.35),
                        ))
                        .inner_margin(46)
                        .corner_radius(1)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.set_min_height(840.);
                            if self.doc.existing() {
                                for (n, text) in self.doc.paragraphs.iter_mut().enumerate() {
                                    ui.push_id(n, |ui| {
                                        self.dirty |= ui
                                            .add(
                                                egui::TextEdit::singleline(text)
                                                    .frame(false)
                                                    .desired_width(f32::INFINITY)
                                                    .font(egui::FontId::proportional(17.)),
                                            )
                                            .changed();
                                    });
                                }
                            } else {
                                self.dirty |= ui
                                    .add(
                                        egui::TextEdit::multiline(&mut self.doc.text)
                                            .hint_text("Escribe aquí…")
                                            .frame(false)
                                            .desired_width(f32::INFINITY)
                                            .font(egui::FontId::proportional(18.))
                                            .desired_rows(25),
                                    )
                                    .changed()
                            }
                        });
                });
            });
        if save && self.confirm.is_none() {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name("Documento - copia.docx")
                .add_filter("Word", &["docx"])
                .save_file()
            {
                match self.doc.save(&path) {
                    Ok(()) => {
                        self.dirty = false;
                        self.message = format!("Copia guardada · {}", path.display())
                    }
                    Err(e) => self.message = e,
                }
            }
        }
        if let Some(a) = action {
            if self.dirty {
                self.confirm = Some(a)
            } else {
                self.perform(ctx, a)
            }
        }
        if let Some(a) = self.confirm {
            let mut discard = false;
            let m = egui::Modal::new("unsaved".into()).show(ctx, |ui| {
                ui.heading("Cambios sin guardar");
                ui.label("Cancela para guardar una copia antes de continuar.");
                ui.horizontal(|ui| {
                    if ui.button("Cancelar").clicked() {
                        self.confirm = None
                    }
                    discard = ui.button("Descartar cambios").clicked()
                });
            });
            if discard {
                self.confirm = None;
                self.perform(ctx, a)
            } else if m.should_close() {
                self.confirm = None
            }
        }
    }
}
impl eframe::App for Writer {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.draw(ctx);
        vm_frame(ctx, "writer", true);
    }
}
fn main() -> eframe::Result {
    let path = std::env::args_os().nth(1).map(PathBuf::from);
    if cfg!(feature = "fixtures") && path.as_ref().is_some_and(|p| p.as_os_str() == "--fixture") {
        let mut doc = Document::default();
        doc.text="Mi primer documento\nOxide Writer abre y guarda archivos DOCX.\nEdita esta línea y guarda una copia.".into();
        doc.save(&PathBuf::from("Ejemplo.docx")).unwrap();
        return Ok(());
    }
    eframe::run_native(
        "Oxide Writer",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_icon(app_icon(Glyph::Writer))
                .with_inner_size([860., 690.])
                .with_min_inner_size([680., 430.]),
            ..Default::default()
        },
        Box::new(|cc| {
            fluent(&cc.egui_ctx);
            let mut w = Writer::default();
            if let Some(path) = path {
                w.load(path)
            }
            Ok(Box::new(w))
        }),
    )
}
