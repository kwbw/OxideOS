#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod ops;
mod search;
mod tabs;
mod thumbs;
use egui::{Context, Key, RichText, vec2};
use oxide_ui::*;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    sync::mpsc,
};

struct Entry {
    path: PathBuf,
    name: String,
    key: String,
    dir: bool,
    photo: bool,
    bytes: u64,
}
fn photo(path: &Path) -> bool {
    matches!(
        path.extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase()
            .as_str(),
        "jpg" | "jpeg" | "png" | "webp" | "gif" | "bmp"
    )
}
fn scan(path: &Path) -> io::Result<(Vec<Entry>, usize)> {
    let mut entries = Vec::new();
    let mut skipped = 0;
    for item in fs::read_dir(path)? {
        let Ok(file) = item else {
            skipped += 1;
            continue;
        };
        let Ok(meta) = file.metadata() else {
            skipped += 1;
            continue;
        };
        let path = file.path();
        let name = file.file_name().to_string_lossy().into_owned();
        entries.push(Entry {
            key: name.to_lowercase(),
            name,
            dir: meta.is_dir(),
            photo: meta.is_file() && photo(&path),
            path,
            bytes: meta.len(),
        });
    }
    entries.sort_by(|a, b| b.dir.cmp(&a.dir).then(a.key.cmp(&b.key)));
    Ok((entries, skipped))
}
fn home() -> PathBuf {
    env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .or_else(|| env::home_dir())
        .unwrap_or_default()
}
#[derive(Clone, Copy)]
enum Visit {
    New,
    Back,
    Forward,
    Refresh,
}
#[derive(Default)]
struct History {
    here: PathBuf,
    back: Vec<PathBuf>,
    next: Vec<PathBuf>,
}
impl History {
    fn accept(&mut self, path: PathBuf, visit: Visit) {
        if self.here == path {
            return;
        }
        let old = std::mem::replace(&mut self.here, path);
        if old.as_os_str().is_empty() {
            return;
        }
        match visit {
            Visit::Back => {
                self.back.pop();
                self.next.push(old);
            }
            Visit::Forward => {
                self.next.pop();
                self.back.push(old);
            }
            Visit::New => {
                self.next.clear();
                self.back.push(old);
            }
            Visit::Refresh => {}
        }
    }
}
type Scan = io::Result<(Vec<Entry>, usize)>;
struct Pending {
    path: PathBuf,
    visit: Visit,
    rx: mpsc::Receiver<Scan>,
}
#[derive(Default)]
struct Files {
    hist: History,
    items: Vec<Entry>,
    pending: Option<Pending>,
    address: String,
    search: String,
    selected: Option<usize>,
    error: String,
    skipped: usize,
    details: bool,
    reverse: bool,
    reset_scroll: bool,
    id: u64,
    previews: thumbs::Cache,
    recursive: Option<search::Search>,
    locate: Option<PathBuf>,
    draft: Option<ops::Request>,
}
impl Files {
    fn go(&mut self, ctx: &Context, path: PathBuf, visit: Visit) {
        if self.pending.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.error.clear();
        self.pending = Some(Pending {
            path: path.clone(),
            visit,
            rx,
        });
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(scan(&path));
            ctx.request_repaint();
        });
    }
    fn poll(&mut self) {
        let Some(job) = self.pending.as_ref() else {
            return;
        };
        let result = match job.rx.try_recv() {
            Ok(v) => v,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(_) => Err(io::Error::other("Lectura interrumpida")),
        };
        match result {
            Ok((files, skipped)) => {
                self.hist.accept(job.path.clone(), job.visit);
                self.address = self.hist.here.display().to_string();
                self.previews = thumbs::Cache::default();
                self.items = files;
                self.skipped = skipped;
                if !matches!(job.visit, Visit::Refresh) {
                    self.search.clear()
                }
                self.selected = None;
                if let Some(path) = self.locate.take() {
                    self.selected = self.items.iter().position(|e| e.path == path);
                    self.search = path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    if self.selected.is_none() {
                        self.error = "El resultado ya no está disponible".into();
                    }
                }
                self.reset_scroll = true;
            }
            Err(e) => self.error = format!("No se pudo abrir {} · {e}", job.path.display()),
        }
        self.pending = None;
        self.locate = None;
    }
    fn visible(&self) -> Vec<usize> {
        let q = self.search.trim().to_lowercase();
        let mut ids: Vec<_> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, e)| e.key.contains(&q))
            .map(|(i, _)| i)
            .collect();
        if self.reverse {
            let split = ids.partition_point(|&i| self.items[i].dir);
            ids[..split].reverse();
            ids[split..].reverse();
        }
        ids
    }
    fn open(&mut self, ctx: &Context, i: usize) {
        let e = &self.items[i];
        if e.dir {
            self.go(ctx, e.path.clone(), Visit::New);
            return;
        }
        let docx = e.key.ends_with(".docx");
        if e.photo || docx {
            let bin = if docx {
                "oxide-writer.exe"
            } else {
                "oxide-photos.exe"
            };
            let result = env::current_exe().and_then(|exe| {
                std::process::Command::new(exe.with_file_name(bin))
                    .arg(&e.path)
                    .spawn()
            });
            if let Err(err) = result {
                self.error = format!("Coloca {bin} junto a Oxide Files. {err}")
            }
        } else {
            self.error =
                "Esta versión abre carpetas, imágenes y DOCX. Puedes copiar la ruta del archivo."
                    .into()
        }
    }
    fn draw(&mut self, ctx: &Context) {
        self.poll();
        self.previews.poll(ctx);
        let busy = self.pending.is_some();
        let mut open = None;
        let mut visit = None;
        if !busy && self.draft.is_none() && self.recursive.is_none() {
            if ctx.input(|i| i.modifiers.alt && i.key_pressed(Key::ArrowLeft)) {
                visit = self.hist.back.last().cloned().map(|p| (p, Visit::Back));
            } else if ctx.input(|i| i.modifiers.alt && i.key_pressed(Key::ArrowRight)) {
                visit = self.hist.next.last().cloned().map(|p| (p, Visit::Forward));
            } else if ctx.input(|i| i.modifiers.alt && i.key_pressed(Key::ArrowUp)) {
                visit = self.hist.here.parent().map(|p| (p.to_owned(), Visit::New));
            } else if !ctx.wants_keyboard_input() && ctx.input(|i| i.key_pressed(Key::Enter)) {
                open = self.selected;
            }
        }

        let mut refresh = ctx.input(|i| i.key_pressed(Key::F5));
        egui::TopBottomPanel::top("nav")
            .frame(bar(ctx))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(30., 32.), egui::Sense::hover());
                    glyph(ui, Glyph::Files, r.center(), 25.);
                    if ui.available_width() > 525. {
                        ui.label(RichText::new("Oxide Files").size(17.).strong());
                    }
                    ui.separator();
                    if action(ui, "←", "Atrás", !busy && !self.hist.back.is_empty()).clicked() {
                        visit = self.hist.back.last().cloned().map(|p| (p, Visit::Back))
                    }
                    if action(ui, "→", "Adelante", !busy && !self.hist.next.is_empty()).clicked()
                    {
                        visit = self.hist.next.last().cloned().map(|p| (p, Visit::Forward))
                    }
                    if action(ui, "↑", "Subir", !busy && self.hist.here.parent().is_some())
                        .clicked()
                    {
                        visit = self.hist.here.parent().map(|p| (p.to_owned(), Visit::New))
                    }
                    refresh |= ui
                        .button(if ui.available_width() < 245. {
                            "F5"
                        } else {
                            "Actualizar"
                        })
                        .on_hover_text("Actualizar · F5")
                        .clicked();
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add_enabled_ui(!busy, |ui| primary(ui, "Elegir carpeta"))
                            .inner
                            .clicked()
                        {
                            if let Some(p) = rfd::FileDialog::new().pick_folder() {
                                visit = Some((p, Visit::New))
                            }
                        }
                    });
                });
                ui.horizontal(|ui| {
                    let search_width = (ui.available_width() * 0.3).clamp(108., 208.);
                    let field = ui.add_sized(
                        [(ui.available_width() - search_width - 139.).max(96.), 32.],
                        egui::TextEdit::singleline(&mut self.address).hint_text("Ruta de carpeta"),
                    );
                    if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::L)) {
                        field.request_focus()
                    }
                    if field.lost_focus()
                        && ctx.input(|i| i.key_pressed(Key::Enter))
                        && !self.address.trim().is_empty()
                    {
                        let path = self.hist.here.join(self.address.trim().trim_matches('"'));
                        visit = Some((path, Visit::New));
                    }
                    let search_id = ui.make_persistent_id("filter");
                    let clear = ui.memory(|m| m.has_focus(search_id))
                        && ctx.input(|i| i.key_pressed(Key::Escape));
                    let search = ui.add_sized(
                        [search_width, 32.],
                        egui::TextEdit::singleline(&mut self.search)
                            .id(search_id)
                            .hint_text("Buscar · Ctrl + F"),
                    );
                    if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::F)) {
                        search.request_focus();
                    }

                    if clear {
                        self.search.clear();
                    }
                    if search.changed() || clear {
                        self.selected = None;
                        self.reset_scroll = true;
                    }
                    if ui
                        .add_enabled(
                            !busy
                                && !self.search.trim().is_empty()
                                && !self.hist.here.as_os_str().is_empty(),
                            egui::Button::new("Subcarpetas"),
                        )
                        .on_hover_text("Incluir subcarpetas")
                        .clicked()
                    {
                        self.recursive =
                            Some(search::Search::new(ctx, &self.hist.here, &self.search));
                    }
                });
            });
        if refresh && !self.hist.here.as_os_str().is_empty() {
            visit = Some((self.hist.here.clone(), Visit::Refresh))
        }
        let visible = self.visible();
        egui::TopBottomPanel::bottom("status")
            .frame(bar(ctx))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if busy {
                        ui.spinner();
                        ui.label("Leyendo carpeta…");
                    } else {
                        ui.label(format!(
                            "{} de {} elementos",
                            visible.len(),
                            self.items.len()
                        ));
                    }
                    if self.skipped > 0 {
                        ui.label(format!("{} omitidos", self.skipped));
                    }
                    if let Some(i) = self.selected {
                        let e = &self.items[i];
                        ui.separator();
                        if ui.button("Copiar ruta").clicked() {
                            ctx.copy_text(e.path.display().to_string())
                        }
                        if e.dir || e.photo || e.key.ends_with(".docx") {
                            if ui
                                .button(if e.dir {
                                    "Abrir"
                                } else if e.photo {
                                    "Ver en Photos"
                                } else {
                                    "Abrir en Writer"
                                })
                                .clicked()
                            {
                                open = Some(i)
                            }
                        }
                        ui.add(egui::Label::new(&e.name).truncate());
                    }
                });
            });
        if ctx.available_rect().width() >= 710. {
            egui::SidePanel::left("rail")
                .resizable(false)
                .exact_width(165.)
                .frame(egui::Frame::new().fill(palette(ctx).panel).inner_margin(12))
                .show(ctx, |ui| {
                    ui.add_space(8.);
                    ui.label(
                        RichText::new("Acceso rápido")
                            .strong()
                            .color(palette(ctx).muted),
                    );
                    ui.add_space(6.);
                    for (label, sub) in [
                        ("Inicio", ""),
                        ("Escritorio", "Desktop"),
                        ("Documentos", "Documents"),
                        ("Imágenes", "Pictures"),
                        ("Descargas", "Downloads"),
                        ("Música", "Music"),
                        ("Vídeos", "Videos"),
                    ] {
                        let path = home().join(sub);
                        let b = egui::Button::new("").selected(path == self.hist.here);
                        let response = ui.add_sized([140., 33.], b);
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label)
                        });
                        ui.painter().text(
                            response.rect.left_center() + vec2(29., 0.),
                            egui::Align2::LEFT_CENTER,
                            label,
                            egui::FontId::proportional(14.),
                            palette(ctx).text,
                        );
                        glyph(
                            ui,
                            if sub == "Pictures" {
                                Glyph::Photos
                            } else {
                                Glyph::Files
                            },
                            response.rect.left_center() + vec2(13., 0.),
                            19.,
                        );
                        if response.on_hover_text(path.display().to_string()).clicked() {
                            visit = Some((path, Visit::New))
                        }
                    }
                });
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(palette(ctx).card).inner_margin(16))
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(if self.reverse {
                            "Orden Z–A"
                        } else {
                            "Orden A–Z"
                        })
                        .clicked()
                    {
                        self.reverse = !self.reverse;
                        self.reset_scroll = true;
                        ctx.request_repaint()
                    }
                    if !busy && !self.hist.here.as_os_str().is_empty() {
                        self.draft = ops::toolbar(
                            ui,
                            &self.hist.here,
                            self.selected.map(|i| self.items[i].path.as_path()),
                        );
                    }
                    if ui.selectable_label(!self.details, "Iconos").clicked() {
                        self.details = false
                    }
                    if ui.selectable_label(self.details, "Lista").clicked() {
                        self.details = true
                    }
                });
                if !self.error.is_empty() {
                    ui.horizontal(|ui| {
                        if ui.button("Cerrar").clicked() {
                            self.error.clear();
                            self.address = self.hist.here.display().to_string()
                        }
                        ui.colored_label(palette(ctx).danger, &self.error);
                    });
                }
                ui.separator();
                if visible.is_empty() && !busy && self.error.is_empty() {
                    ui.label(if self.search.is_empty() {
                        "Carpeta vacía"
                    } else {
                        "Sin resultados"
                    });
                }
                let width = ui.available_width() - 18.;
                let cols = if self.details {
                    1
                } else {
                    ((width / 144.) as usize).max(1)
                };
                let w = width / cols as f32 - 8.;
                let h = if self.details { 38. } else { 109. };
                let mut scroll = egui::ScrollArea::vertical().id_salt(self.id);
                if std::mem::take(&mut self.reset_scroll) {
                    scroll = scroll.vertical_scroll_offset(0.);
                }
                scroll.show_rows(ui, h, visible.len().div_ceil(cols), |ui, rows| {
                    for row in rows {
                        ui.horizontal(|ui| {
                            for &i in visible.iter().skip(row * cols).take(cols) {
                                let e = &self.items[i];
                                let (r, response) =
                                    ui.allocate_exact_size(vec2(w, h), egui::Sense::click());
                                if response.clicked() {
                                    self.selected = Some(i);
                                    self.error.clear()
                                }
                                if response.double_clicked() {
                                    open = Some(i)
                                }
                                if self.selected == Some(i) || response.hovered() {
                                    ui.painter().rect_filled(
                                        r,
                                        9,
                                        if self.selected == Some(i) {
                                            palette(ctx).active
                                        } else {
                                            palette(ctx).panel
                                        },
                                    );
                                }
                                response.on_hover_text(e.path.display().to_string());
                                let (c, size) = if self.details {
                                    (r.left_center() + vec2(21., 0.), 24.)
                                } else {
                                    (r.center_top() + vec2(0., 37.), 54.)
                                };
                                if e.dir {
                                    folder(ui, c, size)
                                } else if e.photo {
                                    self.previews.paint(ui, &e.path, c, size)
                                } else {
                                    let p = ui.painter();
                                    p.rect_filled(
                                        egui::Rect::from_center_size(
                                            c,
                                            vec2(size * 0.76, size * 0.94),
                                        ),
                                        5,
                                        palette(ctx).base,
                                    );
                                    for k in -1..=1 {
                                        let a = c + vec2(-size * 0.2, k as f32 * size * 0.16);
                                        p.line_segment(
                                            [a, a + vec2(size * 0.4, 0.)],
                                            (1.5, palette(ctx).accent),
                                        );
                                    }
                                }
                                let label = if self.details {
                                    if !e.dir {
                                        ui.painter().text(
                                            r.right_center() - vec2(10., 0.),
                                            egui::Align2::RIGHT_CENTER,
                                            format!("{} B", e.bytes),
                                            egui::FontId::proportional(12.),
                                            palette(ctx).muted,
                                        );
                                    }
                                    egui::Rect::from_min_max(
                                        r.min + vec2(44., 0.),
                                        r.max - vec2(130., 0.),
                                    )
                                } else {
                                    egui::Rect::from_min_max(
                                        r.min + vec2(6., 68.),
                                        r.max - vec2(6., 0.),
                                    )
                                };
                                let layout = if self.details {
                                    egui::Layout::left_to_right(egui::Align::Center)
                                } else {
                                    egui::Layout::centered_and_justified(
                                        egui::Direction::LeftToRight,
                                    )
                                };
                                ui.scope_builder(
                                    egui::UiBuilder::new().max_rect(label).layout(layout),
                                    |ui| {
                                        ui.add(
                                            egui::Label::new(&e.name)
                                                .truncate()
                                                .sense(egui::Sense::hover()),
                                        );
                                    },
                                );
                            }
                        });
                    }
                });
            });
        if let Some(search) = &mut self.recursive {
            if let Some(target) = search.show(ctx) {
                if let Some(parent) = target.parent() {
                    visit = Some((parent.to_owned(), Visit::New));
                    self.locate = Some(target);
                }
            }
            if search.closed {
                self.recursive = None;
            }
        }
        if !busy {
            if let Some((p, v)) = visit {
                self.go(ctx, p, v)
            } else if let Some(i) = open {
                self.open(ctx, i)
            }
        }
    }
}
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(app_icon(Glyph::Files))
            .with_inner_size([1060., 700.])
            .with_min_inner_size([740., 510.]),
        ..Default::default()
    };
    eframe::run_native(
        "Oxide Files",
        options,
        Box::new(|cc| {
            fluent(&cc.egui_ctx);
            let mut app = Files::default();
            let path = env::args_os()
                .nth(1)
                .map(PathBuf::from)
                .unwrap_or_else(home);
            app.go(
                &cc.egui_ctx,
                std::path::absolute(&path).unwrap_or(path),
                Visit::New,
            );
            Ok(Box::new(tabs::Browser::new(app)))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn history_branches() {
        let mut h = History::default();
        for p in ["A", "B"] {
            h.accept(p.into(), Visit::New)
        }
        h.accept("A".into(), Visit::Back);
        assert_eq!(h.next.last().unwrap(), Path::new("B"));
        h.accept("B".into(), Visit::Forward);
        h.accept("A".into(), Visit::Back);
        h.accept("C".into(), Visit::New);
        assert!(h.next.is_empty());
        assert_eq!(h.back.len(), 1);
    }
    #[test]
    fn image_extensions() {
        assert!(photo(Path::new("paisaje.JPEG")));
        assert!(!photo(Path::new("foto.jpg.exe")))
    }
    #[test]
    fn browse_filter_render_and_recover() {
        let dir = env::temp_dir().join(format!("oxide-files-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        fs::create_dir(dir.join("Viajes")).unwrap();
        fs::write(dir.join("Árbol.PNG"), b"prueba").unwrap();
        fs::write(dir.join("a.txt"), b"texto").unwrap();
        let ctx = Context::default();
        fluent(&ctx);
        let mut app = Files::default();
        let draw = |a: &mut Files| {
            let out = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(740., 510.),
                    )),
                    ..Default::default()
                },
                |ctx| a.draw(ctx),
            );
            assert!(!out.shapes.is_empty());
        };
        let wait = |a: &mut Files| {
            for _ in 0..200 {
                draw(a);
                if a.pending.is_none() {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            panic!("Tiempo agotado");
        };
        app.go(&ctx, dir.clone(), Visit::New);
        wait(&mut app);
        assert_eq!(app.items.len(), 3);
        assert!(app.items[0].dir);
        app.search = "áRB".into();
        assert_eq!(app.visible(), vec![2]);
        app.details = true;
        draw(&mut app);
        app.go(&ctx, dir.join("missing"), Visit::New);
        wait(&mut app);
        assert!(!app.error.is_empty());
        assert_eq!(app.hist.here, dir);
        assert_eq!(app.items.len(), 3);
        assert_eq!(fs::read(dir.join("a.txt")).unwrap(), b"texto");
        fs::remove_file(dir.join("a.txt")).unwrap();
        fs::remove_file(dir.join("Árbol.PNG")).unwrap();
        fs::remove_dir(dir.join("Viajes")).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
